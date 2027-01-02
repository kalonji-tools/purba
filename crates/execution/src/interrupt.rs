//! purba's signal handler. It keeps the first interrupt of the process.
//!
//! It raises `KeyboardInterrupt` inside a test's call or a load, and while a
//! test's process joins its threads. After each call and each load, purba gives
//! each interrupt signal purba's signal handler again, or the ignore that the
//! parent gave it. It then gives each interrupt signal the place in the
//! thread's mask that it had when `install` ran. A native handler sits in front
//! of the C handler of `CPython`. As the first interrupt signal arrives, the
//! native handler prints purba's interrupt line, even while purba or a test runs
//! C code. The first process of the run that the signal reaches sends it to each other
//! one, but never to purba, and to that of a shared stock only while its `start` or its
//! `fingerprint` runs. A SIGHUP after a SIGHUP is no second interrupt. A second interrupt
//! ends each process of the run, and purba then prints what is left, and dies.
//! 10 seconds after a first SIGHUP, a run that still goes on ends as at a second interrupt.
//! Once Python finalizes, purba dies by the interrupt that it kept, or else by
//! the one that arrived.
//!
//! A holder, a zygote, a test's process, a reader and the process of a shared stock inherit
//! purba's signal handlers. They print no line, and they ignore each interrupt after their
//! first.
//!
//! `docs/decisions/a-process-that-a-test-forks-has-the-signal-handlers-it-has-without-purba.md`
//! says what a process that a test forks gets for a signal.
//!
//! `docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md`
//! says what a second interrupt does.

use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

use pyo3::exceptions::PyKeyboardInterrupt;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyAnyMethods, PyCFunction, PyDict, PyDictMethods};
use pyo3::{Bound, Py, PyAny, PyResult, Python, pyclass, pymethods};

use crate::limit;
use crate::process::{self, is_purba};
use crate::worker::task;

/// The number of the first signal that the signal handler took, or 0.
static KEPT: AtomicI32 = AtomicI32::new(0);

/// The number of the first interrupt signal that arrived, or 0. The native
/// handler sets it as the signal arrives. `KEPT` waits for purba's signal
/// handler, which runs at the next line of Python.
static ARRIVED: AtomicI32 = AtomicI32::new(0);

/// Whether purba took its first interrupt from another process of the run, and its own
/// signal handler did not run after that.
static ADOPTED: AtomicBool = AtomicBool::new(false);

/// Whether a handler printed purba's interrupt line.
static PRINTED: AtomicBool = AtomicBool::new(false);

/// Whether the run goes on: from `install` to `run_ended`.
static RUNNING: AtomicBool = AtomicBool::new(false);

/// Whether purba knows the tests of the run: from `counts` to `run_ended`.
static COUNTS: AtomicBool = AtomicBool::new(false);

/// The number of the second interrupt signal, which ended each process of the run, or 0.
static SECOND: AtomicI32 = AtomicI32::new(0);

/// Whether a first SIGHUP or a second interrupt started purba's timer in this run.
static TIMED: AtomicBool = AtomicBool::new(false);

/// The handler that the operating system had for SIGALRM before purba's timer
/// started.
static BEFORE_ALARM: AtomicUsize = AtomicUsize::new(0);

/// Whether a test's call or a load runs now.
static CALLING: AtomicBool = AtomicBool::new(false);

/// The number of each signal that `install` gave purba's signal handler.
static GIVEN: Mutex<Vec<i32>> = Mutex::new(Vec::new());

/// The number of each interrupt signal that purba's parent ignores.
static IGNORED: Mutex<Vec<i32>> = Mutex::new(Vec::new());

/// The number of each interrupt signal that the thread's mask did not hold
/// when `install` ran.
static UNMASKED: Mutex<Vec<i32>> = Mutex::new(Vec::new());

/// The number of each interrupt signal that the thread's mask held when
/// `install` ran.
static MASKED: Mutex<Vec<i32>> = Mutex::new(Vec::new());

