//! purba's signal handler. It keeps the first interrupt of the process.
//!
//! It raises `KeyboardInterrupt` inside a test's call or a load, and while a
//! test's process joins its threads. After each call and each load, purba gives
//! each interrupt signal purba's signal handler again, or the ignore that the
//! parent gave it. It then gives each interrupt signal the place in the
//! thread's mask that it had when `install` ran. A native handler sits in front
//! of the C handler of `CPython`. As the first interrupt signal arrives, the
//! native handler prints purba's interrupt line, even while purba or a test runs
//! C code. purba forwards the signal to the test's process, or else to the
//! zygote. The test's process forwards it to its reader. A second interrupt
//! signal ends purba at once, but a SIGHUP after a SIGHUP does not. 10 seconds
//! after a first SIGHUP, a run that still goes on ends as at a second interrupt
//! signal.
//! Once Python finalizes, purba dies by the interrupt that it kept, or else by
//! the one that arrived.
//!
//! A zygote, a test's process and a reader inherit purba's signal handlers. They
//! print no line, and they ignore each interrupt after their first.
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

/// The number of the first signal that the signal handler took, or 0.
static KEPT: AtomicI32 = AtomicI32::new(0);

/// The number of the first interrupt signal that arrived, or 0. The native
/// handler sets it as the signal arrives. `KEPT` waits for purba's signal
/// handler, which runs at the next line of Python.
static ARRIVED: AtomicI32 = AtomicI32::new(0);

/// Whether purba took its first interrupt from a zygote or a test's process,
/// and its own signal handler did not run after that.
static ADOPTED: AtomicBool = AtomicBool::new(false);

/// Whether a handler printed purba's interrupt line.
static PRINTED: AtomicBool = AtomicBool::new(false);

/// Whether the run goes on: from `install` to `run_ended`.
static RUNNING: AtomicBool = AtomicBool::new(false);

/// Whether a first SIGHUP started purba's timer in this run.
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

/// The pid of purba, which `install` keeps. A zygote and a test's process
/// inherit it, so each knows that it is not purba.
static PURBA: AtomicI32 = AtomicI32::new(0);

/// The pid of the zygote that runs now, or 0.
static ZYGOTE: AtomicI32 = AtomicI32::new(0);

/// The pid of the test's process that runs now, or 0.
static TEST: AtomicI32 = AtomicI32::new(0);

/// The pid of the reader that runs now, the process that reads one expectation
/// alone, or 0. purba and the test's process each keep it.
static READER: AtomicI32 = AtomicI32::new(0);

