//! PROTOTYPE (#1874), throwaway: what ends a run once SIGKILL ends purba alone.
//!
//! `PURBA_PROTO_DEATH` picks what sees that purba died: `poll`, `kernel`,
//! `thread` or `guard`. Without it, a run is as on `main`.
//! `PURBA_PROTO_GRACE_MS` is the time from SIGTERM to SIGKILL, 1000 by default.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use std::io;
use std::os::fd::{AsRawFd, IntoRawFd, OwnedFd};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicI32, AtomicPtr, Ordering::SeqCst};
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

fn grace() -> Duration {
    let ms = std::env::var("PURBA_PROTO_GRACE_MS")
        .ok()
        .and_then(|ms| ms.parse().ok());
    Duration::from_millis(ms.unwrap_or(1000))
}

/// The pids of the run, on a page that each process of the run shares.
struct Page {
    zygote: AtomicI32,
    test: AtomicI32,
    reader: AtomicI32,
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
    if mode() == Mode::Off || page().is_some() {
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
        let slots = [&page.test, &page.reader, &page.zygote];
        for slot in slots {
            send(slot.load(SeqCst), libc::SIGTERM);
        }
        let until = Instant::now() + grace;
        while Instant::now() < until {
            if slots.iter().all(|slot| gone(slot.load(SeqCst))) {
                libc::_exit(0);
            }
            libc::usleep(2000);
        }
        for slot in slots {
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

fn reader() -> i32 {
    page().map_or(0, |page| page.reader.load(SeqCst))
}

fn gone(pid: i32) -> bool {
    pid <= 0 || unsafe { libc::kill(pid, 0) } != 0
}

/// In purba, once it reaped the zygote.
pub fn reaped() {
    if let Some(page) = page() {
        page.zygote.store(0, SeqCst);
        page.test.store(0, SeqCst);
        page.reader.store(0, SeqCst);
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

/// In a test's process or a replay, before anything else.
pub fn in_child() {
    if let Some(page) = page() {
        page.reader.store(0, SeqCst);
        page.test.store(crate::fork::pid(), SeqCst);
    }
    let watched = WATCHED.swap(-1, SeqCst);
    if watched >= 0 {
        unsafe { libc::close(watched) };
    }
}

/// In a reader, before anything else.
pub fn in_reader() {
    if let Some(page) = page() {
        page.reader.store(crate::fork::pid(), SeqCst);
    }
}

/// In the test's process, once it reaped a reader.
pub fn reader_reaped() {
    if let Some(page) = page() {
        page.reader.store(0, SeqCst);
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

static BELL: AtomicI32 = AtomicI32::new(-1);

extern "C" fn ring(_: libc::c_int) {
    unsafe {
        #[cfg(target_os = "linux")]
        let errno = libc::__errno_location();
        #[cfg(target_os = "macos")]
        let errno = libc::__error();
        let saved = *errno;
        libc::write(BELL.load(SeqCst), c"c".as_ptr().cast(), 1);
        *errno = saved;
    }
}

/// In the zygote, waits for its child `pid`. Under each candidate but `guard`,
/// the end of purba's pipe stops that child: SIGTERM, then SIGKILL. The
/// caller holds `SIGCHLD`, and restores it after this.
pub fn wait(pid: libc::pid_t) -> io::Result<libc::c_int> {
    if matches!(mode(), Mode::Off | Mode::Guard) {
        let waited = crate::fork::wait(pid);
        if let Some(page) = page() {
            page.test.store(0, SeqCst);
        }
        return waited;
    }
    let (rung, bell) = io::pipe().expect("PROTOTYPE: pipe");
    BELL.store(bell.as_raw_fd(), SeqCst);
    unsafe {
        libc::fcntl(bell.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK);
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = ring as extern "C" fn(libc::c_int) as usize;
        libc::sigaction(libc::SIGCHLD, &action, std::ptr::null_mut());
    }
    let mut fds = [
        hangs_up(WATCHED.load(SeqCst)),
        libc::pollfd {
            fd: rung.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        },
    ];
    let mut kill_at: Option<Instant> = None;
    let mut killed = false;
    let result = loop {
        let mut status = 0;
        let waited = unsafe { libc::waitpid(pid, &raw mut status, libc::WNOHANG) };
        if waited == pid {
            break Ok(status);
        }
        if waited < 0 {
            let error = io::Error::last_os_error();
            if error.kind() != io::ErrorKind::Interrupted {
                break Err(error);
            }
        }
        let timeout = kill_at.map_or(-1, |at| {
            at.saturating_duration_since(Instant::now()).as_millis() as i32
        });
        if timeout == 0 && !killed {
            killed = true;
            send(pid, libc::SIGKILL);
            send(reader(), libc::SIGKILL);
        }
        let polled = unsafe { libc::poll(fds.as_mut_ptr(), 2, if killed { 100 } else { timeout }) };
        if polled <= 0 {
            continue;
        }
        if fds[1].revents != 0 {
            let mut bytes = [0u8; 8];
            unsafe { libc::read(rung.as_raw_fd(), bytes.as_mut_ptr().cast(), 8) };
        }
        if fds[0].revents & libc::POLLHUP != 0 {
            fds[0].fd = -1;
            kill_at = Some(Instant::now() + grace());
            send(pid, libc::SIGTERM);
            send(reader(), libc::SIGTERM);
        }
    };
    unsafe { libc::signal(libc::SIGCHLD, libc::SIG_DFL) };
    BELL.store(-1, SeqCst);
    result
}