/// The Python signal handler that each interrupt signal that `install` did not
/// find ignored had before `install` gave it purba's.
static BEFORE: Mutex<Vec<(i32, Py<PyAny>)>> = Mutex::new(Vec::new());

/// The functions and the ignore of `_signal` that `install` found.
/// `signal.signal` calls `_signal.signal` by its name in the module `signal`, so
/// a test that patches either module reaches it, but not these:
/// <https://github.com/python/cpython/blob/v3.15.2/Lib/signal.py#L56-L59>
struct Functions {
    signal: Py<PyAny>,
    getsignal: Py<PyAny>,
    ignore: Py<PyAny>,
}

static FUNCTIONS: PyOnceLock<Functions> = PyOnceLock::new();

/// Whether the case that runs met the first interrupt before its replays, as
/// `meet` says. purba and the zygote each keep it, and a replay inherits it.
static MET: AtomicBool = AtomicBool::new(false);

/// The settings of the terminal on stdin as purba started in its foreground.
/// Beside them, whether purba's stdout was a terminal.
static TERMINAL: OnceLock<(libc::termios, bool)> = OnceLock::new();

/// The interrupt signals.
const SIGNALS: [libc::c_int; 3] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP];

/// Takes the place of Python's own signal handler for each interrupt signal.
#[pyclass(frozen)]
struct SignalHandler;

#[pymethods]
impl SignalHandler {
    #[expect(
        clippy::unused_self,
        reason = "Python calls the signal handler as an object"
    )]
    fn __call__(&self, py: Python<'_>, signum: i32, _frame: &Bound<'_, PyAny>) -> PyResult<()> {
        // A signal that only the C handler of `CPython` took is noted as
        // arrived here.
        arrive(signum);
        if KEPT
            .compare_exchange(0, signum, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
            && !ADOPTED.swap(false, Ordering::SeqCst)
            && is_purba()
            && !hung_up_again(signum)
        {
            // Two signals waited at once. Python took the second before the
            // native handler could see it, so that handler could not end the run.
            end_run(signum);
            return Ok(());
        }
        put_native_in_front(py);
        if is_purba() && !PRINTED.swap(true, Ordering::SeqCst) {
            // stderr may refuse the write. The run stops either way.
            let _ = io::stderr().write_all(interrupt_line(signum));
        }
        // A raise in the loop of an async case can end in asyncio's own code, so a cancel
        // stops its task.
        if CALLING.load(Ordering::SeqCst) && task::stop(py, None)?.is_none() {
            return Err(PyKeyboardInterrupt::new_err(()));
        }
        Ok(())
    }
}

static SIGNAL_HANDLER: PyOnceLock<Py<SignalHandler>> = PyOnceLock::new();

