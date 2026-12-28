//! PROTOTYPE (#1874), throwaway: what ends a run once SIGKILL ends purba alone.
//!
//! `PURBA_PROTO_DEATH` picks what sees that purba died: `poll`, `kernel`,
//! `thread` or `guard`. Without it, a run is as on `main`.
//! `PURBA_PROTO_GRACE_MS` is the time from SIGTERM to SIGKILL, 1000 by default.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use std::io;
use std::os::fd::{AsRawFd, IntoRawFd, OwnedFd};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, Ordering::SeqCst};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Off,
    Poll,
    Kernel,
    Thread,
    Guard,
}

pub fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("PURBA_PROTO_DEATH").as_deref() {
        Ok("poll") => Mode::Poll,
        Ok("kernel") => Mode::Kernel,
        Ok("thread") => Mode::Thread,
        Ok("guard") => Mode::Guard,
        Ok(other) => panic!("PROTOTYPE: PURBA_PROTO_DEATH={other}"),
        Err(_) => Mode::Off,
    })
}

pub fn grace() -> Duration {
    let ms = std::env::var("PURBA_PROTO_GRACE_MS")
        .ok()
        .and_then(|ms| ms.parse().ok());
    Duration::from_millis(ms.unwrap_or(1000))
}

/// The pids of the run, on a page that each process of the run shares.
struct Page {
    zygote: AtomicI32,
    cases: [AtomicI32; 64],
    /// PROTOTYPE (#1807): 0, then the first interrupt's signal, then `KILLED`
    /// at a second interrupt.
    stage: AtomicI32,
}

/// PROTOTYPE (#1807): `PURBA_PROTO_GROUP=one` keeps each process of the run in
/// purba's process group, and signals each one by its pid.
static ONE: AtomicBool = AtomicBool::new(false);
const KILLED: i32 = -1;

pub fn one() -> bool {
    ONE.load(SeqCst)
}

/// The signal of the first interrupt that reached a process of the run, or 0.
pub fn stopped() -> i32 {
    page()
        .filter(|_| one())
        .map_or(0, |page| page.stage.load(SeqCst))
}

/// In the native handler, at the first interrupt of a process. The first
/// process of the run to come here signals each other one, once. It calls only
/// what a signal handler may call. Gives false where no zygote is known yet.
pub fn first(signum: i32) -> bool {
    let Some(page) = page().filter(|_| one()) else {
        return false;
    };
    if page
        .stage
        .compare_exchange(0, signum, SeqCst, SeqCst)
        .is_ok()
    {
        let own = crate::fork::pid();
        for slot in std::iter::once(&page.zygote).chain(&page.cases) {
            let pid = slot.load(SeqCst);
            if pid != own {
                send(pid, signum);
            }
        }
    }
    page.zygote.load(SeqCst) > 0
}

/// In purba's native handler, at a second interrupt: kills each process.
pub fn second() {
    if let Some(page) = page() {
        page.stage.store(KILLED, SeqCst);
        for slot in std::iter::once(&page.zygote).chain(&page.cases) {
            send(slot.load(SeqCst), libc::SIGKILL);
        }
    }
}

/// Before the process that forked `pid` reaps it: waits for its end, and takes
/// its pid off the page while the kernel still keeps the pid.
pub fn ended(pid: i32) {
    if !one() {
        return;
    }
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    while unsafe {
        libc::waitid(
            libc::P_PID,
            pid as libc::id_t,
            &mut info,
            libc::WEXITED | libc::WNOWAIT,
        )
    } != 0
        && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted
    {}
    crate::turn::ended(pid); // PROTOTYPE (#1808)
    case_reaped(pid);
}

static PAGE: AtomicPtr<Page> = AtomicPtr::new(std::ptr::null_mut());
/// The end of the pipe that only purba holds, and the end that the zygote polls.
static LIFE: AtomicI32 = AtomicI32::new(-1);
static WATCHED: AtomicI32 = AtomicI32::new(-1);

