//! The guard, and the page that the processes of a run share.
//!
//! `docs/decisions/when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md`

use std::io::{self, ErrorKind};
use std::os::fd::{AsRawFd, IntoRawFd, RawFd};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicUsize, Ordering};

use super::clock::{Clock, TURN, Timed};
use super::{exists, kill, signal, wait};

/// The time between two looks of the guard, in milliseconds.
const PAUSE: libc::c_int = 10;

/// The looks of the guard between SIGTERM and SIGKILL, which take 10 s. The guard
/// counts them, and reads no clock, since a clock goes on while a Ctrl-Z holds it.
const GRACE: u32 = 1_000;

/// The looks that find no process before the guard ends. A process that a fork just
/// made can take a moment to put its pid on the page.
const EMPTY: u32 = 10;

/// The most shared stocks that a run can hold at once.
// shortcut: a run that needs more gets a project error; let the page grow once one does.
pub const STOCKS: usize = 64;

/// What the processes of a run share: the pid of each one but the guard and a holder that
/// waits, or 0, the page of the run whose test runs this one, the first interrupt, the clocks
/// of their time limits, and what purba cannot read from the text of a case.
pub struct Page {
    /// A seat for each case that can run at once.
    pub seats: &'static [Seat],
    /// The process that started the run.
    pub purba: AtomicI32,
    /// The page of the run whose test runs this one, or null.
    outer: AtomicPtr<Self>,
    /// The zygote that runs now.
    pub zygote: AtomicI32,
    /// The holder that loads a library now. One that waits for purba is not here, since it ends
    /// once purba ended.
    pub holder: AtomicI32,
    /// Each process that holds a shared stock. It leads a process group of its own.
    pub stocks: [AtomicI32; STOCKS],
    /// The place in `stocks` of the one whose `start` or `fingerprint` runs now, or `STOCKS`.
    pub calls: AtomicUsize,
    /// The clock of a load, of an end, and of a call of a shared stock.
    clocks: [Clock; 3],
    /// The number of the first interrupt signal that reached the run, or 0.
    pub first: AtomicI32,
    /// Whether a second interrupt ended each process of the run.
    pub killed: AtomicBool,
    /// Whether a debugger got the terminal in the run.
    pub debugged: AtomicBool,
}

/// What the page holds for one of the cases that run at once. A load, and a case that runs
/// alone, have the first seat.
pub struct Seat {
    /// The process of the test or of the replay that runs now.
    pub test: AtomicI32,
    /// The process that reads one expectation alone now.
    pub reader: AtomicI32,
    /// The clock of each of the two.
    clocks: [Clock; 2],
    /// The pipe that takes the stack of a process that the guard asks to stop: the end to
    /// read, and the end to write, or -1.
    pub stacks: [AtomicI32; 2],
    /// Whether `CPython` itself wrote in the text of the case or of the load that runs now.
    pub by_cpython: AtomicBool,
    /// Whether the case has its turn of the debugger.
    pub turn: AtomicBool,
}

impl Seat {
    const fn none() -> Self {
        Self {
            test: AtomicI32::new(0),
            reader: AtomicI32::new(0),
            clocks: [const { Clock::none() }; 2],
            stacks: [const { AtomicI32::new(-1) }; 2],
            by_cpython: AtomicBool::new(false),
            turn: AtomicBool::new(false),
        }
    }
}

impl Page {
    const fn none(seats: &'static [Seat]) -> Self {
        Self {
            seats,
            purba: AtomicI32::new(0),
            outer: AtomicPtr::new(ptr::null_mut()),
            zygote: AtomicI32::new(0),
            holder: AtomicI32::new(0),
            stocks: [const { AtomicI32::new(0) }; STOCKS],
            calls: AtomicUsize::new(STOCKS),
            clocks: [const { Clock::none() }; 3],
            first: AtomicI32::new(0),
            killed: AtomicBool::new(false),
            debugged: AtomicBool::new(false),
        }
    }

    /// The clock of what is `timed`, at `seat` when a case is.
    pub const fn clock(&self, timed: Timed, seat: usize) -> &Clock {
        match timed {
            Timed::Load => &self.clocks[0],
            Timed::End => &self.clocks[1],
            Timed::Stock => &self.clocks[2],
            Timed::Test => &self.seats[seat].clocks[0],
            Timed::Reader => &self.seats[seat].clocks[1],
        }
    }