/// The numbers of the signals that `install` gave purba's signal handler.
fn given() -> Vec<i32> {
    GIVEN.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Adds `signum` to `list`, once.
fn remember(list: &Mutex<Vec<i32>>, signum: i32) {
    let mut list = list.lock().unwrap_or_else(PoisonError::into_inner);
    if !list.contains(&signum) {
        list.push(signum);
    }
}

/// Whether a test's call or a load runs now, which an interrupt stops.
pub fn calls() -> bool {
    CALLING.load(Ordering::SeqCst)
}

/// Whether the thread's mask holds `signum`.
pub fn masked(signum: i32) -> bool {
    // SAFETY: `pthread_sigmask` with no new set only reads the mask into `mask`,
    // which `sigemptyset` initialized.
    unsafe {
        let mut mask = std::mem::zeroed::<libc::sigset_t>();
        libc::sigemptyset(&raw mut mask);
        libc::pthread_sigmask(libc::SIG_BLOCK, std::ptr::null(), &raw mut mask);
        libc::sigismember(&raw const mask, signum) == 1
    }
}

/// Gives each interrupt signal the place in the thread's mask that it had when
/// `install` ran. A signal that only a test's mask held then reaches its signal
/// handler.
fn put_back_mask() {
    let read = |signals: &Mutex<Vec<i32>>| {
        signals
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    };
    change_mask(libc::SIG_BLOCK, &read(&MASKED));
    change_mask(libc::SIG_UNBLOCK, &read(&UNMASKED));
}

/// Masks or unmasks, by `how`, each signal in `signals`.
pub fn change_mask(how: libc::c_int, signals: &[i32]) {
    // SAFETY: each number is one of `SIGNALS`, a signal that the kernel sent, or
    // `SIGCHLD`, and `sigemptyset` initialized `set`.
    unsafe {
        let mut set = std::mem::zeroed::<libc::sigset_t>();
        libc::sigemptyset(&raw mut set);
        for &signum in signals {
            libc::sigaddset(&raw mut set, signum);
        }
        libc::pthread_sigmask(how, &raw const set, std::ptr::null_mut());
    }
}

/// The C handler of `CPython`, which marks a signal as waiting for its Python
/// handler, or 0 before `install`.
static CPYTHON_HANDLER: AtomicUsize = AtomicUsize::new(0);

/// The signals that `install` gave purba's signal handler, where the native
/// handler can read them. A slot that holds 0 holds no signal.
static NATIVE_GIVEN: [AtomicI32; SIGNALS.len()] = [const { AtomicI32::new(0) }; SIGNALS.len()];

/// The handler that the operating system runs for `signum`.
fn action(signum: i32) -> libc::sighandler_t {
    // SAFETY: `sigaction` with no new action only reads the current one into
    // `current`, which `zeroed` initialized.
    unsafe {
        let mut current = std::mem::zeroed::<libc::sigaction>();
        libc::sigaction(signum, std::ptr::null(), &raw mut current);
        current.sa_sigaction
    }
}

/// Gives `signum` the handler `handler` in the operating system, with the flags
/// that `CPython` gives its own C handler:
/// <https://github.com/python/cpython/blob/v3.15.2/Python/pylifecycle.c#L4002-L4006>
/// While `handler` runs, the operating system masks each interrupt signal. Two
/// signals that wait at once then reach it one after the other.
fn set_action(signum: i32, handler: libc::sighandler_t) {
    // SAFETY: `sigemptyset` initializes the mask of `new`, and each number is one
    // of `SIGNALS`, or SIGALRM.
    unsafe {
        let mut new = std::mem::zeroed::<libc::sigaction>();
        libc::sigemptyset(&raw mut new.sa_mask);
        for given in &NATIVE_GIVEN {
            let given = given.load(Ordering::SeqCst);
            if given != 0 {
                libc::sigaddset(&raw mut new.sa_mask, given);
            }
        }
        new.sa_flags = libc::SA_ONSTACK;
        new.sa_sigaction = handler;
        libc::sigaction(signum, &raw const new, std::ptr::null_mut());
    }
}

/// The native handler, as the operating system holds it.
fn native() -> libc::sighandler_t {
    native_handler as extern "C" fn(libc::c_int) as libc::sighandler_t
}

/// purba's interrupt line for `signum`, which the native handler and purba's
/// signal handler write.
const fn interrupt_line(signum: i32) -> &'static [u8] {
    match signum {
        libc::SIGINT => b"purba: interrupt: SIGINT; a second interrupt exits at once\n",
        libc::SIGTERM => b"purba: interrupt: SIGTERM; a second interrupt exits at once\n",
        libc::SIGHUP => b"purba: interrupt: SIGHUP; a second interrupt exits at once\n",
        _ => b"",
    }
}

