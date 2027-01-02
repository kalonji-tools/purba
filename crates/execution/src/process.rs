//! Each process of a run: its fork, its pid, each signal that another process
//! of the run sends it, and the wait for its end. [`Wake`] is what purba itself
//! waits on, for a frame, the end of its zygote and an interrupt at once.
//!
//! Python's hooks run around each fork but the guard's, as they run around
//! `os.fork`, and purba's signal handlers stay in the child. `interrupt.rs` holds
//! those handlers, and asks here who gets an interrupt.
//!
//! This module also holds what each process writes, gives a debugger the terminal,
//! lets a debugger answer during a wait, flushes Python's buffers, and names how a
//! process ended.

use std::fs::File;
use std::io::{self, ErrorKind, Read, Write};
use std::os::fd::{AsRawFd, IntoRawFd};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use pyo3::exceptions::PyDeprecationWarning;
use pyo3::sync::PyOnceLock;
use pyo3::types::PyAnyMethods;
use pyo3::{Py, PyAny, PyResult, Python};

use crate::interrupt;

mod clock;
mod guard;
mod held;
mod holder;
mod terminal;

pub use clock::{ASK, Clock, Timed};
pub use guard::Guard;
pub use guard::STOCKS;
use guard::{Page, page};
pub use held::{Held, Wrote, cpython_writes, fill_streams, forget_load, read_again, write_to};
pub use holder::Holders;
use holder::Socket;
pub use terminal::{debugged, given, name_stops, see_debuggers, take_back};

/// The seat of the case that this process runs. A zygote sets it before each fork, and the
/// process that it forks inherits it.
static SEAT: AtomicUsize = AtomicUsize::new(0);

/// The action of `SIGCHLD` that the module of a zygote left, once the zygote forked. The
/// children of a zygote can overlap, so only its end gives the action back.
static OF_MODULE: Mutex<Option<libc::sigaction>> = Mutex::new(None);

/// The pid of purba, which `keep_purba` keeps. A zygote and a test's process
/// inherit it, so each knows that it is not purba.
static PURBA: AtomicI32 = AtomicI32::new(0);

/// Whether the process of purba adopted before the run, which [`run_ended`] gives back.
#[cfg(target_os = "linux")]
static ADOPTED_BEFORE: AtomicBool = AtomicBool::new(false);

/// The action of `SIGCHLD` that purba's own process started with, and whether
/// its mask held the signal. Each zygote puts both back. purba's own process
/// keeps [`child_ended`] from its first holder or zygote on, which `exec` turns into the
/// default. Linux keeps an ignored `SIGCHLD` across `exec`, which POSIX leaves to
/// each system:
/// <https://pubs.opengroup.org/onlinepubs/9799919799/functions/exec.html>
static INHERITED: OnceLock<(libc::sigaction, bool)> = OnceLock::new();

/// What wakes purba's own process, from its first holder or zygote on. It also wakes a holder,
/// and a zygote that forks tests.
static WAKE: Wake = Wake::none();

/// Where the child of purba's own fork that runs now keeps its pid, or null while none
/// runs. The child inherits it until the hooks that run after the fork return.
static OWN: AtomicPtr<AtomicI32> = AtomicPtr::new(ptr::null_mut());

/// Whether this process is the child of purba's own fork, and kept its pid. A hook after
/// that fork can fork too, and the process that the hook makes is no process of the run.
static KEEPS: AtomicBool = AtomicBool::new(false);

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
    /// It holds a shared stock, whose pid sits at this place of the page.
    Stock(usize),
    /// It loads libraries, and forks zygotes and further holders.
    Holder,
}

impl Role {
    /// Where `page` holds the pid of a process of this role.
    fn of(self, page: &Page) -> &AtomicI32 {
        match self {
            Self::Zygote => &page.zygote,
            Self::Test | Self::Replay => &page.seats[seat()].test,
            Self::Reader => &page.seats[seat()].reader,
            Self::Stock(at) => &page.stocks[at],
            Self::Holder => &page.holder,
        }
    }
}

/// The side of a fork that a process is on.
pub enum Forked {
    Child,
    Parent(Child),
}

/// A process that this one forked, or that a holder forked for purba, and that it waits for
/// once.
#[must_use = "a child that nothing waits for stays a zombie"]
pub struct Child {
    pid: libc::pid_t,
    /// The action of `SIGCHLD` that the wait puts back, or `None` for a
    /// zygote, as `INHERITED` says.
    replaced: Option<libc::sigaction>,
    /// The socket to the holder that forked it, if one did.
    holder: Option<Arc<Socket>>,
    /// Whether the stand-in zygote of a test ended.
    #[cfg(test)]
    stand_in: Option<std::sync::Arc<AtomicBool>>,
}

