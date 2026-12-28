//! purba's own fork, which forks a zygote, a test's process, a replay or a
//! reader. Python's hooks run around it, as they run around `os.fork`, but
//! purba's signal handlers stay in the child.
//!
//! `zygote.rs`, `forked.rs`, `interrupt.rs`, `order.rs` and `hand.rs` also call
//! here: to flush Python's buffers before a process ends, to hold `SIGCHLD`
//! around a fork, to wait for the child, to let a debugger answer during a wait,
//! to name how the child ended, and to give the pid of the process.

use std::io::{self, ErrorKind};
use std::sync::atomic::{AtomicBool, Ordering};

use pyo3::exceptions::PyDeprecationWarning;
use pyo3::sync::PyOnceLock;
use pyo3::types::PyAnyMethods;
use pyo3::{Py, PyAny, PyResult, Python};

/// Whether purba's own fork runs now. The child inherits it until the hooks
/// that run after the fork return.
static OWN: AtomicBool = AtomicBool::new(false);

/// The side of a fork that a process is on.
pub enum Forked {
    Child,
    Parent(libc::pid_t),
}

/// Forks the process, after it writes what Python buffered for stdout and
/// stderr. The fork runs the hooks of `os.register_at_fork`, and the child
/// reinitializes Python's threads and locks, as `os.fork` does:
/// <https://github.com/python/cpython/blob/v3.15.2/Modules/posixmodule.c#L8707-L8727>
///
/// # Errors
///
/// The operating system refused the fork.
pub fn fork(py: Python<'_>) -> io::Result<Forked> {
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
        return Ok(Forked::Child);
    }
    let error = io::Error::last_os_error();
    // SAFETY: this is the parent of the fork that `PyOS_BeforeFork` opened.
    unsafe { pyo3::ffi::PyOS_AfterFork_Parent() };
    OWN.store(false, Ordering::SeqCst);
    if pid < 0 {
        Err(error)
    } else {
        Ok(Forked::Parent(pid))
    }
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

/// Forks as [`fork`] does, but through the `os.fork` of a debugger, if one
/// follows, so that it attaches to the child.
///
/// # Errors
///
/// The operating system refused the fork, or the debugger raised in this process.
pub fn fork_followed(py: Python<'_>) -> io::Result<Forked> {
    let Some(following) = following(py) else {
        return fork(py);
    };
    let parent = pid();
    flush(py);
    OWN.store(true, Ordering::SeqCst);
    let forked = quiet(py, || following.call0(py)).and_then(|pid| pid.extract(py));
    OWN.store(false, Ordering::SeqCst);
    // A debugger that cannot attach raises in the child too, so what it gave
    // does not say which side this is.
    if pid() != parent {
        return Ok(Forked::Child);
    }
    forked.map(Forked::Parent).map_err(io::Error::other)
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
pub fn wait(pid: libc::pid_t) -> io::Result<libc::c_int> {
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

/// Sets `SIGCHLD` to its default, and gives the action that it replaced. A
/// process that ignores `SIGCHLD` keeps no status of a child for `waitpid`:
/// <https://pubs.opengroup.org/onlinepubs/9799919799/functions/wait.html>
pub fn hold() -> libc::sigaction {
    // SAFETY: an all-zero `sigaction` is `SIG_DFL`, with no flag and no mask.
    let default: libc::sigaction = unsafe { std::mem::zeroed() };
    // SAFETY: as above; `sigaction` writes the old action into it.
    let mut old: libc::sigaction = unsafe { std::mem::zeroed() };
    // SAFETY: both pointers name a live `sigaction`.
    unsafe { libc::sigaction(libc::SIGCHLD, &raw const default, &raw mut old) };
    old
}

/// Puts back the action of `SIGCHLD` that [`hold`] replaced.
pub fn restore(old: &libc::sigaction) {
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