/// Runs as an interrupt signal arrives, even while purba or a test runs C code.
/// For a first interrupt, it then calls the C handler of `CPython`. It runs no
/// Python, and calls only functions that a signal handler may call.
///
/// The C handler of `CPython` only marks the signal as waiting, and purba's
/// signal handler runs at the next line of Python:
/// <https://github.com/python/cpython/blob/v3.15.2/Modules/signalmodule.c#L338-L369>
/// So a second interrupt ends each process of the run at once, as `end_run` says, but for a
/// SIGHUP after a SIGHUP. Each other process of the run ignores each interrupt after its
/// first, since one Ctrl-C can reach it twice: from the group, and from the process that it
/// reached first. The handler gives the interrupted code back its
/// `errno`, as the C handler of `CPython` does.
pub extern "C" fn native_handler(signum: libc::c_int) {
    let errno = errno();
    // SAFETY: `errno` is the address of this thread's `errno`.
    let saved = unsafe { *errno };
    if !arrive(signum) {
        if is_purba() && !hung_up_again(signum) {
            end_run(signum);
        }
        // SAFETY: `errno` is the address of this thread's `errno`.
        unsafe { *errno = saved };
        return;
    }
    process::ring();
    if is_purba() && !PRINTED.swap(true, Ordering::SeqCst) {
        let line = interrupt_line(signum);
        // SAFETY: `write` reads `line.len()` bytes of `line`. stderr may refuse
        // the write, and the run stops either way.
        unsafe { libc::write(libc::STDERR_FILENO, line.as_ptr().cast(), line.len()) };
    }
    let cpython = CPYTHON_HANDLER.load(Ordering::SeqCst);
    if cpython != 0 {
        // SAFETY: `install` read this address from `sigaction`, where `CPython`
        // had put its C handler, which takes the number of the signal.
        let cpython = unsafe { std::mem::transmute::<usize, extern "C" fn(libc::c_int)>(cpython) };
        cpython(signum);
    }
    // SAFETY: `errno` is the address of this thread's `errno`.
    unsafe { *errno = saved };
}

/// The seconds that the run has to end after a first SIGHUP.
const GRACE: libc::c_uint = 10;

/// The seconds that purba has to print what is left after a second interrupt.
const LAST: libc::c_uint = 1;

