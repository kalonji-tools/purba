//! PROTOTYPE (#1897), throwaway: the clock of each process of a run.
//!
//! A page that the run shares holds a slot for each process: its pid, the time
//! on the clock when it started, and what the limit did to it. The guard keeps
//! the clock, since it lives beside a zygote that loads. At the limit it asks
//! the process to stop by SIGUSR1, and kills it after the grace. purba reads
//! the slot once the process ended.
//!
//! The clock counts ticks of the guard. A Ctrl-Z stops the guard with the rest
//! of the job, and a tick that took much longer than a tick counts as two. So
//! a job that stopped, or a machine that slept, uses up no limit.
//!
//! `PURBA_PROTO_LIMIT_MS` is the limit. Without it, no process has one.
//! `PURBA_PROTO_GRACE_MS` is the time from the ask to the kill.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use std::fs::File;
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicU64, Ordering::SeqCst};
use std::time::{Duration, Instant};

use pyo3::Python;
use pyo3::types::PyAnyMethods;

const RUNS: i32 = 0;
const ASKED: i32 = 1;
const KILLED: i32 = 2;
/// The limit passed after an interrupt reached the run, so the interrupt names the case.
const LATE: i32 = 3;

/// A start that no clock reaches: the process has no limit.
const FREE: u64 = u64::MAX;

struct Slot {
    pid: AtomicI32,
    /// The case that a reader reads for, or 0.
    parent: AtomicI32,
    start: AtomicU64,
    asked: AtomicU64,
    stage: AtomicI32,
    over: AtomicBool,
}

struct Page {
    clock: AtomicU64,
    slots: [Slot; 256],
}

static PAGE: AtomicPtr<Page> = AtomicPtr::new(std::ptr::null_mut());

fn page() -> Option<&'static Page> {
    unsafe { PAGE.load(SeqCst).as_ref() }
}

/// The limit in milliseconds, or `None` when the run has none.
pub fn limit() -> Option<u64> {
    static LIMIT: OnceLock<Option<u64>> = OnceLock::new();
    *LIMIT.get_or_init(|| std::env::var("PURBA_PROTO_LIMIT_MS").ok()?.parse().ok())
}

/// The limit as a line shows it.
pub fn shown() -> String {
    let ms = limit().unwrap_or_default();
    if ms % 1000 == 0 {
        format!("{} s", ms / 1000)
    } else {
        format!("{ms} ms")
    }
}

fn tick() -> u64 {
    (limit().unwrap_or_default() / 20).clamp(10, 100)
}

