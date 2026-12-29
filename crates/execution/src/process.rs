//! Each process of a run: its fork, its pid, each signal that another process
//! of the run sends it, and the wait for its end.
//!
//! Python's hooks run around each fork, as they run around `os.fork`, but
//! purba's signal handlers stay in the child. `interrupt.rs` holds those
//! handlers, and asks here who gets an interrupt.
//!
//! This module also lets a debugger answer during a wait, flushes Python's
//! buffers, and names how a process ended.

use std::io::{self, ErrorKind};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

use pyo3::exceptions::PyDeprecationWarning;
use pyo3::sync::PyOnceLock;
use pyo3::types::PyAnyMethods;
use pyo3::{Py, PyAny, PyResult, Python};

use crate::interrupt;

/// The pid of purba, which `keep_purba` keeps. A zygote and a test's process
/// inherit it, so each knows that it is not purba.
static PURBA: AtomicI32 = AtomicI32::new(0);

/// The pid of the zygote that runs now, or 0.
static ZYGOTE: AtomicI32 = AtomicI32::new(0);

/// The pid of the test's process that runs now, or 0.
static TEST: AtomicI32 = AtomicI32::new(0);

/// The pid of the reader that runs now, the process that reads one expectation
/// alone, or 0. purba and the test's process each keep it.
static READER: AtomicI32 = AtomicI32::new(0);

/// The action of `SIGCHLD` that purba's own process started with, which each
/// zygote puts back. purba's own process keeps the default from its first
/// zygote on, since Linux keeps an ignored `SIGCHLD` across `exec`, which
/// POSIX leaves to each system:
/// <https://pubs.opengroup.org/onlinepubs/9799919799/functions/exec.html>
static INHERITED: OnceLock<libc::sigaction> = OnceLock::new();

/// Whether purba's own fork runs now. The child inherits it until the hooks
/// that run after the fork return.
static OWN: AtomicBool = AtomicBool::new(false);

/// What a process of a run is for.
#[derive(Clone, Copy)]
pub enum Role {
    /// It forks a process for each test of a module.
    Zygote,
    /// It runs a test.
    Test,
    /// It runs a test again, and reads one expectation alone.
    Replay,
    /// It reads one expectation alone, from the test's process that forked it.
    Reader,
}

/// The side of a fork that a process is on.
pub enum Forked {
    Child,
    Parent(Child),
}

/// A process that this one forked, and that it waits for once.
#[must_use = "a child that nothing waits for stays a zombie"]
pub struct Child {
    pid: libc::pid_t,
    role: Role,
    /// The action of `SIGCHLD` that the wait puts back, or `None` for a
    /// zygote, as `INHERITED` says.
    replaced: Option<libc::sigaction>,
}

/// Forks a process for `role`. A debugger that follows purba's forks attaches
/// to a zygote and to a test's process, and to no process that reads an
/// expectation alone.
///
/// This process holds `SIGCHLD` at its default while the child runs, since one
/// that ignores it keeps no status of a child for `waitpid`:
/// <https://pubs.opengroup.org/onlinepubs/9799919799/functions/wait.html>
/// The child gets back the action that the default replaced.
///
/// # Errors
///
/// The operating system refused the fork, or the debugger raised in this process.
pub fn fork(py: Python<'_>, role: Role) -> io::Result<Forked> {
    let (action, replaced) = if matches!(role, Role::Zygote) {
        (*INHERITED.get_or_init(hold), None)
    } else {
        let action = hold();
        (action, Some(action))
    };
    let forked = match role {
        Role::Zygote | Role::Test => fork_followed(py),
        Role::Replay | Role::Reader => fork_unfollowed(py),
    };
    match forked {
        Ok(None) => {
            restore(&action);
            Ok(Forked::Child)
        }
        Ok(Some(pid)) => {
            follow(role, pid);
            Ok(Forked::Parent(Child {
                pid,
                role,
                replaced,
            }))
        }
        Err(error) => {
            if let Some(replaced) = &replaced {
                restore(replaced);
            }
            Err(error)
        }
    }
}