fn page() -> Option<&'static Page> {
    unsafe { PAGE.load(SeqCst).as_ref() }
}

/// In purba, before each fork of a zygote.
pub fn start() {
    let one = true; // PROTOTYPE (#1808): #1807 decided for one process group.
    ONE.store(one, SeqCst);
    if (mode() == Mode::Off && !one) || page().is_some() {
        return;
    }
    let raw = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            size_of::<Page>(),
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED | libc::MAP_ANON,
            -1,
            0,
        )
    };
    assert!(raw != libc::MAP_FAILED, "PROTOTYPE: mmap");
    PAGE.store(raw.cast(), SeqCst);
    if mode() == Mode::Off {
        return;
    }
    let (read, write) = io::pipe().expect("PROTOTYPE: pipe");
    let (read, write) = (
        OwnedFd::from(read).into_raw_fd(),
        OwnedFd::from(write).into_raw_fd(),
    );
    LIFE.store(write, SeqCst);
    if mode() != Mode::Guard {
        WATCHED.store(read, SeqCst);
        return;
    }
    let grace = grace();
    // No Python runs in the guard, so Python's hooks do not run around it.
    match unsafe { libc::fork() } {
        0 => guard(read, write, grace),
        // The operating system refused the guard: the run goes on without one.
        _ => {}
    }
    unsafe { libc::close(read) };
}

/// The guard's life: it waits for the end of the pipe that only purba holds.
fn guard(read: i32, write: i32, grace: Duration) -> ! {
    unsafe {
        let mut all: libc::sigset_t = std::mem::zeroed();
        libc::sigfillset(&mut all);
        libc::sigprocmask(libc::SIG_BLOCK, &all, std::ptr::null_mut());
        libc::close(write);
        let null = libc::open(c"/dev/null".as_ptr(), libc::O_RDWR);
        for fd in 0..3 {
            libc::dup2(null, fd);
        }
        let mut byte = 0u8;
        while libc::read(read, (&raw mut byte).cast(), 1) != 0 {}
        let page = page().expect("PROTOTYPE: page");
        let slots = || std::iter::once(&page.zygote).chain(&page.cases);
        for slot in slots() {
            send(slot.load(SeqCst), libc::SIGTERM);
        }
        let until = Instant::now() + grace;
        while Instant::now() < until {
            if slots().all(|slot| gone(slot.load(SeqCst))) {
                libc::_exit(0);
            }
            libc::usleep(2000);
        }
        for slot in slots() {
            send(slot.load(SeqCst), libc::SIGKILL);
        }
        libc::_exit(0)
    }
}

fn send(pid: i32, signum: i32) {
    if pid > 0 {
        unsafe { libc::kill(pid, signum) };
    }
}

fn gone(pid: i32) -> bool {
    pid <= 0 || unsafe { libc::kill(pid, 0) } != 0
}

/// In purba, once it reaped the zygote.
pub fn reaped() {
    if let Some(page) = page() {
        page.zygote.store(0, SeqCst);
        for case in &page.cases {
            case.store(0, SeqCst);
        }
    }
}

/// In the zygote, before anything else.
pub fn in_zygote() {
    let Some(page) = page() else { return };
    page.zygote.store(crate::fork::pid(), SeqCst);
    let life = LIFE.swap(-1, SeqCst);
    if life >= 0 {
        unsafe { libc::close(life) };
    }
    #[cfg(target_os = "linux")]
    if mode() == Mode::Kernel {
        unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) };
    }
}

/// PROTOTYPE (#1903): in a holder, once it imported its libraries: it waits for
/// purba from now on, and an interrupt has nothing to stop in it.
pub fn out_of_zygote() {
    if let Some(page) = page() {
        let own = crate::fork::pid();
        let _ = page.zygote.compare_exchange(own, 0, SeqCst, SeqCst);
    }
}