/// In purba, before each fork of a zygote, and before the fork of the guard.
pub fn start() {
    if limit().is_none() {
        return;
    }
    if let Some(page) = page() {
        for slot in &page.slots {
            let pid = slot.pid.load(SeqCst);
            if pid > 0 && (slot.over.load(SeqCst) || unsafe { libc::kill(pid, 0) } != 0) {
                forget(pid);
            }
        }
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

fn slot_of(pid: i32) -> Option<&'static Slot> {
    page()?
        .slots
        .iter()
        .find(|slot| pid > 0 && slot.pid.load(SeqCst) == pid)
}

/// In a zygote, a case or a replay, before anything else: its clock starts.
/// A reader has no clock of its own, since `parent`, its case, waits for it.
pub fn enter(parent: i32) {
    let Some(page) = page() else { return };
    let own = crate::fork::pid();
    let slot = page
        .slots
        .iter()
        .find(|slot| slot.pid.compare_exchange(0, -1, SeqCst, SeqCst).is_ok())
        .expect("PROTOTYPE: 256 slots");
    slot.parent.store(parent, SeqCst);
    slot.stage.store(RUNS, SeqCst);
    slot.over.store(false, SeqCst);
    let start = if parent == 0 {
        page.clock.load(SeqCst)
    } else {
        FREE
    };
    slot.start.store(start, SeqCst);
    slot.pid.store(own, SeqCst);
}

/// In a process: it has no limit from now on. A debugger that a case calls
/// ends its limit, and a zygote that loaded waits for tests with none.
pub fn free() {
    if let Some(slot) = slot_of(crate::fork::pid()) {
        slot.start.store(FREE, SeqCst);
    }
}

/// In a zygote that ends: its clock starts again, for its `atexit` functions.
pub fn again() {
    if let (Some(page), Some(slot)) = (page(), slot_of(crate::fork::pid())) {
        slot.stage.store(RUNS, SeqCst);
        slot.start.store(page.clock.load(SeqCst), SeqCst);
    }
}

/// Whether the limit asked this process to stop.
pub fn asked() -> bool {
    slot_of(crate::fork::pid()).is_some_and(|slot| slot.stage.load(SeqCst) != RUNS)
}

/// In the parent of `pid`, as it ended and before it is reaped.
pub fn over(pid: i32) {
    if let Some(slot) = slot_of(pid) {
        slot.over.store(true, SeqCst);
    }
}

/// What the limit did to a process.
pub struct Stopped {
    pub killed: bool,
    pub place: Option<String>,
}

/// In purba, once the process `pid` ended, or a load gave its result: what the
/// limit did to it, if it stopped it.
pub fn stopped(pid: i32) -> Option<Stopped> {
    let stage = slot_of(pid)?.stage.load(SeqCst);
    (stage == ASKED || stage == KILLED).then(|| Stopped {
        killed: stage == KILLED,
        place: place(pid),
    })
}

/// In purba: the child whose frames it reads now, and what the limit did to
/// the last replay, with the row that names its expectation.
pub static CHILD: AtomicI32 = AtomicI32::new(0);
pub static REPLAYED: std::sync::Mutex<Option<(Stopped, String)>> = std::sync::Mutex::new(None);

/// In purba, once the child that it read ended: what the limit did to it. Adds
/// each stock that a killed child opened and never undid to `changed`, and
/// gives the child's slot back.
pub fn read(changed: &mut Vec<purba_fixtures::Changed>) -> Option<Stopped> {
    let child = CHILD.swap(0, SeqCst);
    if limit().is_none() || child <= 0 {
        return None;
    }
    let left = purba_fixtures::left_open(child.unsigned_abs());
    let stopped = stopped(child);
    if stopped.is_some() {
        changed.extend(left);
    }
    forget(child);
    stopped
}

/// The outcome of a case that the limit stopped.
pub fn outcome(stopped: Stopped, row: Option<String>) -> crate::Kind {
    crate::Kind::TimedOut {
        after: shown(),
        place: row.into_iter().chain(stopped.place).collect(),
        killed: stopped.killed,
    }
}

/// The project error of a module whose `what` ran past the limit.
pub fn error(stopped: Stopped, what: &str) -> crate::Error {
    let how = if stopped.killed {
        ", and purba killed it"
    } else {
        ""
    };
    crate::Error::project(format!("{what} ran past {}{how}", shown())).raised_in(stopped.place)
}

/// Gives the slot of `pid` back, and removes the file of its place.
pub fn forget(pid: i32) {
    if let Some(slot) = slot_of(pid) {
        slot.pid.store(0, SeqCst);
        drop(std::fs::remove_file(where_file(pid)));
    }
}

/// The guard's life while purba lives: it returns once the pipe `life`, whose
/// other end only purba holds, ends.
pub fn keep(life: i32) {
    let tick = tick();
    let mut last = Instant::now();
    loop {
        let mut fd = libc::pollfd {
            fd: life,
            events: libc::POLLIN | libc::POLLHUP,
            revents: 0,
        };
        let timeout = limit().map_or(-1, |_| tick as i32);
        let polled = unsafe { libc::poll(&mut fd, 1, timeout) };
        if polled > 0 && fd.revents != 0 {
            return;
        }
        let (Some(page), Some(limit)) = (page(), limit()) else {
            continue;
        };
        let took = last.elapsed().as_millis() as u64;
        last += Duration::from_millis(took);
        let clock = page.clock.fetch_add(took.min(2 * tick), SeqCst) + took.min(2 * tick);
        for slot in &page.slots {
            let pid = slot.pid.load(SeqCst);
            let start = slot.start.load(SeqCst);
            if pid <= 0 || start == FREE || slot.over.load(SeqCst) {
                continue;
            }
            let grace = crate::death::grace().as_millis() as u64;
            match slot.stage.load(SeqCst) {
                // A start reads the clock of the last tick, so one tick more
                // never stops a process early.
                RUNS if clock.saturating_sub(start) >= limit + tick => {
                    let stage = if crate::death::stopped() == 0 {
                        ASKED
                    } else {
                        LATE
                    };
                    slot.asked.store(clock, SeqCst);
                    slot.stage.store(stage, SeqCst);
                    unsafe { libc::kill(pid, libc::SIGUSR1) };
                    // A case that waits for a reader runs no Python until the
                    // reader ends, and a reader undoes nothing.
                    end_readers(page, pid);
                }
                stage @ (ASKED | LATE)
                    if clock.saturating_sub(slot.asked.load(SeqCst)) >= grace =>
                {
                    if stage == ASKED {
                        slot.stage.store(KILLED, SeqCst);
                    }
                    end_readers(page, pid);
                    unsafe { libc::kill(pid, libc::SIGKILL) };
                }
                _ => {}
            }
        }
    }
}

fn end_readers(page: &Page, case: i32) {
    for slot in &page.slots {
        let pid = slot.pid.load(SeqCst);
        if pid > 0 && slot.parent.load(SeqCst) == case && !slot.over.load(SeqCst) {
            unsafe { libc::kill(pid, libc::SIGKILL) };
        }
    }
}

fn where_file(pid: i32) -> PathBuf {
    std::env::temp_dir().join(format!("purba-proto-1897-{pid}.where"))
}

/// In a zygote before its load, and in each case and replay: SIGUSR1 writes
/// the stack to a file, also in C code, and then raises at the next line of
/// Python. It takes the place of a handler that the module's load installed.
pub fn arm(py: Python<'_>) {
    if limit().is_none() {
        return;
    }
    let main = py.import("__main__").expect("PROTOTYPE: __main__");
    if !main.hasattr("_purba_arm").unwrap_or(false) {
        let code = std::ffi::CString::new(include_str!("proto_soft.py")).expect("no NUL");
        py.run(&code, None, None).expect("PROTOTYPE: proto_soft");
    }
    let file = File::create(where_file(crate::fork::pid())).expect("PROTOTYPE: where");
    let fd = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 100) };
    main.call_method1("_purba_arm", (fd,))
        .expect("PROTOTYPE: arm");
}