/// Notes `signum` as arrived when it is the first, and says whether it is. The first process
/// of the run that it reaches signals each other process but purba. When it is a SIGHUP, the
/// run then has `GRACE` seconds left. It calls only functions that a signal handler may call.
fn arrive(signum: libc::c_int) -> bool {
    let first = ARRIVED
        .compare_exchange(0, signum, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok();
    if first {
        process::reached(signum);
    }
    if first && signum == libc::SIGHUP && is_purba() && RUNNING.load(Ordering::SeqCst) {
        end_within(GRACE);
    }
    first
}

/// Calls `overdue` in `seconds` seconds. It calls only functions that a signal handler may
/// call.
fn end_within(seconds: libc::c_uint) {
    if !TIMED.swap(true, Ordering::SeqCst) {
        BEFORE_ALARM.store(action(libc::SIGALRM), Ordering::SeqCst);
    }
    let overdue = overdue as extern "C" fn(libc::c_int);
    set_action(libc::SIGALRM, overdue as libc::sighandler_t);
    // SAFETY: `alarm` takes any number of seconds.
    unsafe { libc::alarm(seconds) };
}

/// Says that purba knows the tests of the run, and so can print a count.
pub fn counts() {
    COUNTS.store(true, Ordering::SeqCst);
}

/// Ends purba, if a second interrupt ended the run. Else stops the timer that a first
/// SIGHUP started in this run, and gives SIGALRM back the handler that it had. A program
/// that called `_main` can go on after the run, with an alarm of its own.
pub fn run_ended() {
    COUNTS.store(false, Ordering::SeqCst);
    let second = SECOND.load(Ordering::SeqCst);
    if second != 0 {
        end_by(second);
    }
    RUNNING.store(false, Ordering::SeqCst);
    #[cfg(target_os = "linux")]
    process::run_ended();
    if TIMED.swap(false, Ordering::SeqCst) {
        // SAFETY: `alarm` takes any number of seconds, and 0 stops the timer.
        unsafe { libc::alarm(0) };
        set_action(libc::SIGALRM, BEFORE_ALARM.load(Ordering::SeqCst));
    }
}

/// Whether `signum` is a SIGHUP after a first SIGHUP, while the run goes on.
fn hung_up_again(signum: libc::c_int) -> bool {
    signum == libc::SIGHUP && first() == libc::SIGHUP && RUNNING.load(Ordering::SeqCst)
}

/// Runs in purba `GRACE` seconds after a first SIGHUP, or `LAST` seconds after a second
/// interrupt.
extern "C" fn overdue(_: libc::c_int) {
    end_run(libc::SIGHUP);
}

/// Ends each process of the run at the second interrupt `signum`. Once purba knows the
/// tests of the run, its loop goes on, prints the line of each case that started and the
/// count, and [`run_ended`] ends purba. While purba does not know the tests yet, after
/// `LAST` seconds, or at a third interrupt, this function ends purba. It calls only
/// functions that a signal handler may call.
fn end_run(signum: libc::c_int) {
    let second = SECOND.compare_exchange(0, signum, Ordering::SeqCst, Ordering::SeqCst);
    if let Err(second) = second {
        end_by(second);
    }
    if !COUNTS.load(Ordering::SeqCst) {
        end_by(signum);
    }
    end_children();
    end_within(LAST);
    process::ring();
}

/// Calls `end_children`, and then ends purba by the signal `signum`. It calls only
/// functions that a signal handler may call.
fn end_by(signum: libc::c_int) -> ! {
    end_children();
    set_action(signum, libc::SIG_DFL);
    // A mask can hold the signal: the parent's, which `put_back` gave back, or one that a
    // test or its `atexit` function set.
    change_mask(libc::SIG_UNBLOCK, &[signum]);
    // SAFETY: `signum` is one of `SIGNALS`. `exit` may not run in a signal
    // handler, and `_exit` may.
    unsafe {
        libc::raise(signum);
        libc::_exit(128 + signum)
    }
}

/// Calls `kill_each`, and puts back the settings of the terminal if it killed a
/// process.
fn end_children() {
    if process::kill_each() {
        put_back_terminal();
    }
}

/// Whether purba is in the foreground of the terminal on stdin.
fn in_foreground() -> bool {
    // SAFETY: both calls only read, and a signal handler may call them.
    unsafe { libc::tcgetpgrp(libc::STDIN_FILENO) == libc::getpgrp() }
}

/// Keeps the settings of the terminal for `put_back_terminal`, if purba is in the
/// foreground, and whether its stdout is a terminal too.
fn keep_terminal() {
    // SAFETY: `tcgetattr` writes only to `settings`, which `zeroed` initialized.
    unsafe {
        let mut settings = std::mem::zeroed::<libc::termios>();
        if in_foreground() && libc::tcgetattr(libc::STDIN_FILENO, &raw mut settings) == 0 {
            let _ = TERMINAL.set((settings, libc::isatty(libc::STDOUT_FILENO) == 1));
        }
    }
}

/// Gives the terminal back the settings that `keep_terminal` kept, if purba is in the
/// foreground. Where its stdout is no terminal, another program such as `less` can own the
/// settings, so purba does it only after a debugger got the terminal. It calls only functions
/// that a signal handler may call.
fn put_back_terminal() {
    if let Some((settings, to_terminal)) = TERMINAL.get()
        && (*to_terminal || process::debugged())
        && in_foreground()
    {
        // SAFETY: `tcsetattr` only reads `settings`.
        unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, settings) };
    }
}

/// The first interrupt signal that this process kept, or else the one that
/// arrived, or 0.
pub fn first() -> i32 {
    match KEPT.load(Ordering::SeqCst) {
        0 => ARRIVED.load(Ordering::SeqCst),
        kept => kept,
    }
}