/// Forks a process for `role`. A debugger that follows purba's forks attaches
/// to a zygote and to a test's process, and to no process that reads an
/// expectation alone.
///
/// This process does not ignore `SIGCHLD` while the child runs, since one that
/// ignores it keeps no status of a child for `waitpid`:
/// <https://pubs.opengroup.org/onlinepubs/9799919799/functions/wait.html>
/// The end of a holder, of a zygote, of a test's process or of a replay rings the [`Wake`] of
/// the process that forked it. The child gets back the action that was replaced.
///
/// It calls `forking` just before the fork, after the `before` hooks of
/// `os.register_at_fork`. Under a debugger that follows the fork, it calls `forking`
/// first, and those hooks run after it.
///
/// # Errors
///
/// The operating system refused the fork, or the debugger raised before it forked.
pub fn fork(py: Python<'_>, role: Role, forking: impl FnOnce()) -> io::Result<Forked> {
    let of_purba = matches!(role, Role::Zygote | Role::Stock(_) | Role::Holder);
    let (action, replaced) = if of_purba {
        // Each fork of purba itself does this, since a program that calls `_main` twice can take
        // the signal between the runs.
        let found = (hold(child_ended_action()), unmask_child());
        (INHERITED.get_or_init(|| found).0, None)
    } else if matches!(role, Role::Test | Role::Replay) {
        let found = hold(child_ended_action());
        let mut of_module = OF_MODULE.lock().unwrap_or_else(PoisonError::into_inner);
        (*of_module.get_or_insert(found), None)
    } else {
        let action = hold(libc::SIG_DFL);
        (action, Some(action))
    };
    let forked = match role {
        Role::Zygote | Role::Test => fork_followed(py, role, forking),
        Role::Replay | Role::Reader | Role::Stock(_) | Role::Holder => {
            fork_unfollowed(py, role, forking)
        }
    };
    let leads = |pid: libc::pid_t| {
        if matches!(role, Role::Stock(_)) {
            // Both sides call this, so that neither signals the group before it is there.
            // SAFETY: `setpgid` takes this process or its child, and changes only its group.
            unsafe { libc::setpgid(pid, 0) };
        }
    };
    match forked {
        Ok(None) => {
            restore(&action);
            if of_purba {
                leave_purba();
            } else if matches!(role, Role::Test | Role::Replay) {
                WAKE.close();
                // A test can run purba, whose zygotes have modules of their own.
                *OF_MODULE.lock().unwrap_or_else(PoisonError::into_inner) = None;
                sit();
            }
            leads(0);
            Ok(Forked::Child)
        }
        Ok(Some(pid)) => {
            // The child can take a moment to put its own pid there. A holder can have taken its
            // own pid off again.
            if !matches!(role, Role::Holder) {
                role.of(page()).store(pid, Ordering::SeqCst);
            }
            leads(pid);
            Ok(Forked::Parent(Child {
                pid,
                replaced,
                holder: None,
                #[cfg(test)]
                stand_in: None,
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

/// Runs in each process that `os.fork` makes, before each hook that a module registered.
/// A process that purba forks keeps its pid here, so that a signal to each process of
/// the run reaches it while such a hook runs. An interrupt that came during the fork found
/// no pid here, so the process sends itself that interrupt now. After a second interrupt,
/// the process ends.
pub fn in_child() {
    guard::leave();
    holder::leave();
    // SAFETY: `OWN` is null, or points into the page of the run or into a static.
    let Some(kept) = (unsafe { OWN.load(Ordering::SeqCst).as_ref() }) else {
        return;
    };
    if KEEPS.swap(true, Ordering::SeqCst) {
        return;
    }
    kept.store(pid(), Ordering::SeqCst);
    if killed() {
        // SAFETY: `_exit` takes any code, and ends the process.
        unsafe { libc::_exit(0) }
    }
    let signum = stopped();
    if signum != 0 && interrupt::arrived() == 0 && !interrupt::met() {
        // SAFETY: `raise` takes the number of an interrupt signal.
        unsafe { libc::raise(signum) };
    }
}

impl Child {
    pub const fn pid(&self) -> libc::pid_t {
        self.pid
    }

    /// Waits for the process to end, and gives its wait status, or `None` when
    /// another wait of this process took it. purba never waits for a zygote here:
    /// it asks [`Child::ended`].
    ///
    /// # Panics
    ///
    /// `waitpid` failed in another way.
    pub fn wait(&self) -> Option<libc::c_int> {
        let waited = wait(self.pid, 0);
        if let Some(replaced) = &self.replaced {
            restore(replaced);
        }
        match waited {
            Ok(status) => status,
            Err(error) if error.raw_os_error() == Some(libc::ECHILD) => None,
            Err(error) => panic!("purba cannot wait for its child {}: {error}", self.pid),
        }
    }

    /// The wait status of the process once it ended, or `None` while it runs.
    ///
    /// # Errors
    ///
    /// Another part of the program took the status.
    pub fn now(&self) -> io::Result<Option<libc::c_int>> {
        wait(self.pid, libc::WNOHANG)
    }

    /// The wait status of the process once it ended, or `None` while it runs. It
    /// waits for nothing. An error of `waitpid`, such as when another part of the
    /// program took the status, gives the status 0, so that purba still prints its
    /// whole report.
    pub fn ended(&self) -> Option<libc::c_int> {
        #[cfg(test)]
        if let Some(ended) = &self.stand_in {
            return ended.load(Ordering::SeqCst).then_some(0);
        }
        if let Some(holder) = &self.holder {
            return holder.reaped(self.pid);
        }
        wait(self.pid, libc::WNOHANG).unwrap_or(Some(0))
    }

    /// The socket on which its holder says that the process ended, while that holder runs.
    pub fn holder(&self) -> Option<&File> {
        self.holder.as_ref()?.open()
    }

    /// How long, in milliseconds, a wait for the end of the process can last before purba asks
    /// [`Child::ended`] again, or -1 when that end wakes purba.
    pub fn look(&self) -> libc::c_int {
        /// On macOS, nothing tells purba of the end of a process whose holder ended first.
        const LOOK: libc::c_int = 50;
        if self.holder.is_some() && self.holder().is_none() {
            LOOK
        } else {
            -1
        }
    }

    /// What [`Child::ended`] gives for a process that held a shared stock. Once that ended,
    /// this kills what is left of its process group, before another process can get its pid.
    pub fn stock_ended(&self) -> Option<libc::c_int> {
        let status = wait_then(self.pid, libc::WNOHANG, |pid| {
            kill(pid);
            page().takes_off(pid);
        });
        status.unwrap_or(Some(0))
    }

    /// The stand-in zygote of a test, which ends with the status 0 once `ended`
    /// holds.
    #[cfg(test)]
    pub const fn stand_in(ended: std::sync::Arc<AtomicBool>) -> Self {
        Self {
            pid: 0,
            replaced: None,
            holder: None,
            stand_in: Some(ended),
        }
    }
}

/// What purba waits on: a pipe that a signal handler can write to. A signal that
/// lands just before the wait, or on another thread, then still ends it.
pub struct Wake {
    /// The end that the wait reads, or -1 while no pipe is open.
    read: AtomicI32,
    /// The end that a signal handler writes to, or -1 while no pipe is open.
    write: AtomicI32,
}

impl Wake {
    /// A wake with no pipe yet.
    pub const fn none() -> Self {
        Self {
            read: AtomicI32::new(-1),
            write: AtomicI32::new(-1),
        }
    }

    /// Opens the pipe, unless it is open.
    ///
    /// # Errors
    ///
    /// The operating system refused the pipe.
    pub fn open(&self) -> io::Result<()> {
        if self.read.load(Ordering::SeqCst) >= 0 {
            return Ok(());
        }
        let (read, write) = io::pipe()?;
        // A signal handler must never wait on a full pipe.
        // SAFETY: `write` is an open descriptor, and `F_SETFL` sets only its flags.
        if unsafe { libc::fcntl(write.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) } < 0 {
            return Err(io::Error::last_os_error());
        }
        self.read.store(read.into_raw_fd(), Ordering::SeqCst);
        self.write.store(write.into_raw_fd(), Ordering::SeqCst);
        Ok(())
    }

    /// Closes the copy of the pipe that a fork gave this process. A purba that a
    /// test runs in its own process then opens one of its own.
    fn close(&self) {
        for end in [&self.read, &self.write] {
            let end = end.swap(-1, Ordering::SeqCst);
            if end >= 0 {
                // SAFETY: `end` is open, and only this wake holds it.
                unsafe { libc::close(end) };
            }
        }
    }

    /// Ends the wait that runs now, or the next one. It calls only functions that a
    /// signal handler may call.
    pub fn ring(&self) {
        let write = self.write.load(Ordering::SeqCst);
        if write >= 0 {
            // SAFETY: `write` reads one byte of a live array. A full pipe refuses it,
            // and then wakes the wait by what it holds.
            unsafe { libc::write(write, [0_u8].as_ptr().cast(), 1) };
        }
    }

    /// Waits until one of `pipes` holds bytes or its end, until the wake rings, or for
    /// `limit` milliseconds, where -1 is no limit. Gives the place of each pipe that holds
    /// bytes or its end. Each other end of the wait gives none, a signal too.
    #[expect(
        clippy::disallowed_methods,
        reason = "purba's one loop waits here, and so does a zygote"
    )]
    pub fn wait<'f>(
        &self,
        pipes: impl IntoIterator<Item = Option<&'f File>>,
        limit: libc::c_int,
    ) -> Vec<usize> {
        let read = self.read.load(Ordering::SeqCst);
        // `poll` passes by a negative descriptor:
        // <https://pubs.opengroup.org/onlinepubs/9799919799/functions/poll.html>
        let pipes = pipes
            .into_iter()
            .map(|pipe| pipe.map_or(-1, AsRawFd::as_raw_fd));
        let mut waits: Vec<_> = std::iter::once(read)
            .chain(pipes)
            .map(|fd| libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            })
            .collect();
        let count = libc::nfds_t::try_from(waits.len()).unwrap_or(libc::nfds_t::MAX);
        // SAFETY: `waits` holds `count` live entries.
        if unsafe { libc::poll(waits.as_mut_ptr(), count, limit) } <= 0 {
            return Vec::new();
        }
        if waits[0].revents != 0 {
            // SAFETY: `read` writes at most 64 bytes into a live array. What it leaves
            // wakes the next wait.
            unsafe { libc::read(read, [0_u8; 64].as_mut_ptr().cast(), 64) };
        }
        let sent = waits[1..].iter().enumerate();
        sent.filter(|(_, wait)| wait.revents != 0)
            .map(|(at, _)| at)
            .collect()
    }
}

/// The wake of purba's own process, of a holder or of a zygote, whose pipe it opens once.
///
/// # Errors
///
/// The operating system refused its pipe.
pub fn wake() -> io::Result<&'static Wake> {
    WAKE.open()?;
    Ok(&WAKE)
}

/// Rings the wake of this process. It calls only functions that a signal handler may call.
pub fn ring() {
    WAKE.ring();
}

/// Runs in purba, in a holder and in a zygote as one of its children ends. It gives the
/// interrupted code back its `errno`.
extern "C" fn child_ended(_: libc::c_int) {
    let errno = interrupt::errno();
    // SAFETY: `errno` is the address of this thread's `errno`.
    let saved = unsafe { *errno };
    ring();
    // SAFETY: as above.
    unsafe { *errno = saved };
}

/// [`child_ended`], as the operating system holds it.
fn child_ended_action() -> libc::sighandler_t {
    child_ended as extern "C" fn(libc::c_int) as libc::sighandler_t
}

/// Runs in a holder, a zygote and the process of a shared stock as each one starts. It closes
/// its copy of purba's wake, and masks `SIGCHLD` again if purba's parent did.
fn leave_purba() {
    WAKE.close();
    guard::leave();
    holder::leave();
    if INHERITED.get().is_some_and(|(_, masked)| *masked) {
        interrupt::change_mask(libc::SIG_BLOCK, &[libc::SIGCHLD]);
    }
}

/// Lets `SIGCHLD` reach this thread, and says whether its mask held the signal. A
/// parent can mask it, and `exec` keeps the mask.
fn unmask_child() -> bool {
    let masked = interrupt::masked(libc::SIGCHLD);
    if masked {
        interrupt::change_mask(libc::SIG_UNBLOCK, &[libc::SIGCHLD]);
    }
    masked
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
fn fork_unfollowed(
    py: Python<'_>,
    role: Role,
    forking: impl FnOnce(),
) -> io::Result<Option<libc::pid_t>> {
    flush(py);
    starts(role);
    // SAFETY: the caller holds the GIL, which `PyOS_BeforeFork` needs.
    unsafe { pyo3::ffi::PyOS_BeforeFork() };
    forking();
    // SAFETY: the child runs only Python and purba's own code, which Python's
    // hooks after the fork made safe to run.
    let pid = unsafe { libc::fork() };
    if pid == 0 {
        // SAFETY: this is the child of the fork that `PyOS_BeforeFork` opened.
        unsafe { pyo3::ffi::PyOS_AfterFork_Child() };
        OWN.store(ptr::null_mut(), Ordering::SeqCst);
        return Ok(None);
    }
    let error = io::Error::last_os_error();
    // SAFETY: this is the parent of the fork that `PyOS_BeforeFork` opened.
    unsafe { pyo3::ffi::PyOS_AfterFork_Parent() };
    OWN.store(ptr::null_mut(), Ordering::SeqCst);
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

/// Whether a debugger follows each process that purba forks.
pub fn followed(py: Python<'_>) -> bool {
    following(py).is_some()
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
/// if one follows, so that it attaches to the child. When it raises after it forked, the
/// child goes on with no debugger.
///
/// # Errors
///
/// The operating system refused the fork, or the debugger raised before it forked.
fn fork_followed(
    py: Python<'_>,
    role: Role,
    forking: impl FnOnce(),
) -> io::Result<Option<libc::pid_t>> {
    let Some(following) = following(py) else {
        return fork_unfollowed(py, role, forking);
    };
    let (mut learns, mut tells) = io::pipe()?;
    let parent = pid();
    flush(py);
    starts(role);
    forking();
    let forked = quiet(py, || following.call0(py)).and_then(|pid| pid.extract(py));
    OWN.store(ptr::null_mut(), Ordering::SeqCst);
    // A debugger that cannot attach raises in the child too, so what it gave
    // does not say which side this is.
    if pid() != parent {
        drop(tells.write_all(&pid().to_ne_bytes()));
        return Ok(None);
    }
    drop(tells);
    let mut own = [0; 4];
    match forked {
        Ok(child) if child != 0 => Ok(Some(child)),
        // The debugger raised, or gave no pid, so the child tells its own. The pipe ends
        // with no pid when the debugger forked nothing.
        _ if py.detach(|| learns.read_exact(&mut own)).is_ok() => {
            Ok(Some(libc::pid_t::from_ne_bytes(own)))
        }
        forked => forked.map(Some).map_err(io::Error::other),
    }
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

/// Says that purba's own fork of a process of `role` runs now.
fn starts(role: Role) {
    KEEPS.store(false, Ordering::SeqCst);
    OWN.store(ptr::from_ref(role.of(page())).cast_mut(), Ordering::SeqCst);
}

/// Whether purba's own fork runs now.
pub fn own() -> bool {
    !OWN.load(Ordering::SeqCst).is_null()
}

/// The clock of what is `timed` in this run, of the case at `seat` when a case is.
pub fn clock(timed: Timed, seat: usize) -> &'static Clock {
    page().clock(timed, seat)
}

/// The seat of the case that this process runs.
pub fn seat() -> usize {
    SEAT.load(Ordering::SeqCst)
}

/// Says that this zygote forks a process for the case at `seat` from now on, and points the
/// streams of both at `held`, which takes what the case writes. So what a fork hook of the
/// module writes stands below the case that it runs for.
pub fn forks_for(seat: usize, held: &Held) {
    SEAT.store(seat, Ordering::SeqCst);
    held::sit(held);
}

/// In a process that a zygote just forked: points the pipe of its stack at that of its seat.
fn sit() {
    let own = page().seats[seat()].stacks[1].load(Ordering::SeqCst);
    if own >= 0 && own != stacks() {
        // SAFETY: both are open, and `dup2` only points the second at the first.
        unsafe {
            libc::dup2(own, stacks());
            libc::fcntl(stacks(), libc::F_SETFD, libc::FD_CLOEXEC);
        }
    }
}

/// Whether the case of this process has its turn of the debugger.
pub fn has_turn() -> bool {
    page().seats[seat()].turn.load(Ordering::SeqCst)
}

/// Says whether the case at `seat` has its turn of the debugger.
pub fn give_turn(seat: usize, has: bool) {
    page().seats[seat].turn.store(has, Ordering::SeqCst);
}

/// In a zygote that forks no further test: gives `SIGCHLD` back the action that its module
/// left.
pub fn forks_no_more() {
    let of_module = OF_MODULE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    if let Some(action) = of_module {
        restore(&action);
    }
}

/// The end to write of the pipe that takes the stack of this process as the guard asks it to
/// stop, or -1. Python keeps the number from before the fork, so [`sit`] points that one at
/// the pipe of the seat.
pub fn stacks() -> libc::c_int {
    page().seats[0].stacks[1].load(Ordering::SeqCst)
}

/// Takes what the pipe of the stacks of `seat` holds.
pub fn take_stacks(seat: usize) -> Vec<u8> {
    let read = page().seats[seat].stacks[0].load(Ordering::SeqCst);
    let mut taken = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        // SAFETY: `read` writes at most the length of `chunk` into it.
        let got = unsafe { libc::read(read, chunk.as_mut_ptr().cast(), chunk.len()) };
        match usize::try_from(got) {
            Ok(length @ 1..) => taken.extend_from_slice(&chunk[..length]),
            _ => return taken,
        }
    }
}

/// The pid of this process.
pub fn pid() -> libc::pid_t {
    // SAFETY: `getpid` only gives the pid of the process.
    unsafe { libc::getpid() }
}

/// Keeps this process as purba, unless one is kept. On Linux, purba then adopts each
/// process below it whose parent ends, until [`run_ended`]. A fork does not inherit that:
/// <https://man7.org/linux/man-pages/man2/PR_SET_CHILD_SUBREAPER.2const.html>
pub fn keep_purba() {
    let _ = PURBA.compare_exchange(0, pid(), Ordering::SeqCst, Ordering::SeqCst);
    #[cfg(target_os = "linux")]
    if is_purba() {
        let mut before: libc::c_int = 0;
        // SAFETY: the option writes one integer into `before`.
        unsafe { libc::prctl(libc::PR_GET_CHILD_SUBREAPER, &raw mut before, 0, 0, 0) };
        ADOPTED_BEFORE.store(before != 0, Ordering::SeqCst);
        adopt(true);
    }
}

/// Lets purba adopt only if its process did so before the run. A program that called
/// `_main` can go on, and does not wait for a process that it never started.
#[cfg(target_os = "linux")]
pub fn run_ended() {
    if is_purba() {
        adopt(ADOPTED_BEFORE.load(Ordering::SeqCst));
    }
}

/// Sets whether this process adopts each process below it whose parent ends.
#[cfg(target_os = "linux")]
fn adopt(orphans: bool) {
    // SAFETY: the option takes one integer, and changes only this process.
    unsafe {
        libc::prctl(
            libc::PR_SET_CHILD_SUBREAPER,
            libc::c_ulong::from(orphans),
            0,
            0,
            0,
        )
    };
}

/// The pid of purba, or 0 while none is kept.
#[cfg(target_os = "linux")]
pub fn purba() -> libc::pid_t {
    PURBA.load(Ordering::SeqCst)
}

/// Takes the status of each process in `adopted` that ended, so that its pid goes away.
/// It leaves the status of the zygote and of each shared stock to [`Child::ended`]. It can take
/// that of a holder, which purba does not read once the libraries loaded. A purba
/// that runs in the process of a test adopts nothing, so it takes no status here.
#[cfg(target_os = "linux")]
pub fn clear(adopted: Vec<libc::pid_t>) {
    if is_purba() {
        let zygote = page().zygote.load(Ordering::SeqCst);
        let mine = |pid: &libc::pid_t| *pid == zygote || page().is_stock(*pid);
        for pid in adopted.into_iter().filter(|pid| !mine(pid)) {
            drop(wait(pid, libc::WNOHANG));
        }
    }
}

/// Whether this process is purba, and not a zygote or a test's process.
pub fn is_purba() -> bool {
    PURBA.load(Ordering::SeqCst) == pid()
}

/// Whether the process of a test or of a replay still runs, once the page holds its pid.
/// purba asks this after the zygote ended, since no frame then says that the process ended.
/// If purba adopted that process, the process has its pid until [`clear`]. Else nobody took
/// that pid off the page, so this does.
pub fn test_runs() -> bool {
    let mut one_runs = false;
    for seat in page().seats {
        let test = seat.test.load(Ordering::SeqCst);
        let runs = test != 0 && exists(test);
        if test != 0 && !runs {
            page().takes_off(test);
        }
        one_runs |= runs;
    }
    one_runs
}

/// The pid of the reader that runs now, or 0.
#[cfg(test)]
pub fn reader() -> libc::pid_t {
    page().seats[seat()].reader.load(Ordering::SeqCst)
}

/// Notes that the interrupt `signum` reached this process, as [`Page::reached`] says. It
/// calls only functions that a signal handler may call.
pub fn reached(signum: libc::c_int) {
    page().reached(pid(), signum, |pid, signum| {
        signal(pid, signum);
    });
}

/// The number of the first interrupt signal that reached a process of the run, or 0.
pub fn stopped() -> libc::c_int {
    page().first.load(Ordering::SeqCst)
}

/// Whether a second interrupt ended each process of the run.
pub fn killed() -> bool {
    page().killed.load(Ordering::SeqCst)
}

/// Kills the test's process, the zygote, the holder that loads a library, the reader and the
/// process group of each shared stock that run now, and says whether one ran. The test's
/// process goes first, so that it forks no further reader. It calls only functions that a
/// signal handler may call.
pub fn kill_each() -> bool {
    page().killed.store(true, Ordering::SeqCst);
    let mut killed = false;
    for pid in page().now() {
        killed |= kill(pid);
    }
    killed
}

/// The first place of the page that holds no shared stock, or `None` when each holds one.
pub fn place_of_a_stock() -> Option<usize> {
    page().free()
}

/// Notes that the `start` or the `fingerprint` of the shared stock at `place` runs from now
/// on, so that an interrupt stops it, or that none runs. Says whether an interrupt reached the
/// run before that, which then stops no such call.
pub fn calls_stock(place: Option<usize>) -> bool {
    page()
        .calls
        .store(place.unwrap_or(STOCKS), Ordering::SeqCst);
    stopped() != 0
}

/// Kills the process `pid`, and its process group when it holds a shared stock. It says
/// whether there was one. It calls only functions that a signal handler may call.
#[expect(
    clippy::disallowed_methods,
    reason = "this module signals each process of a run"
)]
fn kill(pid: libc::pid_t) -> bool {
    if page().is_stock(pid) {
        // SAFETY: the group of a process that holds a stock holds only what the stock started.
        unsafe { libc::kill(-pid, libc::SIGKILL) };
    }
    signal(pid, libc::SIGKILL)
}

/// Sends `signum` to the process `pid`, and says whether there was one: 0 is
/// no process.
#[expect(
    clippy::disallowed_methods,
    reason = "this module signals each process of a run"
)]
pub fn signal(pid: libc::pid_t, signum: libc::c_int) -> bool {
    if pid > 0 {
        // SAFETY: `kill` takes a pid that purba forked, or one that this process left
        // alive, and `SIGTERM`, `SIGKILL` or a signal that this process got.
        unsafe { libc::kill(pid, signum) };
    }
    pid > 0
}