/// Keeps `pid` as the process of `role` that this process forked, or 0 once it
/// ended. A zygote keeps no pid: purba reads the pid of a test's process and of
/// a replay from a frame, and signals each of them itself.
fn follow(role: Role, pid: libc::pid_t) {
    match role {
        Role::Zygote => follow_zygote(pid),
        Role::Test | Role::Replay => {}
        Role::Reader => follow_reader(pid),
    }
}

impl Child {
    /// Waits for the process to end, and gives its wait status, or `None` when
    /// another wait of this process took it. For a zygote, each error gives
    /// `None`, so that purba still prints its whole report.
    ///
    /// # Panics
    ///
    /// `waitpid` failed in another way for a child that is no zygote.
    pub fn wait(&self) -> Option<libc::c_int> {
        let waited = wait(self.pid);
        follow(self.role, 0);
        if let Some(replaced) = &self.replaced {
            restore(replaced);
        }
        match waited {
            Ok(status) => Some(status),
            Err(_) if matches!(self.role, Role::Zygote) => None,
            Err(error) if error.raw_os_error() == Some(libc::ECHILD) => None,
            Err(error) => panic!("purba cannot wait for its child {}: {error}", self.pid),
        }
    }

    /// A child with a pid that no process has, so a wait for it gives `None` at once.
    #[cfg(test)]
    pub const fn none() -> Self {
        Self {
            pid: libc::pid_t::MAX,
            role: Role::Zygote,
            replaced: None,
        }
    }
}

/// Forks the process, after it writes what Python buffered for stdout and
/// stderr, and gives the pid of the child, or `None` in the child. The fork runs
/// the hooks of `os.register_at_fork`, and the child reinitializes Python's
/// threads and locks, as `os.fork` does:
/// <https://github.com/python/cpython/blob/v3.15.2/Modules/posixmodule.c#L8707-L8727>
///
/// # Errors
///
/// The operating system refused the fork.
#[expect(
    clippy::disallowed_methods,
    reason = "this module forks each process of a run"
)]
fn fork_unfollowed(py: Python<'_>) -> io::Result<Option<libc::pid_t>> {
    flush(py);
    OWN.store(true, Ordering::SeqCst);
    // SAFETY: the caller holds the GIL, which `PyOS_BeforeFork` needs.
    unsafe { pyo3::ffi::PyOS_BeforeFork() };
    // SAFETY: the child runs only Python and purba's own code, which Python's
    // hooks after the fork made safe to run.
    let pid = unsafe { libc::fork() };
    if pid == 0 {
        // SAFETY: this is the child of the fork that `PyOS_BeforeFork` opened.
        unsafe { pyo3::ffi::PyOS_AfterFork_Child() };
        OWN.store(false, Ordering::SeqCst);
        return Ok(None);
    }
    let error = io::Error::last_os_error();
    // SAFETY: this is the parent of the fork that `PyOS_BeforeFork` opened.
    unsafe { pyo3::ffi::PyOS_AfterFork_Parent() };
    OWN.store(false, Ordering::SeqCst);
    if pid < 0 { Err(error) } else { Ok(Some(pid)) }
}

/// What a debugger put in the place of `os.fork` before purba's first fork, or
/// `None` when `os.fork` was Python's own then.
static FOLLOWING: PyOnceLock<Option<Py<PyAny>>> = PyOnceLock::new();

