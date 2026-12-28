//! purba's own fork, which forks a zygote, a test's process, a replay or a
//! reader. Python's hooks run around it, as they run around `os.fork`, but
//! purba's signal handlers stay in the child.
//!
//! `zygote.rs`, `forked.rs`, `interrupt.rs` and `order.rs` also call here: to
//! flush Python's buffers before a process ends, to hold `SIGCHLD` around a
//! fork, to wait for the child, to name how the child ended, and to give the
//! pid of the process.

use std::hash::{BuildHasher, DefaultHasher, Hash, Hasher};
use std::io::{self, ErrorKind};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use pyo3::types::PyAnyMethods;
use pyo3::{Bound, PyAny, Python};

/// Whether purba's own fork runs now. The child inherits it until the hooks
/// that run after the fork return.
static OWN: AtomicBool = AtomicBool::new(false);

/// The seed of the run. The first fork sets it in purba's process, and each
/// child inherits it.
static RUN_SEED: OnceLock<u64> = OnceLock::new();

/// shortcut: prototype switch, `PURBA_PROTO_SEED` = `main` (default), `keep`
/// or `seed`; a design replaces it.
pub fn mode() -> &'static str {
    static MODE: OnceLock<String> = OnceLock::new();
    MODE.get_or_init(|| std::env::var("PURBA_PROTO_SEED").unwrap_or_else(|_| "main".into()))
}

/// PROTOTYPE (#1911): the seed that `--seed` gave.
pub fn give_seed(seed: u32) {
    let _ = RUN_SEED.set(seed.into());
}

/// PROTOTYPE (#1911): the seed of the run: `--seed`, `PURBA_SEED`, or one of 32
/// bits drawn in purba's process.
pub fn run_seed() -> u64 {
    *RUN_SEED.get_or_init(|| {
        std::env::var("PURBA_SEED")
            .ok()
            .and_then(|text| text.parse().ok())
            .unwrap_or_else(|| {
                std::collections::hash_map::RandomState::new().hash_one(0) & u64::from(u32::MAX)
            })
    })
}

/// Seeds `random` from the seed of the run and `text`, in mode `seed`.
pub fn seed_random(py: Python<'_>, text: &str) {
    if mode() != "seed" {
        return;
    }
    if let Ok(random) = py.import("random") {
        drop(random.call_method1("seed", (key(text),)));
    }
}

/// A seed from the seed of the run and `text`.
pub fn key(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    (run_seed(), text).hash(&mut hasher);
    hasher.finish()
}

/// `random` and its state, when Python loaded it and the mode keeps it.
fn random_state(py: Python<'_>) -> Option<(Bound<'_, PyAny>, Bound<'_, PyAny>)> {
    if mode() == "main" {
        return None;
    }
    let random = py
        .import("sys")
        .ok()?
        .getattr("modules")
        .ok()?
        .get_item("random")
        .ok()?;
    let state = random.call_method0("getstate").ok()?;
    Some((random, state))
}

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
    if matches!(mode(), "seed" | "name" | "feed") {
        run_seed();
    }
    let kept = random_state(py);
    let seeds = crate::seeds::before_fork(py);
    OWN.store(true, Ordering::SeqCst);
    // SAFETY: the caller holds the GIL, which `PyOS_BeforeFork` needs.
    unsafe { pyo3::ffi::PyOS_BeforeFork() };
    // SAFETY: the child runs only Python and purba's own code, which Python's
    // hooks after the fork made safe to run.
    let pid = unsafe { libc::fork() };
    if pid == 0 {
        // SAFETY: this is the child of the fork that `PyOS_BeforeFork` opened.
        unsafe { pyo3::ffi::PyOS_AfterFork_Child() };
        // `random` seeds itself again after a fork: Lib/random.py L995-L996 at v3.13.13.
        if let Some((random, state)) = kept {
            drop(random.call_method1("setstate", (state,)));
        }
        crate::seeds::after_fork(py, seeds, true);
        OWN.store(false, Ordering::SeqCst);
        return Ok(Forked::Child);
    }
    let error = io::Error::last_os_error();
    // SAFETY: this is the parent of the fork that `PyOS_BeforeFork` opened.
    unsafe { pyo3::ffi::PyOS_AfterFork_Parent() };
    crate::seeds::after_fork(py, seeds, false);
    OWN.store(false, Ordering::SeqCst);
    if pid < 0 {
        Err(error)
    } else {
        Ok(Forked::Parent(pid))
    }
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