/// In a test's process or a replay, before anything else.
pub fn in_child() {
    if let Some(page) = page() {
        register(page);
    }
    let watched = WATCHED.swap(-1, SeqCst);
    if watched >= 0 {
        unsafe { libc::close(watched) };
    }
}

/// In a reader, before anything else.
pub fn in_reader() {
    if let Some(page) = page() {
        register(page);
    }
}

fn register(page: &Page) {
    let own = crate::fork::pid();
    let free = |case: &&AtomicI32| case.compare_exchange(0, own, SeqCst, SeqCst).is_ok();
    assert!(
        page.cases.iter().find(free).is_some(),
        "PROTOTYPE: 64 slots"
    );
    // PROTOTYPE (#1807): it registers, then reads the stage. A second interrupt
    // sets the stage, then reads each pid. So one of the two sees the other.
    match stopped() {
        0 => {}
        KILLED => unsafe { libc::_exit(0) },
        // The first interrupt came as this process forked, so nobody signalled it.
        signum => {
            crate::interrupt::forget();
            unsafe { libc::raise(signum) };
        }
    }
}

/// `PURBA_PROTO_RACE_MS`: widens the time between the zygote's look at the
/// stage and its fork, to probe an interrupt that lands there.
pub fn race() {
    if let Some(ms) = std::env::var("PURBA_PROTO_RACE_MS")
        .ok()
        .and_then(|ms| ms.parse().ok())
    {
        std::thread::sleep(Duration::from_millis(ms));
    }
}

/// In the process that forked `pid`, once it reaped it.
pub fn case_reaped(pid: i32) {
    for case in page().iter().flat_map(|page| &page.cases) {
        let _ = case.compare_exchange(pid, 0, SeqCst, SeqCst);
    }
}

/// What the zygote polls beside its cases, and whether purba died.
pub fn watched() -> Option<libc::pollfd> {
    let life = WATCHED.load(SeqCst);
    (life >= 0).then(|| hangs_up(life))
}

/// Sends `signum` to each process of a case that runs.
pub fn send_cases(signum: i32) {
    for case in page().iter().flat_map(|page| &page.cases) {
        send(case.load(SeqCst), signum);
    }
}

fn hangs_up(fd: i32) -> libc::pollfd {
    // XNU watches a pipe only for the events asked for, so POLLHUP is asked.
    libc::pollfd {
        fd,
        events: libc::POLLHUP,
        revents: 0,
    }
}

/// Runs `load` in the zygote. Under `thread`, a native thread polls that
/// pipe meanwhile, and ends before this returns.
pub fn loading<R>(load: impl FnOnce() -> R) -> R {
    if mode() != Mode::Thread {
        return load();
    }
    let (stopped, stop) = io::pipe().expect("PROTOTYPE: pipe");
    let life = WATCHED.load(SeqCst);
    let grace = grace();
    let own = crate::fork::pid();
    let watch = unsafe {
        let mut all: libc::sigset_t = std::mem::zeroed();
        let mut old: libc::sigset_t = std::mem::zeroed();
        libc::sigfillset(&mut all);
        libc::pthread_sigmask(libc::SIG_BLOCK, &all, &mut old);
        let watch = std::thread::spawn(move || {
            let mut fds = [
                hangs_up(life),
                libc::pollfd {
                    fd: stopped.as_raw_fd(),
                    events: libc::POLLIN | libc::POLLHUP,
                    revents: 0,
                },
            ];
            libc::poll(fds.as_mut_ptr(), 2, -1);
            if fds[1].revents != 0 {
                return;
            }
            send(own, libc::SIGTERM);
            if libc::poll(fds[1..].as_mut_ptr(), 1, grace.as_millis() as i32) == 0 {
                send(own, libc::SIGKILL);
            }
        });
        libc::pthread_sigmask(libc::SIG_SETMASK, &old, std::ptr::null_mut());
        watch
    };
    let result = load();
    drop(stop);
    drop(watch.join());
    result
}