/// The `os.fork` of a debugger that follows each process that it forks.
fn following(py: Python<'_>) -> Option<&'static Py<PyAny>> {
    FOLLOWING
        .get_or_try_init(py, || -> PyResult<_> {
            let fork = py.import("os")?.getattr("fork")?;
            let own = py.import("posix")?.getattr("fork")?;
            Ok((!fork.is(&own)).then(|| fork.unbind()))
        })
        .ok()?
        .as_ref()
}

/// Runs `work`, which waits for another process. The threads of a debugger that
/// follows purba's forks run in the meantime, so that it still answers.
pub fn waiting<R: Send>(py: Python<'_>, work: impl FnOnce() -> R + Send) -> R {
    if following(py).is_some() {
        py.detach(work)
    } else {
        work()
    }
}

/// Forks as [`fork_unfollowed`] does, but through the `os.fork` of a debugger,
/// if one follows, so that it attaches to the child.
///
/// # Errors
///
/// The operating system refused the fork, or the debugger raised in this process.
fn fork_followed(py: Python<'_>) -> io::Result<Option<libc::pid_t>> {
    let Some(following) = following(py) else {
        return fork_unfollowed(py);
    };
    let parent = pid();
    flush(py);
    OWN.store(true, Ordering::SeqCst);
    let forked = quiet(py, || following.call0(py)).and_then(|pid| pid.extract(py));
    OWN.store(false, Ordering::SeqCst);
    // A debugger that cannot attach raises in the child too, so what it gave
    // does not say which side this is.
    if pid() != parent {
        return Ok(None);
    }
    forked.map(Some).map_err(io::Error::other)
}

/// Runs `fork` with no `DeprecationWarning`. `os.fork` warns of the threads of
/// the debugger, which are no threads of the tester:
/// <https://docs.python.org/3.14/library/os.html#os.fork>
fn quiet(py: Python<'_>, fork: impl FnOnce() -> PyResult<Py<PyAny>>) -> PyResult<Py<PyAny>> {
    let warnings = py.import("warnings")?;
    let held = warnings.call_method0("catch_warnings")?;
    held.call_method0("__enter__")?;
    let ignored = warnings.call_method1(
        "simplefilter",
        ("ignore", py.get_type::<PyDeprecationWarning>()),
    );
    let forked = ignored.and_then(|_| fork());
    held.call_method1("__exit__", (py.None(), py.None(), py.None()))?;
    forked
}

/// Whether purba's own fork runs now.
pub fn own() -> bool {
    OWN.load(Ordering::SeqCst)
}

/// The pid of this process.
pub fn pid() -> libc::pid_t {
    // SAFETY: `getpid` only gives the pid of the process.
    unsafe { libc::getpid() }
}

/// Keeps this process as purba, unless one is kept.
pub fn keep_purba() {
    let _ = PURBA.compare_exchange(0, pid(), Ordering::SeqCst, Ordering::SeqCst);
}

/// Whether this process is purba, and not a zygote or a test's process.
pub fn is_purba() -> bool {
    PURBA.load(Ordering::SeqCst) == pid()
}

/// Keeps `pid` as the zygote that runs now, or 0 once it ended. A first interrupt
/// that arrived before this call found no zygote to go to, so the zygote gets it
/// here.
fn follow_zygote(pid: libc::pid_t) {
    ZYGOTE.store(pid, Ordering::SeqCst);
    let signum = interrupt::arrived();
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
    let signum = interrupt::arrived();
    if signum != 0 && pid != 0 && !interrupt::met() {
        forward(signum);
    }
}

/// Keeps `pid` as the reader that runs now, or 0 once it ended. In the test's
/// process, a first interrupt that arrived before this call found no reader to
/// go to, so the reader gets it here.
pub fn follow_reader(pid: libc::pid_t) {
    READER.store(pid, Ordering::SeqCst);
    let signum = interrupt::arrived();
    if signum != 0 && !is_purba() {
        forward(signum);
    }
}

/// The pid that `follow_reader` keeps.
#[cfg(test)]
pub fn reader() -> libc::pid_t {
    READER.load(Ordering::SeqCst)
}

/// Sends `signum` from purba to the test's process that runs now, or else to
/// the zygote. The test's process sends it to its reader. It calls only
/// functions that a signal handler may call.
pub fn forward(signum: libc::c_int) {
    let pid = if is_purba() {
        match TEST.load(Ordering::SeqCst) {
            0 => ZYGOTE.load(Ordering::SeqCst),
            test => test,
        }
    } else {
        READER.load(Ordering::SeqCst)
    };
    signal(pid, signum);
}

/// Kills the test's process, the zygote and the reader that run now, and says
/// whether one ran. The test's process goes first, so that it forks no further
/// reader. It calls only functions that a signal handler may call.
pub fn kill_each() -> bool {
    let mut killed = false;
    for process in [&TEST, &ZYGOTE, &READER] {
        killed |= signal(process.load(Ordering::SeqCst), libc::SIGKILL);
    }
    killed
}

/// Sends `signum` to the process `pid`, and says whether there was one: 0 is
/// no process.
#[expect(
    clippy::disallowed_methods,
    reason = "this module signals each process of a run"
)]
fn signal(pid: libc::pid_t, signum: libc::c_int) -> bool {
    if pid > 0 {
        // SAFETY: `kill` takes a pid that purba forked, and a signal that the
        // kernel sent, or `SIGKILL`.
        unsafe { libc::kill(pid, signum) };
    }
    pid > 0
}