    /// Each clock.
    fn clocks(&self) -> impl Iterator<Item = &Clock> {
        let of_cases = self.seats.iter().flat_map(|seat| &seat.clocks);
        self.clocks.iter().chain(of_cases)
    }

    /// Each pid now, or 0. The process of each test comes first, so that a signal to each
    /// reaches it before it forks a further reader. Those of the stocks come last. A signal
    /// handler may call it.
    pub fn now(&self) -> impl Iterator<Item = libc::pid_t> {
        let tests = self.seats.iter().map(|seat| &seat.test);
        let readers = self.seats.iter().map(|seat| &seat.reader);
        tests
            .chain([&self.zygote])
            .chain(readers)
            .chain([&self.holder])
            .chain(&self.stocks)
            .map(|at| at.load(Ordering::SeqCst))
    }

    /// How many pids [`Page::now`] gives.
    const fn pids(&self) -> usize {
        2 * self.seats.len() + 2 + STOCKS
    }

    /// Whether `pid` is the pid of a process that holds a shared stock.
    pub fn is_stock(&self, pid: libc::pid_t) -> bool {
        pid > 0
            && self
                .stocks
                .iter()
                .any(|at| at.load(Ordering::SeqCst) == pid)
    }

    /// The first place that holds no shared stock, or `None` when each holds one.
    pub fn free(&self) -> Option<usize> {
        let free = |at: &AtomicI32| at.load(Ordering::SeqCst) == 0;
        self.stocks.iter().position(free)
    }

    /// Takes `pid` off the page. A process calls this for its child before it reaps that child.
    /// A test's process that ended has no reader.
    pub fn takes_off(&self, pid: libc::pid_t) {
        let off = |from: &AtomicI32| {
            let none = from.compare_exchange(pid, 0, Ordering::SeqCst, Ordering::SeqCst);
            none.is_ok()
        };
        off(&self.zygote);
        off(&self.holder);
        for stock in &self.stocks {
            off(stock);
        }
        for seat in self.seats {
            off(&seat.reader);
            if off(&seat.test) {
                seat.reader.store(0, Ordering::SeqCst);
            }
        }
    }

    /// Notes that the interrupt `signum` reached the process `own`, and sends it through
    /// `signal` to each other process of the run but purba, when no interrupt reached the run
    /// before. Of the processes that hold a shared stock, only the one that `calls` names gets
    /// it, so that the undo of a case still finds each stock. A process that is on no page
    /// signals nobody. A test can run purba, so the run that holds that test gets the interrupt
    /// too.
    pub fn reached(
        &self,
        own: libc::pid_t,
        signum: libc::c_int,
        mut signal: impl FnMut(libc::pid_t, libc::c_int),
    ) {
        let mut page = Some(self);
        while let Some(at) = page {
            let on = at.purba.load(Ordering::SeqCst) == own || at.now().any(|pid| pid == own);
            // A process that starts puts its pid on the page, and then reads `first`. So
            // it is on the page here, or it sees the signal there.
            if on
                && at
                    .first
                    .compare_exchange(0, signum, Ordering::SeqCst, Ordering::SeqCst)
                    .is_ok()
            {
                let calls = at.stocks.get(at.calls.load(Ordering::SeqCst));
                let calls = calls.map_or(0, |pid| pid.load(Ordering::SeqCst));
                let others = at.now().filter(|&pid| pid > 0 && pid != own);
                for pid in others.filter(|&pid| pid == calls || !at.is_stock(pid)) {
                    signal(pid, signum);
                }
            }
            // SAFETY: `outer` is null, or the page of a run that outlives this one.
            page = unsafe { at.outer.load(Ordering::SeqCst).as_ref() };
        }
    }
}

/// The page that the processes of the run share, or null while no run goes on.
static SHARED: AtomicPtr<Page> = AtomicPtr::new(ptr::null_mut());

/// The page that a process keeps for itself while no run goes on.
static ALONE: Page = Page::none(&LONE);
static LONE: [Seat; 1] = [Seat::none()];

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
}

