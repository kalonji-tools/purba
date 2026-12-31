//! The guard, and the page that the processes of a run share.
//!
//! `docs/decisions/when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md`

use std::io::{self, ErrorKind};
use std::os::fd::{AsRawFd, IntoRawFd, RawFd};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, Ordering};

use super::clock::{Clock, TURN, Timed};
use super::{exists, signal, wait};

/// The time between two looks of the guard, in milliseconds.
const PAUSE: libc::c_int = 10;

/// The looks of the guard between SIGTERM and SIGKILL, which take 10 s. The guard
/// counts them, and reads no clock, since a clock goes on while a Ctrl-Z holds it.
const GRACE: u32 = 1_000;

/// The looks that find no process before the guard ends. A process that a fork just
/// made can take a moment to put its pid on the page.
const EMPTY: u32 = 10;

/// What the processes of a run share: the pid of each one but purba and the guard, or 0, the
/// clocks of their time limits, and what purba cannot read from the text of a case.
pub struct Page {
    /// The zygote that runs now.
    pub zygote: AtomicI32,
    /// The process of the test or of the replay that runs now.
    pub test: AtomicI32,
    /// The process that reads one expectation alone now.
    pub reader: AtomicI32,
    /// The clock of each [`Timed`].
    clocks: [Clock; 4],
    /// Whether an interrupt reached the run.
    pub interrupted: AtomicBool,
    /// The pipe that takes the stack of a process that the guard asks to stop: the end to
    /// read, and the end to write, or -1.
    pub stacks: [AtomicI32; 2],
    /// Whether `CPython` itself wrote in the text of the case or of the load that runs now.
    pub by_cpython: AtomicBool,
    /// Whether a debugger got the terminal in the run.
    pub debugged: AtomicBool,
}

impl Page {
    const fn none() -> Self {
        Self {
            zygote: AtomicI32::new(0),
            test: AtomicI32::new(0),
            reader: AtomicI32::new(0),
            clocks: [const { Clock::none() }; 4],
            interrupted: AtomicBool::new(false),
            stacks: [const { AtomicI32::new(-1) }; 2],
            by_cpython: AtomicBool::new(false),
            debugged: AtomicBool::new(false),
        }
    }

    /// The clock of what is `timed`.
    pub const fn clock(&self, timed: Timed) -> &Clock {
        &self.clocks[timed as usize]
    }

    /// Each pid now. The test's process comes first, so that a signal to each reaches it
    /// before it forks a further reader.
    pub fn now(&self) -> [libc::pid_t; 3] {
        [&self.test, &self.zygote, &self.reader].map(|pid| pid.load(Ordering::SeqCst))
    }

    /// Keeps `pid` as the test's process that runs now, or 0 once it ended. One that
    /// ended has no reader. One that starts can have a reader before purba reads `pid`.
    pub fn keep_test(&self, pid: libc::pid_t) {
        self.test.store(pid, Ordering::SeqCst);
        if pid == 0 {
            self.reader.store(0, Ordering::SeqCst);
        }
    }
}

/// The page that the processes of the run share, or null while no run goes on.
static SHARED: AtomicPtr<Page> = AtomicPtr::new(ptr::null_mut());

/// The page that a process keeps for itself while no run goes on.
static ALONE: Page = Page::none();

/// The write end of the pipe that the guard reads, or -1.
static LIFE: AtomicI32 = AtomicI32::new(-1);