/// Whether the signal handler had kept the first interrupt as a window opened. A
/// window opens before a load or a call.
pub struct Window {
    kept: bool,
}

impl Window {
    /// Opens a window now. It runs no Python, so a signal that waits still
    /// waits after it.
    pub fn open() -> Self {
        Self { kept: kept_now() }
    }

    /// Whether the signal handler kept the first interrupt since the window
    /// opened. A load or a call asks this, since the signal handler runs inside
    /// them.
    pub fn kept(&self) -> bool {
        !self.kept && kept_now()
    }
}

/// Takes `signum`, the first interrupt that reached another process of the run, as
/// purba's own, when purba kept none: a mask can hold it from purba alone.
pub fn adopt(signum: i32) {
    if !SIGNALS.contains(&signum) {
        return;
    }
    arrive(signum);
    if KEPT
        .compare_exchange(0, signum, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
        // purba's own copy of the same interrupt may still wait for its signal
        // handler.
        ADOPTED.store(true, Ordering::SeqCst);
    }
    if is_purba() && !PRINTED.swap(true, Ordering::SeqCst) {
        // stderr may refuse the write. The run stops either way.
        let _ = io::stderr().write_all(interrupt_line(signum));
    }
}

/// The first interrupt signal that arrived, or 0.
pub fn arrived() -> i32 {
    ARRIVED.load(Ordering::SeqCst)
}

/// Notes that the case met the first interrupt before its replays. The case
/// keeps its outcome, so no replay gets that interrupt or stops for it. The run
/// then ends, so no later test sees the note.
pub fn meet() {
    MET.store(true, Ordering::SeqCst);
}

/// Whether `meet` noted that the case met the first interrupt.
pub fn met() -> bool {
    MET.load(Ordering::SeqCst)
}

/// The address of this thread's `errno`.
pub fn errno() -> *mut libc::c_int {
    #[cfg(target_os = "linux")]
    // SAFETY: the function only returns the address of this thread's `errno`.
    return unsafe { libc::__errno_location() };
    #[cfg(target_os = "macos")]
    // SAFETY: the function only returns the address of this thread's `errno`.
    return unsafe { libc::__error() };
}

/// Puts the native handler in front of the C handler of `CPython`, for each
/// signal that has purba's signal handler in Python's table. It replaces what
/// the operating system holds for that signal: the C handler of `CPython`, a
/// handler or an ignore that C code gave the signal, or the flag that
/// `signal.siginterrupt` gave it. A test that calls `signal.signal` replaces the
/// native handler.
fn put_native_in_front(py: Python<'_>) {
    let (Some(handler), Some(functions)) = (SIGNAL_HANDLER.get(py), FUNCTIONS.get(py)) else {
        return;
    };
    let cpython = CPYTHON_HANDLER.load(Ordering::SeqCst);
    if cpython == 0 {
        return;
    }
    for signum in given() {
        let purbas = functions
            .getsignal
            .bind(py)
            .call1((signum,))
            .is_ok_and(|current| current.is(handler));
        if purbas {
            set_action(signum, native());
        }
    }
}