impl Guard {
    /// Forks the guard of the run that starts now, which runs at most `cases` at once. When
    /// the operating system refuses it, the run goes on without one.
    ///
    /// # Panics
    ///
    /// The operating system gave no page.
    pub fn start(cases: usize) -> Self {
        // SAFETY: the call maps new memory of zeros, and touches no other memory.
        let mapped = unsafe {
            libc::mmap(
                ptr::null_mut(),
                size(cases),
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
        // SAFETY: the memory is new, only this process has it, and it holds the page and then
        // each seat, whose alignment is no larger. It stays until the run ends.
        unsafe {
            let seats: *mut Seat = mapped.add(1).cast();
            for at in 0..cases {
                seats.add(at).write(Seat::none());
            }
            mapped.write(Page::none(std::slice::from_raw_parts(seats, cases)));
        }
        // SAFETY: as above.
        let started = unsafe { &*mapped };
        started.purba.store(super::pid(), Ordering::SeqCst);
        started
            .outer
            .store(SHARED.load(Ordering::SeqCst), Ordering::SeqCst);
        SHARED.store(mapped, Ordering::SeqCst);
        // Without the pipe, a case that the limit stops has no rows.
        for seat in page().seats {
            let Ok((read, write)) = io::pipe() else { break };
            for (end, fd) in seat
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
        }
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "this module forks each process of a run"
    )]
    fn fork() -> io::Result<libc::pid_t> {
        let (read, write) = io::pipe()?;
        // The guard takes no memory, since another thread can hold the lock of it.
        let met = (vec![0; page().pids()], vec![0; page().pids()]);
        // SAFETY: the child runs no Python, and calls only functions that take no lock,
        // so a lock that another thread held does not stop it.
        match unsafe { libc::fork() } {
            0 => {
                drop(write);
                watch(read.as_raw_fd(), met)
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
        for end in page().seats.iter().flat_map(|seat| &seat.stacks) {
            let fd = end.load(Ordering::SeqCst);
            if fd >= 0 {
                // SAFETY: `fd` is open, and only the page of this run holds it.
                unsafe { libc::close(fd) };
            }
        }
        let cases = page().seats.len();
        let page = SHARED.swap(page().outer.load(Ordering::SeqCst), Ordering::SeqCst);
        // SAFETY: `page` is the page of this run, and no process of the run is left.
        unsafe { libc::munmap(page.cast(), size(cases)) };
    }
}

/// The size of a page with a seat for each of `cases`.
const fn size(cases: usize) -> usize {
    const { assert!(align_of::<Seat>() <= align_of::<Page>()) };
    size_of::<Page>() + cases * size_of::<Seat>()
}

/// For each pid of [`Page::now`], the one that the guard asked to end, and the one that ended.
type Met = (Vec<libc::pid_t>, Vec<libc::pid_t>);

/// The guard's life. It turns each clock until the end of the pipe `life`, and then ends
/// the run.
fn watch(life: RawFd, met: Met) -> ! {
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
                let interrupted = page().first.load(Ordering::SeqCst) != 0;
                for clock in page().clocks() {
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
        met,
        exists,
        |pid, signum| {
            if signum == libc::SIGKILL {
                kill(pid);
            } else {
                signal(pid, signum);
            }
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
    (mut asked, mut ended): Met,
    exists: impl Fn(libc::pid_t) -> bool,
    mut signal: impl FnMut(libc::pid_t, libc::c_int),
    mut pause: impl FnMut(),
) {
    let mut empty = 0;
    for look in 0..=GRACE {
        let mut alive = false;
        for (at, pid) in pids.now().enumerate() {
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

    use purba_config::Seconds;

    use super::{GRACE, Page, STOCKS, Seat, Timed, end};
    use crate::process::clock::ASK;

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
            (vec![0; pids.pids()], vec![0; pids.pids()]),
            |pid| alive(look.get(), pid),
            |pid, signum| sent.push((look.get(), pid, signum)),
            || {
                forks(look.get());
                look.set(look.get() + 1);
            },
        );
        sent
    }

    /// A page with a seat for each of `cases`.
    fn page_of(cases: usize) -> Page {
        let seats: Vec<Seat> = (0..cases).map(|_| Seat::none()).collect();
        Page::none(seats.leak())
    }

    fn now(pids: &Page) -> Vec<libc::pid_t> {
        pids.now().collect()
    }

    fn pids(test: libc::pid_t, zygote: libc::pid_t) -> Page {
        let pids = page_of(1);
        pids.seats[0].test.store(test, Ordering::SeqCst);
        pids.zygote.store(zygote, Ordering::SeqCst);
        pids
    }

    #[test]
    fn each_process_gets_one_sigterm_and_a_sigkill_after_the_grace() {
        let pids = pids(11, 12);
        pids.seats[0].reader.store(13, Ordering::SeqCst);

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
                pids.seats[0].test.store(13, Ordering::SeqCst);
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
    fn a_process_leaves_the_page_alone_and_a_test_takes_its_reader_with_it() {
        let pids = pids(11, 12);
        pids.seats[0].reader.store(13, Ordering::SeqCst);

        pids.takes_off(14);
        assert_eq!(now(&pids)[..3], [11, 12, 13], "no process of the run ended");

        pids.takes_off(13);
        assert_eq!(now(&pids)[..3], [11, 12, 0]);

        pids.seats[0].reader.store(15, Ordering::SeqCst);
        pids.takes_off(11);
        assert_eq!(
            now(&pids)[..3],
            [0, 12, 0],
            "a test that ended has no reader"
        );
    }

    /// A page with two cases at once: the tests 11 and 21, the reader 23 of the second one,
    /// and the zygote 12.
    fn two_cases() -> Page {
        let pids = page_of(2);
        pids.seats[0].test.store(11, Ordering::SeqCst);
        pids.seats[1].test.store(21, Ordering::SeqCst);
        pids.seats[1].reader.store(23, Ordering::SeqCst);
        pids.zygote.store(12, Ordering::SeqCst);
        pids
    }

    #[test]
    fn a_signal_to_the_run_reaches_each_case_that_runs_at_once() {
        let pids = two_cases();
        pids.purba.store(10, Ordering::SeqCst);

        let mut interrupted = Vec::new();
        pids.reached(21, libc::SIGINT, |pid, _| interrupted.push(pid));
        assert_eq!(interrupted, [11, 12, 23], "the case 21 got it first");

        assert_eq!(
            sent(&pids, |look, _| look == 0, |_| ()),
            [11, 21, 12, 23].map(|pid| (0, pid, libc::SIGTERM)),
            "the guard ends each one"
        );
    }

    #[test]
    fn a_case_that_ends_leaves_the_one_beside_it_on_the_page() {
        let pids = two_cases();

        pids.takes_off(11);
        assert_eq!(now(&pids)[..5], [0, 21, 12, 0, 23]);

        pids.takes_off(21);
        assert_eq!(now(&pids)[..5], [0, 0, 12, 0, 0]);
    }

    #[test]
    fn each_case_that_runs_at_once_has_a_clock_of_its_own() {
        let pids = two_cases();
        for (seat, pid, limit) in [(0, 11, 2), (1, 21, 1)] {
            pids.clock(Timed::Test, seat)
                .start(pid, Seconds::new(limit));
        }

        // A turn takes 100 ms, and the first one can come right after the start.
        let asked: Vec<_> = (1..=30)
            .flat_map(|turn| {
                pids.clocks()
                    .filter_map(move |clock| Some((turn, clock.turn(false)?)))
            })
            .collect();

        assert_eq!(asked, [(11, (21, ASK)), (21, (11, ASK))]);
        pids.clock(Timed::Test, 1).end(21);
        assert!(pids.clock(Timed::Test, 1).take().is_some());
        assert!(
            pids.clock(Timed::Test, 0).take().is_some(),
            "the stop of one case takes nothing from the other"
        );
    }

    /// Each signal that the first and then the second process of `reach` sends, where the
    /// page is that of a run that the process 10 started.
    fn reached(reach: [libc::pid_t; 2]) -> Vec<(libc::pid_t, libc::c_int)> {
        let pids = pids(11, 12);
        pids.purba.store(10, Ordering::SeqCst);
        pids.seats[0].reader.store(13, Ordering::SeqCst);
        let mut sent = Vec::new();
        for (own, signum) in reach.into_iter().zip([libc::SIGINT, libc::SIGTERM]) {
            pids.reached(own, signum, |pid, signum| sent.push((pid, signum)));
        }
        sent
    }

    #[test]
    fn the_first_process_that_an_interrupt_reaches_signals_each_other_one_but_purba_once() {
        for (first, others) in [
            (10, vec![11, 12, 13]),
            (11, vec![12, 13]),
            (12, vec![11, 13]),
            (13, vec![11, 12]),
        ] {
            let sent: Vec<_> = others.into_iter().map(|pid| (pid, libc::SIGINT)).collect();
            assert_eq!(reached([first, 12]), sent, "the process {first} is first");
        }
    }

    #[test]
    fn a_process_that_is_on_no_page_signals_nobody_and_leaves_that_to_the_next() {
        assert_eq!(
            reached([14, 11]),
            [(12, libc::SIGTERM), (13, libc::SIGTERM)]
        );
    }

    #[test]
    fn an_interrupt_in_a_run_that_a_test_started_reaches_the_run_of_that_test_too() {
        let outer = pids(21, 22);
        outer.purba.store(20, Ordering::SeqCst);
        outer.seats[0].reader.store(23, Ordering::SeqCst);
        let inner = pids(11, 12);
        inner.seats[0].reader.store(13, Ordering::SeqCst);
        inner.purba.store(21, Ordering::SeqCst);
        inner
            .outer
            .store((&raw const outer).cast_mut(), Ordering::SeqCst);
        let mut sent = Vec::new();

        inner.reached(21, libc::SIGINT, |pid, _| sent.push(pid));

        assert_eq!(sent, [11, 12, 13, 22, 23]);
    }

    /// The page of [`reached`], with two processes that hold a shared stock: 14 and 15.
    fn with_stocks() -> Page {
        let pids = pids(11, 12);
        pids.purba.store(10, Ordering::SeqCst);
        pids.stocks[0].store(14, Ordering::SeqCst);
        pids.stocks[1].store(15, Ordering::SeqCst);
        pids
    }

    #[test]
    fn an_interrupt_signals_a_shared_stock_only_while_its_start_or_its_fingerprint_runs() {
        for (calls, first, others) in [
            (STOCKS, 10, vec![11, 12]),
            (1, 10, vec![11, 12, 15]),
            (1, 11, vec![12, 15]),
            (1, 15, vec![11, 12]),
            (STOCKS, 14, vec![11, 12]),
        ] {
            let pids = with_stocks();
            pids.calls.store(calls, Ordering::SeqCst);
            let mut sent = Vec::new();

            pids.reached(first, libc::SIGINT, |pid, _| sent.push(pid));

            assert_eq!(sent, others, "{first} is first, and the place {calls} runs");
        }
    }

    #[test]
    fn the_guard_ends_each_process_that_holds_a_shared_stock() {
        let alive = |look, pid| pid > 12 && (look == 0 || pid == 15);

        assert_eq!(
            sent(&with_stocks(), alive, |_| ()),
            [
                (0, 14, libc::SIGTERM),
                (0, 15, libc::SIGTERM),
                (GRACE, 15, libc::SIGKILL),
            ]
        );
    }

    #[test]
    fn a_page_has_a_place_for_64_shared_stocks_and_each_that_ended_gives_its_place_back() {
        let pids = page_of(1);
        for (place, pid) in (100..164).enumerate() {
            assert_eq!(pids.free(), Some(place));
            pids.stocks[place].store(pid, Ordering::SeqCst);
        }
        assert_eq!(pids.free(), None, "each place holds a stock");

        pids.takes_off(120);

        assert_eq!(pids.free(), Some(20), "120 sat at the place 20");
    }

    #[test]
    fn a_shared_stock_that_ended_leaves_its_place_and_no_other() {
        let pids = with_stocks();

        pids.takes_off(14);

        assert_eq!(now(&pids)[..6], [11, 12, 0, 0, 0, 15]);
        assert!(!pids.is_stock(14), "14 ended");
        assert!(pids.is_stock(15), "15 still holds its stock");
        assert!(!pids.is_stock(0), "an empty place holds no stock");
    }
}