/// The page of the run. A signal handler may call it.
pub fn page() -> &'static Page {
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
    outer: *mut Page,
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
        let mapped = unsafe {
            libc::mmap(
                ptr::null_mut(),
                size_of::<Page>(),
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED | libc::MAP_ANON,
                -1,
                0,
            )
        };
        assert!(
            mapped != libc::MAP_FAILED,
            "purba cannot share a page: {}",
            io::Error::last_os_error()
        );
        let mapped: *mut Page = mapped.cast();
        // SAFETY: the page is new, it holds the size of `Page`, and only this process has it.
        unsafe { mapped.write(Page::none()) };
        let outer = SHARED.swap(mapped, Ordering::SeqCst);
        // Without the pipe, a case that the limit stops has no rows.
        if let Ok((read, write)) = io::pipe() {
            for (end, fd) in page()
                .stacks
                .iter()
                .zip([read.into_raw_fd(), write.into_raw_fd()])
            {
                // SAFETY: `fd` is open, and `F_SETFL` sets only its flags. A process that the
                // guard asks to stop must never wait on a full pipe, nor purba on an empty one.
                unsafe { libc::fcntl(fd, libc::F_SETFL, libc::O_NONBLOCK) };
                end.store(fd, Ordering::SeqCst);
            }
        }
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
        // SAFETY: the child runs no Python, and calls only functions that take no lock,
        // so a lock that another thread held does not stop it.
        match unsafe { libc::fork() } {
            0 => {
                drop(write);
                watch(read.as_raw_fd())
            }
            pid if pid < 0 => Err(io::Error::last_os_error()),
            pid => {
                LIFE.store(write.into_raw_fd(), Ordering::SeqCst);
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
        for end in &page().stacks {
            let fd = end.load(Ordering::SeqCst);
            if fd >= 0 {
                // SAFETY: `fd` is open, and only the page of this run holds it.
                unsafe { libc::close(fd) };
            }
        }
        let page = SHARED.swap(self.outer, Ordering::SeqCst);
        // SAFETY: `page` is the page of this run, and no process of the run is left.
        unsafe { libc::munmap(page.cast(), size_of::<Page>()) };
    }
}

/// The guard's life. It turns each clock until the end of the pipe `life`, and then ends
/// the run.
fn watch(life: RawFd) -> ! {
    // SAFETY: `sigfillset` initializes the set.
    unsafe {
        let mut all = std::mem::zeroed::<libc::sigset_t>();
        libc::sigfillset(&raw mut all);
        libc::sigdelset(&raw mut all, libc::SIGTSTP);
        libc::sigprocmask(libc::SIG_SETMASK, &raw const all, ptr::null_mut());
    }
    // A shell that reads purba's output waits for each process that holds it.
    for fd in (0..3).filter(|&fd| fd != life) {
        // SAFETY: the guard uses no descriptor but `life`.
        unsafe { libc::close(fd) };
    }
    let mut byte = 0_u8;
    // A purba that starts with no stderr can get the pipe as its stderr, and write its
    // interrupt line there. So only the end of the pipe says that purba died.
    loop {
        match waited(Some(life), TURN) {
            0 => {
                let interrupted = page().interrupted.load(Ordering::SeqCst);
                for clock in &page().clocks {
                    if let Some((pid, signum)) = clock.turn(interrupted) {
                        signal(pid, signum);
                    }
                }
                continue;
            }
            // A Ctrl-Z ended the wait early, so no turn passed.
            ..0 => continue,
            _ => {}
        }
        // SAFETY: `read` writes at most one byte into `byte`.
        let got = unsafe { libc::read(life, (&raw mut byte).cast(), 1) };
        if got == 0 || got < 0 && io::Error::last_os_error().kind() != ErrorKind::Interrupted {
            break;
        }
    }
    end(
        page(),
        exists,
        |pid, signum| {
            signal(pid, signum);
        },
        || {
            waited(None, PAUSE);
        },
    );
    // SAFETY: `_exit` takes any code, and ends the process.
    unsafe { libc::_exit(0) }
}