/// Whether a process has the pid `pid`.
#[expect(
    clippy::disallowed_methods,
    reason = "this module signals each process of a run"
)]
fn exists(pid: libc::pid_t) -> bool {
    // SAFETY: the signal 0 only asks whether the process exists.
    let found = unsafe { libc::kill(pid, 0) } == 0;
    found || io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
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
/// of `waitpid` but `EINTR`. With `WNOHANG` in `options`, it gives `None` for a
/// child that still runs. No child has the pid 0, which `waitpid` takes for each child
/// of the process group, the guard too.
fn wait(pid: libc::pid_t, options: libc::c_int) -> io::Result<Option<libc::c_int>> {
    wait_then(pid, options, |pid| page().takes_off(pid))
}

/// Waits as [`wait`] does, and calls `leaves` after the child ended and before the reap. The
/// system can give the pid to another process only after the reap.
///
/// On macOS 26.7, `waitid` also gives a child that a Ctrl-Z stopped, until a wait takes that
/// status. The published kernel of macOS 26 skips such a child:
/// <https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/bsd/kern/kern_exit.c#L3412-L3419>
#[expect(
    clippy::disallowed_methods,
    reason = "this module waits for each process of a run"
)]
fn wait_then(
    pid: libc::pid_t,
    options: libc::c_int,
    leaves: impl FnOnce(libc::pid_t),
) -> io::Result<Option<libc::c_int>> {
    if pid == 0 {
        return Err(io::Error::from_raw_os_error(libc::ECHILD));
    }
    let ask = |options| {
        // SAFETY: a `siginfo_t` holds only numbers and pointers, so zeros make one, and
        // `waitid` writes only to it.
        unsafe {
            let mut met = std::mem::zeroed::<libc::siginfo_t>();
            let waited = libc::waitid(libc::P_PID, pid.unsigned_abs(), &raw mut met, options);
            (waited, met.si_pid(), met.si_code)
        }
    };
    loop {
        // `WNOWAIT` leaves the status for `waitpid`.
        match ask(libc::WEXITED | libc::WNOWAIT | options) {
            (0, 0, _) => return Ok(None),
            (0, _, libc::CLD_STOPPED) => {
                ask(libc::WSTOPPED | libc::WNOHANG);
            }
            (0, ..) => break,
            _ if io::Error::last_os_error().kind() == ErrorKind::Interrupted => {}
            // `waitpid` gives the error again.
            _ => break,
        }
    }
    leaves(pid);
    let mut status = 0;
    loop {
        // SAFETY: `waitpid` writes the status of `pid` into `status`.
        let waited = unsafe { libc::waitpid(pid, &raw mut status, options) };
        if waited >= 0 {
            return Ok((waited > 0).then_some(status));
        }
        let error = io::Error::last_os_error();
        if error.kind() != ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

/// Whether the child `pid` of this process has not ended. It takes no status, so a wait of
/// the tester's code still gets it. `proc_pidinfo` cannot tell: it no longer shows a process
/// that exits, while a wait gives no status yet:
/// <https://github.com/apple-oss-distributions/xnu/blob/f6217f891a/bsd/kern/proc_info.c#L2174>
#[cfg(target_os = "macos")]
#[expect(
    clippy::disallowed_methods,
    reason = "this module waits for each process of a run"
)]
pub fn runs(pid: libc::pid_t) -> bool {
    // SAFETY: each field of a `siginfo_t` can be zero.
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    let options = libc::WEXITED | libc::WNOWAIT | libc::WNOHANG;
    // SAFETY: the call writes `info` alone.
    let waited = unsafe { libc::waitid(libc::P_PID, pid.unsigned_abs(), &raw mut info, options) };
    // A child that only stopped can give an answer too, as [`wait_then`] says.
    waited == 0 && (info.si_pid == 0 || info.si_code == libc::CLD_STOPPED)
}