/// The settings of the terminal on stdin as purba started in its foreground.
static TERMINAL: OnceLock<libc::termios> = OnceLock::new();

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
            // native handler could see it, so that handler could not end purba.
            die_by(signum);
        }
        put_native_in_front(py);
        if is_purba() && !PRINTED.swap(true, Ordering::SeqCst) {
            // stderr may refuse the write. The run stops either way.
            let _ = io::stderr().write_all(interrupt_line(signum));
        }
        if CALLING.load(Ordering::SeqCst) {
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

/// Whether the thread's mask holds `signum`.
fn masked(signum: i32) -> bool {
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
fn change_mask(how: libc::c_int, signals: &[i32]) {
    // SAFETY: each number is one of `SIGNALS`, or a signal that the kernel sent,
    // and `sigemptyset` initialized `set`.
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
/// So a second interrupt ends purba at once, but for a SIGHUP after a SIGHUP. A
/// zygote, a test's process and a reader ignore each interrupt after their
/// first, since one Ctrl-C reaches them twice: from the group, and from the
/// process that forwards it, as `forward` says. A second interrupt ends those
/// processes, then purba. The handler gives the interrupted code back its
/// `errno`, as the C handler of `CPython` does.
extern "C" fn native_handler(signum: libc::c_int) {
    let errno = errno();
    // SAFETY: `errno` is the address of this thread's `errno`.
    let saved = unsafe { *errno };
    if !arrive(signum) {
        if !is_purba() || hung_up_again(signum) {
            // SAFETY: `errno` is the address of this thread's `errno`.
            unsafe { *errno = saved };
            return;
        }
        end_by(signum);
    }
    forward(signum);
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

/// Notes `signum` as arrived when it is the first, and says whether it is. When
/// it is a SIGHUP, the run then has `GRACE` seconds left. It calls only functions
/// that a signal handler may call.
fn arrive(signum: libc::c_int) -> bool {
    let first = ARRIVED
        .compare_exchange(0, signum, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok();
    if first && signum == libc::SIGHUP && is_purba() && RUNNING.load(Ordering::SeqCst) {
        BEFORE_ALARM.store(action(libc::SIGALRM), Ordering::SeqCst);
        TIMED.store(true, Ordering::SeqCst);
        let overdue = overdue as extern "C" fn(libc::c_int);
        set_action(libc::SIGALRM, overdue as libc::sighandler_t);
        // SAFETY: `alarm` takes any number of seconds.
        unsafe { libc::alarm(GRACE) };
    }
    first
}

/// Stops the timer that a first SIGHUP started in this run, and gives SIGALRM
/// back the handler that it had. A program that called `_main` can go on after
/// the run, with an alarm of its own.
pub fn run_ended() {
    RUNNING.store(false, Ordering::SeqCst);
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

/// Runs in purba `GRACE` seconds after a first SIGHUP.
extern "C" fn overdue(_: libc::c_int) {
    end_by(libc::SIGHUP);
}

/// Calls `end_children`, and then ends purba by the signal `signum`. It calls only
/// functions that a signal handler may call.
fn end_by(signum: libc::c_int) -> ! {
    end_children();
    set_action(signum, libc::SIG_DFL);
    change_mask(libc::SIG_UNBLOCK, &[signum]);
    // SAFETY: `signum` is one of `SIGNALS`. `exit` may not run in a signal
    // handler, and `_exit` may.
    unsafe {
        libc::raise(signum);
        libc::_exit(128 + signum)
    }
}

/// Whether this process is purba, and not a zygote or a test's process.
fn is_purba() -> bool {
    PURBA.load(Ordering::SeqCst) == crate::fork::pid()
}

/// Sends `signum` from purba to the test's process that runs now, or else to
/// the zygote. The test's process sends it to its reader.
fn forward(signum: libc::c_int) {
    let pid = if is_purba() {
        match TEST.load(Ordering::SeqCst) {
            0 => ZYGOTE.load(Ordering::SeqCst),
            test => test,
        }
    } else {
        READER.load(Ordering::SeqCst)
    };
    if pid > 0 {
        // SAFETY: `kill` takes a pid that purba forked, and a signal that the
        // kernel sent.
        unsafe { libc::kill(pid, signum) };
    }
}

/// Kills the test's process, the zygote and the reader that run now. The
/// test's process goes first, so that it forks no further reader. If it killed
/// one, this function also puts back the settings of the terminal.
fn end_children() {
    let mut killed = false;
    for child in [&TEST, &ZYGOTE, &READER] {
        let pid = child.load(Ordering::SeqCst);
        if pid > 0 {
            // SAFETY: `kill` takes a pid that purba forked.
            unsafe { libc::kill(pid, libc::SIGKILL) };
            killed = true;
        }
    }
    if killed {
        put_back_terminal();
    }
}

/// Whether purba is in the foreground of the terminal on stdin.
fn in_foreground() -> bool {
    // SAFETY: both calls only read, and a signal handler may call them.
    unsafe { libc::tcgetpgrp(libc::STDIN_FILENO) == libc::getpgrp() }
}

/// Keeps the settings of the terminal for `put_back_terminal`, if purba is in the
/// foreground and its stdout is a terminal too.
fn keep_terminal() {
    // SAFETY: `tcgetattr` writes only to `settings`, which `zeroed` initialized.
    unsafe {
        let mut settings = std::mem::zeroed::<libc::termios>();
        if in_foreground()
            && libc::isatty(libc::STDOUT_FILENO) == 1
            && libc::tcgetattr(libc::STDIN_FILENO, &raw mut settings) == 0
        {
            let _ = TERMINAL.set(settings);
        }
    }
}

/// Gives the terminal back the settings that `keep_terminal` kept, if purba is in
/// the foreground. It calls only functions that a signal handler may call.
fn put_back_terminal() {
    if let Some(settings) = TERMINAL.get()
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

/// What the first interrupt was as a window opened: whether the signal handler
/// kept it, and the signal that `first` gave. A window opens before a load or a
/// call, and before purba waits for a child.
pub struct Window {
    kept: bool,
    first: i32,
}

impl Window {
    /// Opens a window now. It runs no Python, so a signal that waits still
    /// waits after it.
    pub fn open() -> Self {
        Self {
            kept: kept_now(),
            first: first(),
        }
    }

    /// Whether the signal handler kept the first interrupt since the window
    /// opened. A load or a call asks this, since the signal handler runs inside
    /// them.
    pub fn kept(&self) -> bool {
        !self.kept && kept_now()
    }

    /// Whether the first interrupt arrived since the window opened, kept or
    /// not. purba asks this while it waits for a child. purba's own signal
    /// handler runs no Python then, so a signal that arrived counts as kept.
    pub fn arrived(&self) -> bool {
        self.first == 0 && first() != 0
    }

    /// Whether the first interrupt arrived before the window opened.
    pub const fn opened_late(&self) -> bool {
        self.first != 0
    }
}

/// Takes `signum`, the first interrupt of a zygote or of a test's process, as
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

/// Keeps `pid` as the zygote that runs now, or 0 once it ended. A first interrupt
/// that arrived before this call found no zygote to go to, so the zygote gets it
/// here.
pub fn follow_zygote(pid: libc::pid_t) {
    ZYGOTE.store(pid, Ordering::SeqCst);
    let signum = ARRIVED.load(Ordering::SeqCst);
    if signum != 0 && pid != 0 {
        forward(signum);
    }
}

/// Keeps `pid` as the test's process that runs now, or 0 once it ended. A
/// test's process that starts has no reader yet, and one that ended has none. A
/// first interrupt that arrived before this call went to the zygote, so the
/// test's process gets it here. A replay does not, when its case met it.
pub fn follow_test(pid: libc::pid_t) {
    TEST.store(pid, Ordering::SeqCst);
    READER.store(0, Ordering::SeqCst);
    let signum = ARRIVED.load(Ordering::SeqCst);
    if signum != 0 && pid != 0 && !met() {
        forward(signum);
    }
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

/// Keeps `pid` as the reader that runs now, or 0 once it ended. In the test's
/// process, a first interrupt that arrived before this call found no reader to
/// go to, so the reader gets it here.
pub fn follow_reader(pid: libc::pid_t) {
    READER.store(pid, Ordering::SeqCst);
    let signum = ARRIVED.load(Ordering::SeqCst);
    if signum != 0 && !is_purba() {
        forward(signum);
    }
}

/// The pid that `follow_reader` keeps.
#[cfg(test)]
pub fn reader() -> libc::pid_t {
    READER.load(Ordering::SeqCst)
}

/// The address of this thread's `errno`.
fn errno() -> *mut libc::c_int {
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
    let _ = PURBA.compare_exchange(0, crate::fork::pid(), Ordering::SeqCst, Ordering::SeqCst);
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
    if crate::fork::own() {
        return Ok(());
    }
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
/// the case met before its replays does not count.
pub fn came(py: Python<'_>) -> bool {
    (kept(py) || first() != 0) && !met()
}

/// Whether the signal handler kept a signal. It runs no Python, so a signal
/// that waits still waits after it.
pub fn kept_now() -> bool {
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
    let signum = match KEPT.load(Ordering::SeqCst) {
        0 => ARRIVED.load(Ordering::SeqCst),
        kept => kept,
    };
    if signum != 0 {
        die_by(signum);
    }
}

/// Ends purba by the signal `signum`.
fn die_by(signum: i32) -> ! {
    end_children();
    // SAFETY: `signal` takes a signal number that the kernel sent.
    unsafe { libc::signal(signum, libc::SIG_DFL) };
    // A mask can hold the signal: the parent's, which `put_back` gave back, or
    // one that a test or its `atexit` function set. So purba unmasks it before
    // `raise`.
    change_mask(libc::SIG_UNBLOCK, &[signum]);
    // SAFETY: `raise` takes a signal number that the kernel sent.
    unsafe { libc::raise(signum) };
    // `raise` returns only when the unmask failed. purba then exits with the
    // code that a shell reports for a death by the signal.
    std::process::exit(128 + signum)
}
