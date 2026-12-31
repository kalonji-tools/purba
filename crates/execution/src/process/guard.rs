//! The guard, and the page that holds the pid of each other process of a run.
//!
//! purba forks the guard before its first zygote. The guard reads a pipe whose write
//! end only purba holds, so the read ends as purba dies, by SIGKILL too. It then
//! sends each process on the page SIGTERM, and SIGKILL after a grace.
//!
//! `docs/decisions/when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md`

use std::io::{self, ErrorKind};
use std::os::fd::{AsRawFd, IntoRawFd, OwnedFd, RawFd};
use std::ptr;
use std::sync::atomic::{AtomicI32, AtomicPtr, Ordering};
use std::thread::sleep;
use std::time::Duration;

use super::{exists, signal, wait};

/// The time between two looks of the guard.
const PAUSE: Duration = Duration::from_millis(10);

/// The looks of the guard between SIGTERM and SIGKILL, which take 10 s. The guard
/// counts them, and reads no clock, since a clock goes on while a Ctrl-Z holds it.
const GRACE: u32 = 1_000;

/// The looks that find no process before the guard ends. A process that a fork just
/// made can take a moment to put its pid on the page.
const EMPTY: u32 = 10;

/// The pid of each process of a run but purba and the guard, or 0.
pub struct Pids {
    /// The zygote that runs now.
    pub zygote: AtomicI32,
    /// The process of the test or of the replay that runs now.
    pub test: AtomicI32,
    /// The process that reads one expectation alone now.
    pub reader: AtomicI32,
}

impl Pids {
    const fn none() -> Self {
        Self {
            zygote: AtomicI32::new(0),
            test: AtomicI32::new(0),
            reader: AtomicI32::new(0),
        }
    }

    /// Each pid. The test's process comes first, so that a signal to each reaches it
    /// before it forks a further reader.
    const fn each(&self) -> [&AtomicI32; 3] {
        [&self.test, &self.zygote, &self.reader]
    }

    /// Each pid now, as [`Pids::each`] orders them.
    pub fn now(&self) -> [libc::pid_t; 3] {
        self.each().map(|pid| pid.load(Ordering::SeqCst))
    }
}

/// The page that the processes of the run share, or null while no run goes on.
static SHARED: AtomicPtr<Pids> = AtomicPtr::new(ptr::null_mut());

/// The pids that a process keeps for itself while no run goes on.
static ALONE: Pids = Pids::none();

/// The write end of the pipe that the guard reads, or -1.
static LIFE: AtomicI32 = AtomicI32::new(-1);

/// The pids of the run. A signal handler may call it.
pub fn pids() -> &'static Pids {
    // SAFETY: `SHARED` is null, or holds the page of the run until the run ends.
    unsafe { SHARED.load(Ordering::SeqCst).as_ref() }.unwrap_or(&ALONE)
}

/// Closes this process's copy of the pipe that the guard reads. Only purba keeps one.
pub fn leave() {
    let life = LIFE.swap(-1, Ordering::SeqCst);
    if life >= 0 {
        // SAFETY: `life` is open, and only `LIFE` held it.
        unsafe { libc::close(life) };
    }
}

/// The guard of a run and its page, which both end with the run.
#[must_use = "the run has a guard only while this lives"]
pub struct Guard {
    /// The pid of the guard, or 0 when the operating system refused it.
    pid: libc::pid_t,
    /// The page of the run whose test runs this one, or null.
    outer: *mut Pids,
}

impl Guard {
    /// Forks the guard of the run that starts now. When the operating system refuses
    /// it, the run goes on without one.
    ///
    /// # Panics
    ///
    /// The operating system gave no page.
    pub fn start() -> Self {
        // SAFETY: the call maps a new page of zeros, and touches no other memory.
        let page = unsafe {
            libc::mmap(
                ptr::null_mut(),
                size_of::<Pids>(),
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED | libc::MAP_ANON,
                -1,
                0,
            )
        };
        assert!(
            page != libc::MAP_FAILED,
            "purba cannot share a page: {}",
            io::Error::last_os_error()
        );
        let outer = SHARED.swap(page.cast(), Ordering::SeqCst);
        Self {
            pid: Self::fork().unwrap_or(0),
            outer,
        }
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "this module forks each process of a run"
    )]
    fn fork() -> io::Result<libc::pid_t> {
        let (read, write) = io::pipe()?;
        let held = crate::watch::held();
        // SAFETY: the child runs no Python, and calls only functions that a signal
        // handler may call, so a lock that another thread held does not stop it.
        match unsafe { libc::fork() } {
            0 => {
                drop(write);
                watch(read.as_raw_fd(), &held)
            }
            pid if pid < 0 => Err(io::Error::last_os_error()),
            pid => {
                let write = OwnedFd::from(write).into_raw_fd();
                LIFE.store(write, Ordering::SeqCst);
                Ok(pid)
            }
        }
    }
}

impl Drop for Guard {
    /// Ends the guard, and waits for it, so that no process of a run outlives it.
    fn drop(&mut self) {
        if self.pid > 0 {
            signal(self.pid, libc::SIGKILL);
            drop(wait(self.pid, 0));
        }
        leave();
        let page = SHARED.swap(self.outer, Ordering::SeqCst);
        // SAFETY: `page` is the page of this run, and no process of the run is left.
        unsafe { libc::munmap(page.cast(), size_of::<Pids>()) };
    }
}

/// The guard's life. It closes each descriptor of `held` but `life`, so that a shell that
/// reads purba's output does not wait for the guard.
fn watch(life: RawFd, held: &[RawFd]) -> ! {
    // SAFETY: `sigfillset` initializes the set.
    unsafe {
        let mut all = std::mem::zeroed::<libc::sigset_t>();
        libc::sigfillset(&raw mut all);
        libc::sigdelset(&raw mut all, libc::SIGTSTP);
        libc::sigprocmask(libc::SIG_SETMASK, &raw const all, ptr::null_mut());
    }
    for &fd in held.iter().filter(|&&fd| fd != life) {
        // SAFETY: the guard uses no descriptor but `life`.
        unsafe { libc::close(fd) };
    }
    let mut byte = 0_u8;
    // Nothing writes to the pipe, so the read gives its end, or the error of a signal.
    // SAFETY: `read` writes at most one byte into `byte`.
    while unsafe { libc::read(life, (&raw mut byte).cast(), 1) } < 0
        && io::Error::last_os_error().kind() == ErrorKind::Interrupted
    {}
    end(pids(), GRACE);
    // SAFETY: `_exit` takes any code, and ends the process.
    unsafe { libc::_exit(0) }
}

/// Sends each process of `pids` SIGTERM, and after `grace` looks SIGKILL. It ends once
/// it finds none alive. It sends the pid of a process that it saw end no signal again,
/// since the operating system can give that pid to another process.
fn end(pids: &Pids, grace: u32) {
    let mut asked = [0; 3];
    let mut ended = [0; 3];
    let mut empty = 0;
    for look in 0..=grace {
        let mut alive = false;
        for (at, pid) in pids.now().into_iter().enumerate() {
            if pid == 0 || pid == ended[at] {
                continue;
            }
            if !exists(pid) {
                ended[at] = pid;
                continue;
            }
            alive = true;
            if look == grace {
                signal(pid, libc::SIGKILL);
            } else if pid != asked[at] {
                asked[at] = pid;
                signal(pid, libc::SIGTERM);
            }
        }
        empty = if alive { 0 } else { empty + 1 };
        if empty == EMPTY {
            return;
        }
        sleep(PAUSE);
    }
}