/// Waits for `ms` milliseconds, or until `life` holds a byte or its end. Gives 0 after
/// the whole wait, and a negative number when a signal ended it. The guard counts its
/// waits, and on macOS a `nanosleep` of 10 ms can take 30 ms.
#[expect(
    clippy::disallowed_methods,
    reason = "the guard is a process of its own, and waits outside purba's one loop"
)]
fn waited(life: Option<RawFd>, ms: libc::c_int) -> libc::c_int {
    let mut wait = libc::pollfd {
        // `poll` ignores an entry whose descriptor is negative.
        fd: life.unwrap_or(-1),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: `wait` is one live entry.
    unsafe { libc::poll(&raw mut wait, 1, ms) }
}

/// Sends each process of `pids` SIGTERM, and SIGKILL after [`GRACE`] looks. It ends after
/// [`EMPTY`] looks in a row that find none alive, or after that SIGKILL.
fn end(
    pids: &Page,
    exists: impl Fn(libc::pid_t) -> bool,
    mut signal: impl FnMut(libc::pid_t, libc::c_int),
    mut pause: impl FnMut(),
) {
    let mut asked = [0; 3];
    let mut ended = [0; 3];
    let mut empty = 0;
    for look in 0..=GRACE {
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
            if look == GRACE {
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
        pause();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::sync::atomic::Ordering;

    use super::{GRACE, Page, end};

    /// Each signal that the guard sends, with the look at which it sends it, where
    /// `alive` says at each look whether the process of a pid is alive. `forks` runs
    /// after each look.
    fn sent(
        pids: &Page,
        alive: impl Fn(u32, libc::pid_t) -> bool,
        forks: impl Fn(u32),
    ) -> Vec<(u32, libc::pid_t, libc::c_int)> {
        let look = Cell::new(0);
        let mut sent = Vec::new();
        end(
            pids,
            |pid| alive(look.get(), pid),
            |pid, signum| sent.push((look.get(), pid, signum)),
            || {
                forks(look.get());
                look.set(look.get() + 1);
            },
        );
        sent
    }

    fn pids(test: libc::pid_t, zygote: libc::pid_t) -> Page {
        let pids = Page::none();
        pids.test.store(test, Ordering::SeqCst);
        pids.zygote.store(zygote, Ordering::SeqCst);
        pids
    }

    #[test]
    fn each_process_gets_one_sigterm_and_a_sigkill_after_the_grace() {
        let pids = pids(11, 12);
        pids.reader.store(13, Ordering::SeqCst);

        assert_eq!(
            sent(&pids, |_, _| true, |_| ()),
            [
                (0, 11, libc::SIGTERM),
                (0, 12, libc::SIGTERM),
                (0, 13, libc::SIGTERM),
                (GRACE, 11, libc::SIGKILL),
                (GRACE, 12, libc::SIGKILL),
                (GRACE, 13, libc::SIGKILL),
            ]
        );
    }

    #[test]
    fn a_pid_that_another_process_took_gets_no_signal() {
        // The process 11 ends before the second look, and another one has its pid from
        // the fourth look on.
        let alive = |look, pid| pid == 12 || look != 1 && look != 2;

        assert_eq!(
            sent(&pids(11, 12), alive, |_| ()),
            [
                (0, 11, libc::SIGTERM),
                (0, 12, libc::SIGTERM),
                (GRACE, 12, libc::SIGKILL),
            ]
        );
    }

    #[test]
    fn a_process_that_the_zygote_forked_as_it_ended_gets_sigterm() {
        let pids = pids(0, 12);
        // The zygote ends after the first look. Its child keeps its pid a moment later,
        // and ends at the SIGTERM.
        let alive = |look, pid| pid == 12 && look == 0 || pid == 13 && look == 5;
        let forks = |look| {
            if look == 4 {
                pids.test.store(13, Ordering::SeqCst);
            }
        };

        assert_eq!(
            sent(&pids, alive, forks),
            [(0, 12, libc::SIGTERM), (5, 13, libc::SIGTERM)]
        );
    }

    #[test]
    fn a_run_with_no_process_left_gets_no_signal_and_no_guard_after_ten_looks() {
        let pauses = Cell::new(0);

        assert_eq!(
            sent(&pids(0, 0), |_, _| true, |_| pauses.set(pauses.get() + 1)),
            []
        );
        assert_eq!(pauses.get(), 9, "the guard pauses between two looks");
    }

    #[test]
    fn a_reader_that_runs_before_purba_reads_the_pid_of_its_test_stays_on_the_page() {
        let pids = pids(0, 12);
        pids.reader.store(13, Ordering::SeqCst);

        pids.keep_test(11);
        assert_eq!(pids.now(), [11, 12, 13]);

        pids.keep_test(0);
        assert_eq!(pids.now(), [0, 12, 0], "a test that ended has no reader");
    }
}
