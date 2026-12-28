//! PROTOTYPE (#1808), throwaway: which process has the terminal while several
//! cases run, and what purba still prints after a second interrupt.
//!
//! One page that the run shares holds two pids: the case that purba waits for,
//! and the case that has the terminal. A case at `breakpoint()` takes the
//! terminal once no other case has it and purba has no line ready to print.
//! purba prints a line only while no case has the terminal.
//!
//! `PURBA_PROTO_NAMES` is the text of the line that names the case at the
//! prompt, where `{}` is the case. Empty prints no such line.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, Ordering::SeqCst};
use std::time::Duration;

use pyo3::{PyResult, Python};

struct Page {
    /// The pid of the case that purba waits for, or 0 while purba works.
    reading: AtomicI32,
    /// The pid of the case that has the terminal, or 0.
    holder: AtomicI32,
}

static PAGE: AtomicPtr<Page> = AtomicPtr::new(std::ptr::null_mut());

// shortcut: each wait polls; a build would wait on a futex or a pipe.
const POLL: Duration = Duration::from_millis(3);

fn page() -> Option<&'static Page> {
    unsafe { PAGE.load(SeqCst).as_ref() }
}

/// In purba, before each fork of a zygote. `frames` are the pipes that it reads.
pub fn start(frames: &[i32]) {
    for (slot, fd) in FRAMES
        .iter()
        .zip(frames.iter().copied().chain(std::iter::repeat(-1)))
    {
        slot.store(fd, SeqCst);
    }
    if let Some(page) = page() {
        page.reading.store(0, SeqCst);
        page.holder.store(0, SeqCst);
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
}

/// In purba: it waits for the case `pid` from now on.
pub fn reads(pid: i32) {
    if let Some(page) = page() {
        page.reading.store(pid, SeqCst);
    }
}

/// In purba, before it prints: waits until no case has the terminal.
pub fn prints() {
    let Some(page) = page() else { return };
    page.reading.store(0, SeqCst);
    while page.holder.load(SeqCst) != 0 && !killed() {
        std::thread::sleep(POLL);
    }
}

/// In a case, at `breakpoint()`: waits for its turn at the terminal. The first
/// interrupt ends the wait by a `KeyboardInterrupt`.
pub fn take(py: Python<'_>, case: i32) -> PyResult<()> {
    let Some(page) = page() else { return Ok(()) };
    loop {
        if page.holder.load(SeqCst) == case {
            return Ok(());
        }
        if page
            .holder
            .compare_exchange(0, case, SeqCst, SeqCst)
            .is_ok()
        {
            let waited_for = page.reading.load(SeqCst);
            if waited_for != 0 && unsafe { libc::kill(waited_for, 0) } == 0 {
                return Ok(());
            }
            // purba has a line to print first.
            let _ = page.holder.compare_exchange(case, 0, SeqCst, SeqCst);
        }
        py.check_signals()?;
        py.detach(|| std::thread::sleep(POLL));
    }
}

/// In the zygote, as the case `pid` ended, before it reaps it.
pub fn ended(pid: i32) {
    if let Some(page) = page() {
        let _ = page.reading.compare_exchange(pid, 0, SeqCst, SeqCst);
        let _ = page.holder.compare_exchange(pid, 0, SeqCst, SeqCst);
    }
}

// --- a second interrupt -----------------------------------------------------

/// The second interrupt's signal, or 0.
static SECOND: AtomicI32 = AtomicI32::new(0);
/// Whether purba's loop reads cases, and so can still print their lines.
static READS: AtomicBool = AtomicBool::new(false);
static FRAMES: [AtomicI32; 66] = [const { AtomicI32::new(-1) }; 66];

/// Whether a second interrupt killed each process of the run.
pub fn killed() -> bool {
    SECOND.load(SeqCst) != 0
}

/// In purba's native handler, once it killed each process of the run. Gives
/// true when purba's loop goes on, to print the line of each case that started.
/// An alarm ends purba when that takes a second. A third interrupt ends it too.
pub fn second(signum: i32) -> bool {
    if !READS.load(SeqCst) || SECOND.swap(signum, SeqCst) != 0 {
        return false;
    }
    for fd in &FRAMES {
        let fd = fd.load(SeqCst);
        if fd >= 0 {
            // A child of a test can keep a pipe open, so no read may wait.
            unsafe {
                let flags = libc::fcntl(fd, libc::F_GETFL);
                libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
            }
        }
    }
    unsafe {
        libc::signal(
            libc::SIGALRM,
            late as extern "C" fn(i32) as libc::sighandler_t,
        );
        libc::alarm(1);
    }
    crate::held::new_row();
    true
}

extern "C" fn late(_: i32) {
    crate::interrupt::end_by(SECOND.load(SeqCst));
}

/// Ends purba by the second interrupt's signal, if one came. purba calls it once
/// its count printed.
pub fn end_if_killed() {
    if killed() {
        crate::interrupt::end_by(SECOND.load(SeqCst));
    }
}

/// Lives while purba reads the cases of a module. From its end on, purba prints
/// what is left of the report, and a third interrupt ends it at once.
pub struct Reading;

impl Reading {
    pub fn start() -> Self {
        READS.store(true, SeqCst);
        Self
    }
}

impl Drop for Reading {
    fn drop(&mut self) {
        READS.store(false, SeqCst);
    }
}