/// The words of the module's process that ended with the wait status
/// `status`: `the module's process died by SIGKILL`.
pub fn gone(status: libc::c_int) -> String {
    format!("the module's process {}", ended(status))
}

/// What a process that ended before `what` gives, from its wait status: `its
/// process died by SIGABRT`, or `its process exited 3 before <what>`.
pub fn lost(status: libc::c_int, what: &str) -> String {
    if libc::WIFSIGNALED(status) {
        format!("its process {}", ended(status))
    } else {
        format!("its process {} before {what}", ended(status))
    }
}

/// The text of how a process ended, from its wait status: `died by SIGABRT`,
/// or `exited 3`.
fn ended(status: libc::c_int) -> String {
    if libc::WIFSIGNALED(status) {
        format!("died by {}", signal_name(libc::WTERMSIG(status)))
    } else {
        format!("exited {}", libc::WEXITSTATUS(status))
    }
}

/// The name of `signum`, as `kill -l` gives it with `SIG` in front.
fn signal_name(signum: libc::c_int) -> String {
    let name = match signum {
        libc::SIGABRT => "SIGABRT",
        libc::SIGALRM => "SIGALRM",
        libc::SIGBUS => "SIGBUS",
        libc::SIGFPE => "SIGFPE",
        libc::SIGHUP => "SIGHUP",
        libc::SIGILL => "SIGILL",
        libc::SIGINT => "SIGINT",
        libc::SIGKILL => "SIGKILL",
        libc::SIGPIPE => "SIGPIPE",
        libc::SIGQUIT => "SIGQUIT",
        libc::SIGSEGV => "SIGSEGV",
        libc::SIGSYS => "SIGSYS",
        libc::SIGTERM => "SIGTERM",
        libc::SIGTRAP => "SIGTRAP",
        libc::SIGUSR1 => "SIGUSR1",
        libc::SIGUSR2 => "SIGUSR2",
        _ => return format!("signal {signum}"),
    };
    name.to_owned()
}

/// Waits for the child `pid` to end, and gives its wait status, or each error
/// of `waitpid` but `EINTR`.
#[expect(
    clippy::disallowed_methods,
    reason = "this module waits for each process of a run"
)]
fn wait(pid: libc::pid_t) -> io::Result<libc::c_int> {
    let mut status = 0;
    loop {
        // SAFETY: `waitpid` writes the status of `pid` into `status`.
        let waited = unsafe { libc::waitpid(pid, &raw mut status, 0) };
        if waited == pid {
            return Ok(status);
        }
        let error = io::Error::last_os_error();
        if error.kind() != ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

/// Sets `SIGCHLD` to its default, and gives the action that it replaced.
fn hold() -> libc::sigaction {
    // SAFETY: an all-zero `sigaction` is `SIG_DFL`, with no flag and no mask.
    let default: libc::sigaction = unsafe { std::mem::zeroed() };
    // SAFETY: as above; `sigaction` writes the old action into it.
    let mut old: libc::sigaction = unsafe { std::mem::zeroed() };
    // SAFETY: both pointers name a live `sigaction`.
    unsafe { libc::sigaction(libc::SIGCHLD, &raw const default, &raw mut old) };
    old
}

/// Puts back the action of `SIGCHLD` that [`hold`] replaced.
fn restore(old: &libc::sigaction) {
    // SAFETY: `old` is a live `sigaction`, and the old action is not asked for.
    unsafe { libc::sigaction(libc::SIGCHLD, old, std::ptr::null_mut()) };
}

/// Writes what Python buffered for stdout and stderr, so that no child writes
/// it again. A stream that is gone or that refuses the write keeps its buffer.
pub fn flush(py: Python<'_>) {
    if let Ok(sys) = py.import("sys") {
        for name in ["stdout", "stderr"] {
            if let Ok(stream) = sys.getattr(name) {
                drop(stream.call_method0("flush"));
            }
        }
    }
}