/// Gives each interrupt signal purba's signal handler, unless purba's parent
/// ignores that signal.
///
/// A parent that starts purba in the background ignores SIGINT for it. The first
/// install also registers the function that makes purba die by the signal it
/// kept, once Python finalizes, and the function that gives a forked child back
/// the signal handlers that `install` kept. `install` keeps what `put_back` gives
/// back: the signals that the parent ignores, and the place of each signal in the
/// thread's mask.
///
/// # Errors
///
/// `signal` refused the signal handler, or `os.register_at_fork` refused the
/// function.
pub fn install() -> PyResult<()> {
    Python::initialize();
    RUNNING.store(true, Ordering::SeqCst);
    keep_terminal();
    process::keep_purba();
    Python::attach(|py| {
        let signal = py.import("_signal")?;
        let handler = SIGNAL_HANDLER.get_or_try_init(py, || {
            // SAFETY: `die` runs no Python, so it may run after finalization.
            unsafe { pyo3::ffi::Py_AtExit(Some(die)) };
            let in_child = PyCFunction::new_closure(py, None, None, |args, _kwargs| {
                give_back_in_child(args.py())
            })?;
            let kwargs = PyDict::new(py);
            kwargs.set_item("after_in_child", in_child)?;
            py.import("os")?
                .getattr("register_at_fork")?
                .call((), Some(&kwargs))?;
            Py::new(py, SignalHandler)
        })?;
        let functions = FUNCTIONS.get_or_try_init(py, || -> PyResult<_> {
            Ok(Functions {
                signal: signal.getattr("signal")?.unbind(),
                getsignal: signal.getattr("getsignal")?.unbind(),
                ignore: signal.getattr("SIG_IGN")?.unbind(),
            })
        })?;
        let ignore = functions.ignore.bind(py);
        for signum in SIGNALS {
            remember(if masked(signum) { &MASKED } else { &UNMASKED }, signum);
            let before = functions.getsignal.bind(py).call1((signum,))?;
            if before.is(ignore) {
                remember(&IGNORED, signum);
                continue;
            }
            if !before.is(handler) {
                let mut kept = BEFORE.lock().unwrap_or_else(PoisonError::into_inner);
                if !kept.iter().any(|(kept, _)| *kept == signum) {
                    kept.push((signum, before.unbind()));
                }
            }
            functions.signal.bind(py).call1((signum, handler))?;
            remember(&GIVEN, signum);
        }
        let given = given();
        for (slot, &signum) in NATIVE_GIVEN.iter().zip(&given) {
            slot.store(signum, Ordering::SeqCst);
        }
        if let Some(&signum) = given.first() {
            let _ = CPYTHON_HANDLER.compare_exchange(
                0,
                action(signum),
                Ordering::SeqCst,
                Ordering::SeqCst,
            );
        }
        put_native_in_front(py);
        Ok(())
    })
}

/// Runs in each process that `os.fork` makes. It gives each interrupt signal
/// that still has purba's signal handler the Python signal handler that the
/// signal had before `install`. `_signal.signal` also gives the operating system
/// the C handler of `CPython`, or the default action, so the operating system
/// drops purba's native handler too:
/// <https://github.com/python/cpython/blob/v3.15.2/Modules/signalmodule.c#L509-L529>
///
/// A signal whose handler Python did not install has no Python signal handler
/// to give back, and keeps purba's. A zygote and a test's process, which purba
/// forks itself, keep purba's signal handlers.
fn give_back_in_child(py: Python<'_>) -> PyResult<()> {
    process::in_child();
    if process::own() {
        return Ok(());
    }
    drop(limit::give_back(py));
    let (Some(handler), Some(functions)) = (SIGNAL_HANDLER.get(py), FUNCTIONS.get(py)) else {
        return Ok(());
    };
    let before: Vec<(i32, Py<PyAny>)> = BEFORE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .map(|(signum, before)| (*signum, before.clone_ref(py)))
        .collect();
    for (signum, before) in before {
        if before.is_none(py) {
            continue;
        }
        if functions.getsignal.bind(py).call1((signum,))?.is(handler) {
            functions.signal.bind(py).call1((signum, before))?;
        }
    }
    Ok(())
}

/// Whether the signal handler kept a signal. A signal that waits runs the
/// signal handler before this check.
pub fn kept(py: Python<'_>) -> bool {
    // While the command runs, purba's signal handler raises nothing outside a
    // call. A signal handler that a test installed may raise here. Its error
    // has no test to charge, so `kept` drops it.
    drop(py.check_signals());
    kept_now()
}

/// Whether a first interrupt came to this process, or to the one that forked it,
/// even if no signal handler kept it. Python's hooks drop a signal that waits
/// during a fork, and the child then ignores each later one. An interrupt that
/// the case met before its replays does not count. An ask of the time limit does.
pub fn came(py: Python<'_>) -> bool {
    (kept(py) || first() != 0) && !met() || limit::asked()
}