/// Runs `undo`, which the ask does not cut: the undo has the rest of the limit
/// and the grace. `PURBA_PROTO_UNDO=cut` lets the ask raise in it too.
pub fn undo<R>(py: Python<'_>, undo: impl FnOnce() -> R) -> R {
    if limit().is_none() || std::env::var("PURBA_PROTO_UNDO").as_deref() == Ok("cut") {
        return undo();
    }
    let main = py.import("__main__").expect("PROTOTYPE: __main__");
    let name = "_purba_undoing";
    main.setattr(name, true).expect("PROTOTYPE: undoing");
    let gave = undo();
    main.setattr(name, false).expect("PROTOTYPE: undoing");
    gave
}

/// The innermost line of the tester's own files that ran as the limit asked
/// `pid` to stop.
fn place(pid: i32) -> Option<String> {
    let text = std::fs::read_to_string(where_file(pid)).ok()?;
    let here = std::env::current_dir().ok()?;
    let frame = |line: &str| {
        let (file, rest) = line
            .trim()
            .strip_prefix("File \"")?
            .split_once("\", line ")?;
        let (line, name) = rest.split_once(" in ")?;
        let own = std::path::Path::new(file).strip_prefix(&here).ok()?;
        (!file.contains("site-packages"))
            .then(|| format!("in {name}() at {}:{line}", own.display()))
    };
    // The place of a task comes after the stack, and its loop is on the stack.
    text.split_once("task:\n")
        .and_then(|(_, task)| task.lines().find_map(frame))
        .or_else(|| text.lines().find_map(frame))
}