/// Gives `SIGCHLD` the handler `handler`, and gives the action that it replaced.
/// A child that only stops sends no signal. The signal ends a `poll` that it lands in,
/// and a few other calls, such as `select`. Each other system call goes on.
fn hold(handler: libc::sighandler_t) -> libc::sigaction {
    // SAFETY: an all-zero `sigaction` is `SIG_DFL`, with no flag and no mask.
    let mut new: libc::sigaction = unsafe { std::mem::zeroed() };
    new.sa_sigaction = handler;
    new.sa_flags = libc::SA_NOCLDSTOP | libc::SA_RESTART | libc::SA_ONSTACK;
    // SAFETY: as above; `sigaction` writes the old action into it.
    let mut old: libc::sigaction = unsafe { std::mem::zeroed() };
    // SAFETY: both pointers name a live `sigaction`.
    unsafe { libc::sigaction(libc::SIGCHLD, &raw const new, &raw mut old) };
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

#[cfg(test)]
mod tests {
    use super::*;

    use std::time::{Duration, Instant};

    // A mark counts for each process that this one starts, also for one of another test. So
    // the test runs its own binary again, and the inner run makes the checks.
    #[test]
    #[cfg(target_os = "linux")]
    fn purba_clears_what_it_adopted_and_gives_back_what_the_program_had() {
        use crate::watch::{adopted, mark};
        use std::process::{Child as Started, Command};

        const INNER: &str = "PURBA_CLEARS";
        const TEST_NAME: &str =
            "process::tests::purba_clears_what_it_adopted_and_gives_back_what_the_program_had";
        if std::env::var_os(INNER).is_none() {
            let inner = Command::new(std::env::current_exe().expect("the test knows its binary"))
                .args(["--exact", TEST_NAME, "--nocapture"])
                .env(INNER, "1")
                .output()
                .expect("the inner run starts");
            let said = String::from_utf8_lossy(&inner.stdout);
            assert!(
                inner.status.success() && said.contains("1 passed"),
                "the inner run passes: {said}{}",
                String::from_utf8_lossy(&inner.stderr)
            );
            return;
        }
        let ended = |code: &str| -> Started {
            let child = Command::new("sh").args(["-c", code]).spawn();
            let child = child.expect("a shell starts");
            let stat = format!("/proc/{}/stat", child.id());
            while !std::fs::read_to_string(&stat).is_ok_and(|stat| stat.contains(") Z ")) {
                std::thread::sleep(Duration::from_millis(1));
            }
            child
        };
        for before in [true, false] {
            adopt(before);
            keep_purba();
            run_ended();
            let mut after: libc::c_int = 0;
            // SAFETY: the option writes one integer into `after`.
            unsafe { libc::prctl(libc::PR_GET_CHILD_SUBREAPER, &raw mut after, 0, 0, 0) };
            assert_eq!(after != 0, before, "a program keeps its own setting");
        }

        mark(false);
        let mut own = ended("exit 5");
        mark(true);
        let (mut zygote, mut daemon) = (ended("exit 3"), ended("exit 4"));
        mark(false);
        let pid = libc::pid_t::try_from(zygote.id()).expect("a pid fits");
        page().zygote.store(pid, Ordering::SeqCst);

        clear(adopted());

        let status = own.wait().expect("a child of the program has its status");
        assert_eq!(status.code(), Some(5), "the program can still read it");
        let status = zygote.wait().expect("the zygote has its status");
        assert_eq!(status.code(), Some(3), "its end can still name its code");
        let gone = daemon.wait().expect_err("nothing is left to wait for");
        assert_eq!(gone.raw_os_error(), Some(libc::ECHILD), "its pid went away");
    }

    #[test]
    fn a_pid_leaves_the_page_while_the_system_still_holds_it() {
        let child = std::process::Command::new("sh")
            .args(["-c", "exit 3"])
            .spawn();
        let pid = libc::pid_t::try_from(child.expect("a shell starts").id()).expect("a pid fits");
        let mut held = None;

        let status = wait_then(pid, 0, |pid| held = Some(exists(pid)));

        assert_eq!(held, Some(true), "no other process can have the pid yet");
        assert_eq!(status.expect("the shell ended"), Some(3 << 8));
    }

    #[test]
    fn a_ring_before_the_wait_ends_it_and_rings_that_fill_the_pipe_never_wait() {
        let wake = Wake::none();
        wake.open().expect("a pipe opens");
        for rings in [1, 1 << 17] {
            for _ in 0..rings {
                wake.ring();
            }
            let start = Instant::now();
            assert!(wake.wait(None, 10_000).is_empty(), "no frame came");
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "a wait after {rings} rings ends at once"
            );
        }
    }

    #[test]
    fn the_end_of_a_child_ends_the_wait_though_its_signal_lands_before_it() {
        let wake = wake().expect("a pipe opens");
        child_ended(libc::SIGCHLD);
        let start = Instant::now();
        assert!(wake.wait(None, 10_000).is_empty(), "no frame came");
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "the wait ends at once"
        );
        for _ in 0..1 << 17 {
            ring();
        }
        File::open("").expect_err("no file has an empty path");
        child_ended(libc::SIGCHLD);
        assert_eq!(
            io::Error::last_os_error().raw_os_error(),
            Some(libc::ENOENT),
            "the code that the signal interrupts keeps its `errno`, though the full pipe \
             refuses the byte"
        );
    }
}