/// Whether the signal handler kept a signal, or the time limit asked this process to
/// stop. It runs no Python, so a signal that waits still waits after it.
pub fn kept_now() -> bool {
    kept_signal() || limit::asked()
}

/// Whether the signal handler kept a signal, as [`kept_now`] says.
pub fn kept_signal() -> bool {
    KEPT.load(Ordering::SeqCst) != 0
}

/// Runs `work` as a test's call or a load, in which the signal handler raises
/// `KeyboardInterrupt`. Also says whether the signal handler kept the first
/// signal inside it. Then gives each interrupt signal back what `put_back`
/// names, if the test or the module changed it.
pub fn calling<R>(py: Python<'_>, work: impl FnOnce() -> R) -> (R, bool) {
    struct Close;
    impl Drop for Close {
        fn drop(&mut self) {
            CALLING.store(false, Ordering::SeqCst);
        }
    }
    let window = Window::open();
    CALLING.store(true, Ordering::SeqCst);
    let close = Close;
    let result = work();
    let landed = window.kept();
    drop(close);
    put_back(py);
    (result, landed)
}

/// Runs `work` as `calling` does, unless a first interrupt `came` before it. The
/// signal handler raises nothing outside a call, so an interrupt that lands as
/// purba prepares the work stops nothing by itself. Gives no result then, and
/// says that the interrupt landed.
pub fn starting<R>(py: Python<'_>, work: impl FnOnce() -> R) -> (Option<R>, bool) {
    // Inside the call, so an interrupt after this check raises, and stops the work.
    let (result, landed) = calling(py, || (!came(py)).then(work));
    let stopped = result.is_none();
    (result, landed || stopped)
}

/// Gives purba's signal handler back to each signal that `install` gave it, and
/// the ignore back to each signal that the parent ignores, when the signal has
/// another signal handler now. It also gives each signal that the parent ignores
/// the ignore in the operating system, where C code can give the signal a
/// handler that Python's table does not show. It then gives each signal the
/// place in the mask that it had at `install`, and puts the native handler in
/// front again.
fn put_back(py: Python<'_>) {
    let (Some(handler), Some(functions)) = (SIGNAL_HANDLER.get(py), FUNCTIONS.get(py)) else {
        return;
    };
    let ignore = functions.ignore.bind(py);
    let given = given();
    let ignored = IGNORED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    let give = || -> PyResult<()> {
        let wanted = given
            .iter()
            .map(|&signum| (signum, handler.bind(py).as_any()))
            .chain(ignored.iter().map(|&signum| (signum, ignore)));
        for (signum, wanted) in wanted {
            if !functions.getsignal.bind(py).call1((signum,))?.is(wanted) {
                functions.signal.bind(py).call1((signum, wanted))?;
            }
        }
        Ok(())
    };
    // `_signal.signal` first runs a signal that waits, through the signal
    // handler that the signal has, and that one may raise:
    // <https://github.com/python/cpython/blob/v3.15.2/Modules/signalmodule.c#L522-L525>
    // The signal no longer waits then, so a second try gives each signal back
    // what it had. Its error has no test to charge.
    if give().is_err() {
        drop(give());
    }
    for &signum in &ignored {
        set_action(signum, libc::SIG_IGN);
    }
    put_back_mask();
    put_native_in_front(py);
}

/// Runs after finalization gives each signal its default action:
/// <https://github.com/python/cpython/blob/v3.15.2/Python/pylifecycle.c#L2465-L2466>
/// <https://github.com/python/cpython/blob/v3.15.2/Python/pylifecycle.c#L2598>
/// It ends purba by the signal that purba's signal handler kept, or else by the
/// one that arrived.
extern "C" fn die() {
    let signum = first();
    if signum != 0 {
        end_by(signum);
    }
}
