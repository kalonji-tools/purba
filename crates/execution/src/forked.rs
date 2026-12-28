//! The code of each forked process: the zygote, a test's process, and each
//! process that reads one expectation alone. `Worker` runs the steps of a test
//! in them. purba's side of the zygote is in `zygote.rs`.

use std::cell::RefCell;
use std::fs::File;
use std::io;
use std::ops::{ControlFlow, Range};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use pyo3::exceptions::PyAssertionError;
use pyo3::types::{PyAnyMethods, PyListMethods};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python};

use purba_assertion::{Alone, Ends, Loaded, Readers, Readings, Replaced, Stop, Verdict, Watched};
use purba_errors::{Shown, catch, panic};
use purba_fixtures::Changed;

use crate::facts::{Called, Expectation, Facts};
use crate::filters;
use crate::fork::{Forked, flush, fork, hold, pid, restore, wait};
use crate::frame::Message;
use crate::step::{Gives, Met};
use crate::{
    Error, Module, Purba, caught, descriptors, error, interrupt, mappings, paths, step, thread,
    warning, whence,
};

/// The zygote's arm of the fork that purba makes for `module`: it lives as the
/// zygote on `tests_in` and `frames_out`, the ends that it keeps, and ends the
/// process.
pub fn zygote(
    purba: &Purba<'_>,
    module: &Module,
    load: bool,
    // PROTOTYPE (#1903): false in a zygote of a holder, whose libraries registered theirs.
    clears_atexit: bool,
    inherited: &libc::sigaction,
    (tests_in, tests_out): (OwnedFd, Option<OwnedFd>),
    (frames_in, frames_out): (Vec<OwnedFd>, Vec<OwnedFd>),
) -> ! {
    if clears_atexit {
        call_atexit(purba.py, "_clear");
    }
    crate::holder::base(purba.py, module, &purba.folders.root);
    restore(inherited);
    drop((tests_out, frames_in));
    crate::death::in_zygote(); // PROTOTYPE (#1874)
    // The life of the child unwinds a panic before it reaches this frame, so
    // the error goes on a copy of the pipe.
    let spare = frames_out[0].try_clone().map(File::from);
    let payload = std::panic::catch_unwind(AssertUnwindSafe(|| {
        live_as_zygote(
            Worker::new(purba.py, purba.hook, &purba.folders),
            module,
            load,
            File::from(tests_in),
            frames_out.into_iter().map(File::from).collect(),
        );
    }))
    .err();
    if let (Ok(mut spare), Some(payload)) = (spare, payload) {
        let error = caught(payload.as_ref());
        drop(Message::Error(error).write(&mut spare));
    }
    exit(125)
}

/// The zygote's life, in the child of the fork, with `worker`.
fn live_as_zygote(
    mut worker: Worker<'_>,
    module: &Module,
    load: bool,
    mut tests: File,
    mut slots: Vec<File>,
) -> ! {
    let py = worker.py;
    // PROTOTYPE (#1802): the load speaks on the first slot's pipe.
    let mut frames = slots.remove(0);
    crate::seeds::load(
        py,
        &module.path.as_path().display().to_string(),
        Some(&module.path.at(&worker.folders.root).to_string_lossy()),
    );
    if load {
        let before = Held::now();
        let result = crate::death::loading(|| catch("execution", || worker.load(module))); // PROTOTYPE (#1874)
        crate::held::take_back(py); // PROTOTYPE (#1808)
        let failed = result.is_err();
        send(
            &mut frames,
            &result.map_or_else(Message::Error, |()| Message::Loaded),
        );
        send_threads(&worker, &mut frames);
        send_kept(&mut frames);
        if failed {
            send(&mut frames, &Message::Ready);
            end(py);
        }
        if shares(py, &before) {
            send(&mut frames, &Message::Reloads);
            end(py);
        }
    }
    // PROTOTYPE: name each test of the module that takes a stock, in a file
    // that purba reads after `Ready`. With no file, purba runs each test alone.
    if load && let Ok(loaded) = worker.module() {
        let module = loaded.module();
        let names: Vec<String> = module
            .dir()
            .map(|names| {
                names
                    .iter()
                    .filter_map(|name| name.extract().ok())
                    .collect()
            })
            .unwrap_or_default();
        let stocks: Vec<String> = names
            .into_iter()
            .filter(|name: &String| name.starts_with("test"))
            .filter(|name| {
                module
                    .getattr(name.as_str())
                    .is_ok_and(|test| purba_fixtures::takes_a_stock(&test))
            })
            .collect();
        drop(std::fs::write(stocks_file(pid()), stocks.join("\n")));
    }
    send(&mut frames, &Message::Ready);
    slots.insert(0, frames);
    let children = Children {
        module,
        loads: !load,
    };
    // PROTOTYPE: each ask lands in the first free slot, and the zygote writes
    // that slot to the pipe of places. It reads an ask only while a slot is
    // free. The zygote polls the pipe of tests and a pidfd of each child.
    // PROTOTYPE: the last slot runs each replay, and N counts the others.
    let n = slots.len() - 1;
    // PROTOTYPE: each running case: its pid, its pidfd, when it started, and
    // whether the time limit already sent it SIGUSR1.
    let mut running: Vec<Option<(libc::pid_t, OwnedFd, Instant, bool)>> =
        (0..=n).map(|_| None).collect();
    let limit = env_ms("PURBA_PROTO_LIMIT_MS");
    let grace = env_ms("PURBA_PROTO_GRACE_MS").unwrap_or(Duration::from_millis(1000));
    // PROTOTYPE: the handler of the stop survives each fork, so the zygote
    // installs it once, and no case imports asyncio for it.
    if let Some(limit) = limit {
        stop_at_limit(py, limit);
    }
    if std::env::var_os("PURBA_PROTO_HOLD_ASYNCIO").is_some() {
        drop(py.import("asyncio"));
    }
    let mut fanned = false;
    let (mut dead, mut killed): (Option<Instant>, bool) = (None, false); // PROTOTYPE (#1874)
    let mut open = true;
    let held = hold();
    let mut place = PLACE.lock().unwrap_or_else(PoisonError::into_inner).take();
    loop {
        if !open && running.iter().all(Option::is_none) {
            break;
        }
        let free = running[..n].iter().any(Option::is_none);
        let mut fds: Vec<libc::pollfd> = running
            .iter()
            .flatten()
            .map(|(_, pidfd, _, _)| libc::pollfd {
                fd: pidfd.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            })
            .collect();
        let listens = open && free;
        if listens {
            fds.push(libc::pollfd {
                fd: tests.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            });
        }
        // PROTOTYPE (#1874): purba's own pipe, whose end means that purba died.
        let watch = (dead.is_none()).then(crate::death::watched).flatten();
        let at_watch = fds.len();
        fds.extend(watch);
        // PROTOTYPE: poll no longer than the nearest time limit or kill.
        let timeout = limit.map_or(-1, |limit| {
            let now = Instant::now();
            running
                .iter()
                .flatten()
                .map(|(_, _, started, warned)| {
                    let at = *started + limit + if *warned { grace } else { Duration::ZERO };
                    i32::try_from(at.saturating_duration_since(now).as_millis()).unwrap_or(i32::MAX)
                })
                .min()
                .unwrap_or(-1)
        });
        let timeout = match dead {
            Some(_) if killed => 100,
            Some(at) => {
                i32::try_from(at.saturating_duration_since(Instant::now()).as_millis()).unwrap_or(0)
                    + 1
            }
            None => timeout,
        };
        // SAFETY: `fds` holds `fds.len()` live pollfds.
        let polled = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, timeout) };
        let timed_out = dead.is_some_and(|at: Instant| Instant::now() >= at);
        if timed_out && !killed {
            killed = true;
            crate::death::send_cases(libc::SIGKILL);
        }
        if watch.is_some() && fds[at_watch].revents != 0 {
            dead = Some(Instant::now() + crate::death::grace());
            open = false;
            crate::death::send_cases(libc::SIGTERM);
            continue;
        }
        fds.truncate(at_watch);
        // PROTOTYPE: the first interrupt that reaches the zygote reaches each case's group.
        let signum = interrupt::first();
        if crate::death::stopped() != 0 {
            open = false; // PROTOTYPE (#1807): each case has its own signal already.
        } else if signum != 0 && !fanned {
            fanned = true;
            // PROTOTYPE: an interrupt starts no new case, though asks wait in the pipe.
            open = false;
            for (pid, _, _, _) in running.iter().flatten() {
                // SAFETY: `kill` takes the group of a case that this zygote forked.
                unsafe { libc::kill(-*pid, signum) };
            }
        }
        if let Some(limit) = limit {
            let now = Instant::now();
            for (pid, _, started, warned) in running.iter_mut().flatten() {
                if !*warned && now >= *started + limit {
                    *warned = true;
                    // SAFETY: `kill` takes a case that this zygote forked.
                    unsafe { libc::kill(*pid, libc::SIGUSR1) };
                } else if *warned && now >= *started + limit + grace {
                    // SAFETY: `kill` takes the group of a case that this zygote forked.
                    let whom = if crate::death::one() { *pid } else { -*pid };
                    unsafe { libc::kill(whom, libc::SIGKILL) };
                }
            }
        }
        if polled <= 0 {
            continue;
        }
        for (slot, child) in running.iter_mut().enumerate() {
            let Some((pid, pidfd, _, _)) = child else {
                continue;
            };
            let raw = pidfd.as_raw_fd();
            if !fds.iter().any(|fd| fd.fd == raw && fd.revents != 0) {
                continue;
            }
            let pid = *pid;
            *child = None;
            // PROTOTYPE: end what the case left alive in its group, before its
            // zombie gives up the group's id.
            // SAFETY: `kill` takes the group of a case that this zygote forked.
            if !crate::death::one() {
                unsafe { libc::kill(-pid, libc::SIGKILL) };
            }
            crate::death::ended(pid); // PROTOTYPE (#1807)
            let waited = wait(pid);
            crate::death::case_reaped(pid); // PROTOTYPE (#1874)
            match waited {
                Ok(status) => send(&mut slots[slot], &Message::Ended(status)),
                Err(error) if reaped(&error) => {
                    send(&mut slots[slot], &Message::Taken);
                    send(&mut slots[slot], &Message::Ended(0));
                }
                Err(error) => panic!("purba cannot wait for its child {pid}: {error}"),
            }
        }
        if !(open && listens && fds.last().is_some_and(|fd| fd.revents != 0)) {
            continue;
        }
        let Ok(Some(Ok(message))) = Message::read(&mut tests) else {
            open = false;
            continue;
        };
        let (function, named, way, blocked, suppressed) = match message {
            Message::Test {
                function,
                case,
                blocked,
                suppressed,
            } => (function, case, Way::Test, blocked, suppressed),
            Message::Replay {
                function,
                case,
                index,
            } => (function, case, Way::Replay(index), Vec::new(), Vec::new()),
            _ => {
                open = false;
                continue;
            }
        };
        let slot = match way {
            Way::Replay(_) => n,
            Way::Test => running[..n].iter().position(Option::is_none).unwrap_or(0),
        };
        if let Some(place) = place.as_mut() {
            drop(io::Write::write_all(
                place,
                &[u8::try_from(slot).unwrap_or(u8::MAX)],
            ));
        }
        crate::death::race(); // PROTOTYPE (#1807)
        match fork(py) {
            Ok(Forked::Child) => {
                restore(&held);
                drop(place.take());
                // PROTOTYPE: a group of its own, so that a kill reaches what it
                // forks; and it dies with the zygote.
                // SAFETY: both act on this process alone.
                unsafe {
                    if !crate::death::one() {
                        libc::setpgid(0, 0);
                    }
                    #[cfg(target_os = "linux")]
                    if !crate::death::one() && std::env::var_os("PURBA_PROTO_NO_KERNEL").is_none() {
                        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
                    }
                }
                drop(tests);
                drop(running);
                let frames = slots.swap_remove(slot);
                drop(slots);
                live_as_child(
                    py,
                    &mut worker,
                    &children,
                    (&function, named.as_deref(), &blocked, &suppressed),
                    way,
                    frames,
                )
            }
            Ok(Forked::Parent(pid)) => {
                running[slot] = Some((pid, end_of(pid), Instant::now(), false));
            }
            Err(error) => {
                let refusal = match way {
                    Way::Replay(_) => Message::Refused(format!("{CANNOT_READ}: {error}")),
                    Way::Test => {
                        Message::Error(Error::project(format!("purba cannot fork: {error}")))
                    }
                };
                send(&mut slots[slot], &refusal);
                send(&mut slots[slot], &Message::Ended(0));
            }
        }
    }
    restore(&held);
    end(py)
}

/// PROTOTYPE: a descriptor that polls readable once the child `pid` ended.
#[cfg(target_os = "linux")]
fn end_of(pid: libc::pid_t) -> OwnedFd {
    // SAFETY: `pidfd_open` only opens a descriptor of the child `pid`.
    let raw = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
    assert!(raw >= 0, "PROTOTYPE: pidfd_open failed");
    // SAFETY: the kernel just opened `raw` for this process alone.
    unsafe { OwnedFd::from_raw_fd(raw as libc::c_int) }
}

/// PROTOTYPE (#1897): macOS has no pidfd, so a kqueue watches the child.
#[cfg(target_os = "macos")]
fn end_of(pid: libc::pid_t) -> OwnedFd {
    // SAFETY: each event is a live value, and the kernel opens `raw` for this
    // process alone.
    unsafe {
        let raw = libc::kqueue();
        assert!(raw >= 0, "PROTOTYPE: kqueue failed");
        let mut event: libc::kevent = std::mem::zeroed();
        event.ident = pid as libc::uintptr_t;
        event.filter = libc::EVFILT_PROC;
        event.flags = libc::EV_ADD;
        event.fflags = libc::NOTE_EXIT;
        if libc::kevent(raw, &event, 1, std::ptr::null_mut(), 0, std::ptr::null()) != 0 {
            // The child ended already, so the queue holds an event at once.
            event.filter = libc::EVFILT_USER;
            event.fflags = 0;
            libc::kevent(raw, &event, 1, std::ptr::null_mut(), 0, std::ptr::null());
            event.flags = 0;
            event.fflags = libc::NOTE_TRIGGER;
            libc::kevent(raw, &event, 1, std::ptr::null_mut(), 0, std::ptr::null());
        }
        OwnedFd::from_raw_fd(raw)
    }
}

/// PROTOTYPE: the end of the pipe of places that the zygote writes.
pub(crate) static PLACE: Mutex<Option<File>> = Mutex::new(None);

/// PROTOTYPE: the file where the zygote `pid` names the tests that take a stock.
pub(crate) fn stocks_file(pid: libc::pid_t) -> PathBuf {
    std::env::temp_dir().join(format!("purba-proto-stocks-{pid}"))
}

/// PROTOTYPE: a duration in milliseconds from the environment variable `name`.
fn env_ms(name: &str) -> Option<Duration> {
    std::env::var(name)
        .ok()?
        .parse()
        .ok()
        .map(Duration::from_millis)
}

/// PROTOTYPE: SIGUSR1 raises `TimeLimit`, a `BaseException`, at the next line
/// of Python, so the undo of the case runs, and an `except Exception` lets it by.
fn stop_at_limit(py: Python<'_>, limit: Duration) {
    let code = format!(
        "LIMIT = {}\n{}",
        limit.as_millis(),
        include_str!("proto_soft.py")
    );
    let code = std::ffi::CString::new(code).expect("PROTOTYPE: no NUL");
    py.run(&code, None, None).expect("PROTOTYPE: stop_at_limit");
}

/// PROTOTYPE: an `async def` test gives a coroutine; it runs in a new event
/// loop of its own case, and its tasks are cancelled before the loop closes.
fn awaited<'py>(py: Python<'py>, value: Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let coroutine = py
        .import("inspect")?
        .call_method1("iscoroutine", (&value,))?
        .is_truthy()?;
    if !coroutine {
        return Ok(value);
    }
    // PROTOTYPE: with a time limit, `_purba_run` keeps the task, so that the
    // stop can cancel it.
    if let Ok(run) = py.import("__main__")?.getattr("_purba_run") {
        return run.call1((value,));
    }
    py.import("asyncio")?.call_method1("run", (value,))
}

/// What the zygote asks of a child: to run a test, or to replay it and read
/// the expectation at an index alone.
#[derive(Clone, Copy)]
enum Way {
    Test,
    Replay(usize),
}

/// What each child of a zygote starts from: the module, and whether the child
/// loads it. A child loads it when the zygote loaded nothing, since the first
/// zygote's load left a thread alive, a file descriptor or a shared mapping.
struct Children<'m> {
    module: &'m Module,
    loads: bool,
}

/// Whether a Python thread other than the main one is alive, as the hook that
/// purba took sees.
pub(crate) fn threaded(py: Python<'_>) -> bool {
    thread::taken(py)
        .and_then(|hook| hook.get().others(py).ok())
        .is_some_and(|others| !others.is_empty())
}

/// Whether a process that this one forks cannot stand for it: a Python thread
/// other than the main one is alive, and a fork keeps only the thread that
/// called it; or this one holds a file descriptor or a shared mapping that
/// `before` lacks, and a fork shares it.
fn shares(py: Python<'_>, before: &Held) -> bool {
    threaded(py) || before.grew(&Held::now())
}

/// What a process holds that each process it forks shares: its file
/// descriptors and its shared mappings. A list is `None` when it did not read.
pub(crate) struct Held {
    descriptors: Option<Vec<descriptors::Descriptor>>,
    mappings: Option<Vec<mappings::Mapping>>,
}

impl Held {
    /// What this process holds now.
    pub(crate) fn now() -> Self {
        Self {
            descriptors: descriptors::listed(),
            mappings: mappings::listed(),
        }
    }

    /// Whether `now` holds a descriptor or a mapping that `self` lacks.
    pub(crate) fn grew(&self, now: &Self) -> bool {
        grew(self.descriptors.as_deref(), now.descriptors.as_deref())
            || grew(self.mappings.as_deref(), now.mappings.as_deref())
    }
}

/// Whether `now` holds an item that `before` lacks: for a descriptor, a new
/// number or a number that reaches another file; for a mapping, new addresses
/// or addresses that map another file. A list that did not read counts as one
/// that holds a new item.
fn grew<T: PartialEq>(before: Option<&[T]>, now: Option<&[T]>) -> bool {
    match (before, now) {
        (Some(before), Some(now)) => now.iter().any(|held| !before.contains(held)),
        _ => true,
    }
}

/// What a message asks of a child: the test's function, the name of its case,
/// the stocks that block it, and the checks that its suppressions reach.
type Asked<'a> = (&'a str, Option<&'a str>, &'a [Changed], &'a [String]);

/// The life of a child of the zygote: a test's process, or a replay, as `way`
/// says. Each child sends its pid, loads the module when `children` says so,
/// and sends what it found and the first interrupt that it kept. A process
/// that the test forks and that returns from the test ends with no frame.
///
/// A test's process runs the test `function`, as its case `named` gives its
/// inputs when it has one, and which a stock of `blocked` can block. Fixtures
/// lets through each fault of a check of `suppressed`. It sends
/// each thing that its step met: its facts, each error and each changed or
/// unchecked stock of the undo of its stocks, its own error, a panic that the
/// hook noted, and whether the first interrupt landed in the step. It decides
/// nothing from them. It then joins its threads, runs its `atexit` functions,
/// and sends the error of each thread.
///
/// A replay runs the test again, and reads only the expectation at its index.
/// It ends at that expectation, and `REPLAYS` undoes its stocks. It sends what
/// that undo gave, then its verdict. It writes nothing to stdout or stderr,
/// since the case wrote what the test writes once. It sends no error of a
/// thread, since the case sent them once.
fn live_as_child(
    py: Python<'_>,
    worker: &mut Worker<'_>,
    children: &Children<'_>,
    (function, named, blocked, suppressed): Asked<'_>,
    way: Way,
    mut frames: File,
) -> ! {
    crate::death::in_child(); // PROTOTYPE (#1874)
    let own = pid();
    // PROTOTYPE: a replay holds what it writes too, and purba drops it.
    let made = crate::held::make(own);
    crate::held::name(format!(
        "{}::{function}{}",
        children.module.path.display(),
        named.map(|case| format!("::{case}")).unwrap_or_default()
    ));
    send(&mut frames, &Message::Forked(own));
    crate::held::hold(own, made);
    if let Way::Replay(_) = way {
        crate::held::skip_breakpoints();
        purba_kit::no_debugger(py);
        REPLAYS.hold(own, &frames);
    }
    *STARTED.lock().unwrap_or_else(PoisonError::into_inner) = Held::now();
    call_atexit(py, "_clear");
    let mut facts = None;
    let mut met = Met {
        panic: None,
        interrupted: false,
    };
    let result = catch("execution", || {
        if children.loads {
            crate::held::apart(
                own,
                || worker.load(children.module),
                |loaded| loaded.is_ok() && !interrupt::kept_now(),
            )?;
            // The load in the first zygote already handed on the errors of these
            // threads.
            drop(worker.threads());
            if interrupt::kept_now() {
                met.interrupted = true;
                return Ok(());
            }
        }
        let path = children.module.path.as_path().display().to_string();
        crate::seeds::case(py, &format!("{path} {function} {}", named.unwrap_or("")));
        match way {
            Way::Test => {
                let (gathered, own, step) = worker.gather(function, named, blocked, suppressed);
                facts = gathered;
                met = step;
                own
            }
            Way::Replay(index) => {
                // The load can start a debugger of its own.
                purba_kit::no_debugger(py);
                worker.replay(function, named, index)
            }
        }
    });
    if pid() == own {
        let ran = if matches!(way, Way::Test) {
            "case"
        } else {
            "replay"
        };
        crate::seeds::told(py, &format!("{ran} {function} {}", named.unwrap_or("")));
    }
    if pid() != own {
        exit(0);
    }
    if let Some(facts) = facts {
        send(&mut frames, &Message::Facts(Box::new(facts)));
    }
    send_undone(&mut frames, worker.undone());
    if let Way::Replay(_) = way {
        send_undone(&mut frames, REPLAYS.undo(py));
    }
    match (way, result) {
        (Way::Replay(_), Ok(())) if !met.interrupted => REPLAYS.end(Verdict::Raises),
        (_, Ok(())) => {}
        (_, Err(error)) => send(&mut frames, &Message::Error(error)),
    }
    if let Some(noted) = met.panic {
        let panicked = crate::internal(noted.caught_by("execution"));
        send(&mut frames, &Message::Error(panicked));
    }
    if matches!(way, Way::Test) && met.interrupted {
        send(&mut frames, &Message::Interrupted);
    }
    if matches!(way, Way::Test) {
        interrupt::calling(py, || join(py, worker));
        call_atexit(py, "_run_exitfuncs");
        send_threads(worker, &mut frames);
    }
    send_kept(&mut frames);
    flush(py);
    exit(0)
}

/// Joins each thread other than the main one that is alive and is not a
/// daemon, until an interrupt raises in a join.
fn join(py: Python<'_>, worker: &Worker<'_>) {
    let Ok(others) = worker.hook.get().others(py) else {
        return;
    };
    for thread in others {
        let thread = thread.bind(py);
        let daemon = thread
            .getattr("daemon")
            .and_then(|daemon| daemon.is_truthy())
            .unwrap_or(true);
        if !daemon && thread.call_method0("join").is_err() {
            return;
        }
    }
}

/// Writes the first interrupt that the process kept, if it kept one.
fn send_kept(frames: &mut File) {
    let signum = interrupt::first();
    if signum != 0 {
        send(frames, &Message::Kept(signum));
    }
}

/// Writes what an undo gave: whether it gave a project error, then the line of
/// each, and each stock that it left changed or unchecked.
fn send_undone(frames: &mut File, undone: purba_fixtures::Undone) {
    if !undone.errors.is_empty() {
        send(frames, &Message::UndoRaised);
    }
    for (words, frame) in undone.errors {
        send(frames, &Message::Beside { words, frame });
    }
    for changed in undone.changed {
        send(frames, &Message::Changed(changed));
    }
}

/// Writes the error of each thread that the worker took.
fn send_threads(worker: &Worker<'_>, frames: &mut File) {
    for (step, error) in worker.threads() {
        let message = match step {
            Step::Load => Message::LoadThread(error.to_string()),
            Step::Test => Message::TestThread(error.to_string()),
        };
        send(frames, &message);
    }
}

/// Writes `message`, and ends the process when the pipe refuses it: purba no
/// longer reads.
fn send(frames: &mut File, message: &Message) {
    if message.write(frames).is_err() {
        exit(0);
    }
}

/// Calls `function` of the module `atexit`. Its error has no test to charge.
pub(crate) fn call_atexit(py: Python<'_>, function: &str) {
    drop(
        py.import("atexit")
            .and_then(|atexit| atexit.getattr(function))
            .and_then(|call| purba_kit::tester(py, || call.call0())),
    );
}

/// Ends the zygote: runs each `atexit` function that its load registered, and
/// writes what Python buffered.
fn end(py: Python<'_>) -> ! {
    crate::death::loading(|| call_atexit(py, "_run_exitfuncs")); // PROTOTYPE (#1874)
    flush(py);
    exit(0)
}

/// Ends the process now, with no `atexit` function and no wait for threads.
fn exit(code: libc::c_int) -> ! {
    // SAFETY: `_exit` takes any code, and ends the process.
    unsafe { libc::_exit(code) }
}

/// What the case's process held as it started, before it loaded the module or
/// built the inputs of its test.
static STARTED: Mutex<Held> = Mutex::new(Held {
    descriptors: None,
    mappings: None,
});

/// Whether another wait took the child: a wait of the test, or of its module,
/// that waits for any child.
fn reaped(error: &io::Error) -> bool {
    error.raw_os_error() == Some(libc::ECHILD)
}

/// Names what a case replaced since the filters were last held: a hook of the
/// process or the warning filters, as the hook names them, or else the events
/// of the watch of the paths. Gives `None` when it replaced none.
fn replaced(py: Python<'_>) -> Option<purba_assertion::Replaced> {
    thread::replaced(py).or_else(paths::replaced)
}

/// The readers of a case: a process that the case's process forks for each
/// expectation after the first, before any reading, to read that expectation
/// alone. A reader ends with its verdict as its exit code. The steps of a case
/// also ask here what it replaced, and the first expectation stops the watch
/// of its paths.
struct Forks;

static READERS: Forks = Forks;

const HOLDS: libc::c_int = 0;
const FAILS: libc::c_int = 1;
const RAISES: libc::c_int = 2;
const REFUSED: libc::c_int = 3;

/// The refusal of a fork of a reader or of a replay, before the operating
/// system's error.
const CANNOT_READ: &str = "purba cannot fork to read an expectation alone";

impl Ends for Forks {
    fn end(&self, verdict: Verdict) -> ! {
        exit(match verdict {
            Verdict::Holds => HOLDS,
            Verdict::Fails => FAILS,
            Verdict::Raises => RAISES,
            Verdict::Refused => REFUSED,
        })
    }
}

impl Readers for Forks {
    fn alone(&self, py: Python<'_>, later: Range<usize>) -> Alone {
        paths::stop();
        if shares(py, &STARTED.lock().unwrap_or_else(PoisonError::into_inner)) {
            return Alone::Replay;
        }
        read(py, later)
    }

    fn replaced(&self, py: Python<'_>) -> Option<Replaced> {
        replaced(py)
    }

    fn settle(&self, py: Python<'_>) {
        thread::settle(py);
    }
}

/// Forks a reader for each expectation in `later`, one at a time, and waits
/// for each. Gives [`Alone::Reader`] in a reader. In the process that forked
/// them, it gives the verdict of each, and why it forked no more: a refused
/// fork, or a reader that another wait took.
fn read(py: Python<'_>, later: Range<usize>) -> Alone {
    let mut verdicts = Vec::new();
    for index in later {
        // PROTOTYPE (#1807): an interrupt forks no further reader.
        if crate::death::stopped() != 0 {
            let stopped = Stop::Refused(format!("{CANNOT_READ}: an interrupt stopped the run"));
            return Alone::Read(verdicts, Some(stopped));
        }
        let held = hold();
        let pid = match fork(py) {
            Ok(Forked::Child) => {
                restore(&held);
                crate::death::in_reader(); // PROTOTYPE (#1874)
                crate::held::drop_the_rest();
                return Alone::Reader(index);
            }
            Ok(Forked::Parent(pid)) => pid,
            Err(error) => {
                restore(&held);
                let refused = Stop::Refused(format!("{CANNOT_READ}: {error}"));
                return Alone::Read(verdicts, Some(refused));
            }
        };
        crate::death::ended(pid); // PROTOTYPE (#1807)
        let waited = wait(pid);
        crate::death::case_reaped(pid); // PROTOTYPE (#1874)
        restore(&held);
        match waited {
            Ok(status) => verdicts.push((index, verdict(status))),
            Err(error) if reaped(&error) => {
                return Alone::Read(verdicts, Some(Stop::Reaped(index)));
            }
            Err(error) => panic!("purba cannot wait for the reader {pid}: {error}"),
        }
    }
    Alone::Read(verdicts, None)
}

/// How a replay ends. A replay reads one expectation, and forks no reader. It
/// ends by undoing its stocks, then sending what the undo gave, its
/// verdict and the first interrupt that it kept to purba, as frames, on the
/// pipe that it holds. A process that the test forks in the replay ends as a
/// reader does.
struct Replays {
    frames: Mutex<Option<(libc::pid_t, File)>>,
    stocks: Mutex<Option<(purba_fixtures::Stocks, whence::Folders)>>,
}

static REPLAYS: Replays = Replays {
    frames: Mutex::new(None),
    stocks: Mutex::new(None),
};

impl Replays {
    /// Holds a copy of the pipe of frames of the replay `pid`. Without one,
    /// the replay ends as a reader does.
    fn hold(&self, pid: libc::pid_t, frames: &File) {
        if let Ok(copy) = frames.try_clone() {
            *self.frames.lock().unwrap_or_else(PoisonError::into_inner) = Some((pid, copy));
        }
    }

    /// Keeps the stocks that the replay built, for its end to undo, beside the
    /// folders that the line of a raise in that undo reads.
    fn keep(&self, stocks: purba_fixtures::Stocks, folders: &whence::Folders) {
        *self.stocks.lock().unwrap_or_else(PoisonError::into_inner) =
            Some((stocks, folders.clone()));
    }

    /// Undoes the stocks that the replay built, once, as the undo of a case
    /// does, with the fingerprint after each `restore`, and gives what the
    /// undo gave.
    fn undo(&self, py: Python<'_>) -> purba_fixtures::Undone {
        let kept = self
            .stocks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let Some((stocks, folders)) = kept else {
            return purba_fixtures::Undone::default();
        };
        let undoing = purba_fixtures::Undoing {
            shown: Box::new(|file: &str| whence::from_root(&folders, file)),
            frame: Box::new(|err: &PyErr| whence::of(py, &folders, err, None)),
            kept: Box::new(interrupt::kept_now),
        };
        stocks.undo(py, true, &undoing)
    }
}

impl Ends for Replays {
    fn end(&self, verdict: Verdict) -> ! {
        let held = self
            .frames
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let own = pid();
        if let Some((replay, mut frames)) = held
            && replay == own
        {
            send_undone(&mut frames, Python::attach(|py| self.undo(py)));
            send(&mut frames, &Message::Verdict(verdict));
            send_kept(&mut frames);
            exit(0)
        }
        READERS.end(verdict)
    }
}

/// The verdict of a reader that ended with the wait status
/// `status`. One that a signal ends gives `Raises`, as does any exit code but
/// the four of a verdict.
const fn verdict(status: libc::c_int) -> Verdict {
    if !libc::WIFEXITED(status) {
        return Verdict::Raises;
    }
    match libc::WEXITSTATUS(status) {
        HOLDS => Verdict::Holds,
        FAILS => Verdict::Fails,
        REFUSED => Verdict::Refused,
        _ => Verdict::Raises,
    }
}

/// The step that a thread's exception charges: the load of the module, or the
/// test that a test's process ran. It is the step that left the thread alive,
/// or else the step that ran last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Load,
    Test,
}

/// Loads a module in a zygote, and runs a test in each child of the zygote.
///
/// It loads at most one module, the one of its process, and keeps it and its
/// path, or keeps only its path when its load failed. It keeps the words of
/// each warning of the load that a suppression let through, the step that
/// left each thread alive, and what the undo of the test's stocks gave.
struct Worker<'py> {
    py: Python<'py>,
    loaded: Option<Loaded<'py>>,
    path: Option<PathBuf>,
    warned_as_it_loaded: Vec<String>,
    hook: &'static Py<thread::Hook>,
    folders: &'py whence::Folders,
    owners: Vec<(Py<PyAny>, Step)>,
    last: Option<Step>,
    undone: RefCell<purba_fixtures::Undone>,
}

/// What `call` gives: the facts of the case, or `None` when the first interrupt
/// landed before the call, or an error; and whether the first interrupt landed
/// in the step.
type Given = (Result<Option<Facts>, Error>, bool);

/// What a load or a call meets, from before its first line of Python: the
/// window of the first interrupt, and the threads other than the main one that
/// were alive then.
struct Window {
    interrupt: interrupt::Window,
    alive: Vec<Py<PyAny>>,
}

impl<'py> Worker<'py> {
    /// A worker that has loaded nothing, and charges each thread through
    /// `hook`, which purba took. It reads each module under the root of
    /// `folders`.
    const fn new(
        py: Python<'py>,
        hook: &'static Py<thread::Hook>,
        folders: &'py whence::Folders,
    ) -> Self {
        Self {
            py,
            loaded: None,
            path: None,
            warned_as_it_loaded: Vec::new(),
            hook,
            folders,
            owners: Vec::new(),
            last: None,
            undone: RefCell::new(purba_fixtures::Undone {
                errors: Vec::new(),
                changed: Vec::new(),
            }),
        }
    }

    /// Calls `function` of the module that `load` loaded, with the inputs of
    /// its case `named` when it has one, and gathers the
    /// facts of its case, when the call ran. Also gives the step's own error,
    /// and what the step met: a panic that the hook noted, and whether the
    /// first interrupt landed in the step. When it landed before the test's
    /// call, the call does not run. It decides nothing from them. Each thread
    /// that the step leaves alive gets the test as its step, unless it has
    /// one. A stock of `blocked` blocks the test. `suppressed` names each check
    /// of fixtures that a suppression of the test reaches.
    fn gather(
        &mut self,
        function: &str,
        named: Option<&str>,
        blocked: &[Changed],
        suppressed: &[String],
    ) -> (Option<Facts>, Result<(), Error>, Met) {
        let window = self.open();
        let (own, interrupted) = self.call(&window, function, named, blocked, suppressed);
        // A call that stopped before its undo leaves a stage set.
        drop(warning::recorder(self.py).take());
        let met = self.close(&window, Step::Test, interrupted);
        match own {
            Ok(facts) => (facts, Ok(()), met),
            Err(error) => (None, Err(error), met),
        }
    }

    /// Loads `module`, the one module of its process, and keeps it, or keeps
    /// no module when its load fails. The load takes the note of a panic, so
    /// no later test takes it. Each thread that the load leaves alive gets the
    /// load as its step. When the first interrupt landed in the load, it gives
    /// no project error, and keeps no module. It keeps each warning of the
    /// load, when the module suppresses the check of a warning that no test
    /// expects.
    ///
    /// # Errors
    ///
    /// The load raised, or a line of the module led to a warning that the
    /// module does not suppress. An internal error when the module caught a
    /// panic and the panic hook noted it. A later call names the module that
    /// did not load.
    fn load(&mut self, module: &Module) -> Result<(), Error> {
        let read = module.path.at(&self.folders.root);
        self.path = Some(read.clone());
        let window = self.open();
        let py = self.py;
        let folders = self.folders;
        let (own, interrupted) = if window.interrupt.kept() {
            (Ok(None), true)
        } else {
            let recorder = warning::recorder(py);
            warning::show_every_warning(py);
            thread::hold_filters(py);
            filters::install(py, &read.to_string_lossy());
            recorder.set(warning::Stage::Load(read.to_string_lossy().into_owned()));
            let (own, landed) = interrupt::calling(py, || {
                let loaded = paths::load(py, || {
                    let shown = module.path.as_path();
                    let loaded = purba_assertion::load_shown(py, &read, shown, &module.rewrite)
                        .map_err(|err| error(&err))?;
                    if thread::settle(py) || filters::own().is_some() {
                        return Err(Error::project(
                            "[hook-replaced] the module replaced the warning filters as it \
                             loaded, and a test keeps the filters that the run began with"
                                .to_owned(),
                        ));
                    }
                    if let Some(replaced) = thread::replaced(py) {
                        return Err(Error::project(format!(
                            "[hook-replaced] the module replaced {} as it loaded, and {}",
                            replaced.what(),
                            replaced.rule()
                        )));
                    }
                    Ok(loaded)
                })?;
                let warned: Vec<String> = said(folders, &recorder.take())
                    .into_iter()
                    .map(|(_, words)| words)
                    .collect();
                if !warned.is_empty() && !module.suppressing_load_warnings {
                    return Err(Error::project(format!(
                        "[unexpected-warning] {}",
                        warned.join("; ")
                    )));
                }
                Ok((loaded, warned))
            });
            // A load that raised leaves its warnings kept.
            drop(recorder.take());
            (own.map(Some), landed)
        };
        let met = self.close(&window, Step::Load, interrupted);
        let (kept, result) = match step::decide(own, met) {
            Ok(Gives::Own(Some((loaded, warned)))) => {
                self.warned_as_it_loaded = warned;
                (Some(loaded), Ok(()))
            }
            Ok(Gives::Own(None) | Gives::Interrupted) => (None, Ok(())),
            Err(error) => (None, Err(error)),
        };
        self.loaded = kept;
        result
    }

    /// The module that `load` loaded.
    fn module(&self) -> Result<&Loaded<'py>, Error> {
        self.loaded.as_ref().ok_or_else(|| {
            let path = self
                .path
                .as_deref()
                .unwrap_or_else(|| "the module".as_ref());
            Error::project(format!("{} did not load", path.display()))
        })
    }

    /// The name `named` beside the object that the loaded module binds to it,
    /// or `None` for a test with no case.
    ///
    /// # Errors
    ///
    /// The module did not load, or binds no `named`.
    fn case<'n>(
        &self,
        named: Option<&'n str>,
    ) -> Result<Option<(&'n str, Bound<'py, PyAny>)>, Error> {
        let Some(name) = named else {
            return Ok(None);
        };
        let object = self
            .module()?
            .module()
            .getattr(name)
            .map_err(|err| error(&err))?;
        Ok(Some((name, object)))
    }

    /// Opens the window of a step, before its first line of Python.
    fn open(&self) -> Window {
        let interrupt = interrupt::Window::open();
        Window {
            interrupt,
            alive: self.hook.get().others(self.py).unwrap_or_default(),
        }
    }

    /// Closes the window of `step`. Gives `step` each thread that the step left
    /// alive, and takes the note of a panic.
    fn close(&mut self, window: &Window, step: Step, interrupted: bool) -> Met {
        self.own(&window.alive, step);
        Met {
            panic: panic::take(),
            interrupted,
        }
    }

    /// Takes each exception that a thread raised since the last take, in the
    /// order threads raised them, as a project error with its step. A thread
    /// with no step charges the load or the test that ran last. Before any
    /// load or test, it takes nothing.
    fn threads(&self) -> Vec<(Step, Error)> {
        let Some(last) = self.last else {
            return Vec::new();
        };
        self.hook
            .get()
            .take()
            .into_iter()
            .map(|raised| {
                let step = raised
                    .thread
                    .and_then(|thread| {
                        self.owners
                            .iter()
                            .find(|(owned, _)| owned.is(&thread))
                            .map(|&(_, step)| step)
                    })
                    .unwrap_or(last);
                (step, Error::project(raised.text))
            })
            .collect()
    }

    /// Gives `step` each thread that is alive now and was not in `before`, and
    /// has no step yet. `step` then ran last.
    fn own(&mut self, before: &[Py<PyAny>], step: Step) {
        let new: Vec<Py<PyAny>> = self
            .hook
            .get()
            .others(self.py)
            .unwrap_or_default()
            .into_iter()
            .filter(|thread| {
                !before
                    .iter()
                    .chain(self.owners.iter().map(|(owned, _)| owned))
                    .any(|known| known.is(thread))
            })
            .collect();
        self.owners
            .extend(new.into_iter().map(|thread| (thread, step)));
        self.last = Some(step);
    }

    /// The module that `load` loaded and its test `function`, or what the call
    /// gives without a call: the error of a test that it cannot find or call,
    /// or the facts of a skipped test. Also says whether the first interrupt
    /// landed since `window` opened.
    fn find(
        &self,
        window: &Window,
        function: &str,
    ) -> ControlFlow<Given, (&Loaded<'py>, Bound<'py, PyAny>)> {
        let loaded = match self.module() {
            Ok(loaded) => loaded,
            Err(error) => return ControlFlow::Break((Err(error), window.interrupt.kept())),
        };
        let test = match loaded.module().getattr(function) {
            Ok(test) => test,
            Err(err) => return ControlFlow::Break((Err(error(&err)), window.interrupt.kept())),
        };
        if let Some(reason) = purba_kit::skipped(&test) {
            let facts = Facts {
                called: Called::Skipped(reason),
                ..Facts::default()
            };
            return ControlFlow::Break((Ok(Some(facts)), window.interrupt.kept()));
        }
        // A call of an object that is not callable runs no code, and gives
        // CPython's own `TypeError`.
        if !test.is_callable()
            && let Err(err) = test.call0()
        {
            return ControlFlow::Break((Err(error(&err)), window.interrupt.kept()));
        }
        ControlFlow::Continue((loaded, test))
    }

    /// Looks `function` up in the module that `load` loaded. A function whose
    /// attribute of the kit holds the reason of `skip_if` is never called, and
    /// its facts hold that reason. Builds the inputs of any other through
    /// fixtures, from the object that the module binds to `named` when the
    /// test has cases, and calls it with them, unless
    /// the first interrupt landed since `window` opened, and watches the paths
    /// of the call. An input that fixtures refused, and a fixture that raised,
    /// give a project error. A stock of `blocked` gives facts that hold the
    /// words that block the test. Each fault of fixtures that a check of
    /// `suppressed` names goes into the facts as a fault of the form. After
    /// the call, or after a build that stopped, it undoes each stock that
    /// fixtures built. Also says whether the first interrupt landed in the
    /// step. Each warning of the build, the call or the undo counts, and the
    /// facts hold its words, with those of the load that a suppression let
    /// through.
    /// Gives the facts of the case, or `None` when the first interrupt landed
    /// before the call. When a thread was alive at the first expectation, or
    /// the case held a file descriptor that it opened or a shared mapping that
    /// it made, the facts hold each later expectation for a replay.
    fn call(
        &self,
        window: &Window,
        function: &str,
        named: Option<&str>,
        blocked: &[Changed],
        suppressed: &[String],
    ) -> Given {
        let py = self.py;
        let (loaded, test) = match self.find(window, function) {
            ControlFlow::Continue(found) => found,
            ControlFlow::Break(given) => return given,
        };
        let recorder = warning::recorder(py);
        recorder.set(warning::Stage::Build);
        if filters::mode() != filters::Mode::Main {
            thread::hold_filters(py);
        }
        let (inputs, stocks) = match self.build(window, &test, named, blocked, suppressed) {
            ControlFlow::Continue(built) => built,
            ControlFlow::Break(given) => return given,
        };
        let tested = loaded.test(function);
        let before = tested.first_expectation().unwrap_or(usize::MAX);
        if filters::mode() == filters::Mode::Main {
            thread::hold_filters(py);
        } else {
            thread::settle(py);
        }
        let code = test.getattr("__code__").ok();
        recorder.set(warning::Stage::Call(
            code.as_ref().map(|code| code.clone().unbind()),
        ));
        let watch = paths::Watch::start(py, code.as_ref(), before);
        let mut landed = false;
        let watched = loaded.watch(&READERS, || {
            let (called, inside) = interrupt::calling(py, || {
                std::panic::catch_unwind(AssertUnwindSafe(|| {
                    purba_kit::tester(py, || {
                        test.call(&inputs.args, Some(&inputs.kwargs))
                            .and_then(|value| awaited(test.py(), value))
                    })
                }))
            });
            landed = inside;
            Ok(called)
        });
        let path = watch.finish(py);
        recorder.set(warning::Stage::Undo);
        thread::settle(py);
        landed |= self.undo(stocks);
        let own = filters::own();
        let warned = said(self.folders, &recorder.take());
        let Watched {
            result,
            mark,
            readings,
            form,
            raised,
            swallowed,
            missed,
            pieces,
            ended,
        } = watched;
        let result = match result {
            Ok(Ok(called)) => called.map(drop),
            Ok(Err(payload)) => {
                return (Err(caught(payload.as_ref())), landed);
            }
            Err(err) => Err(err),
        };
        let (called, with) = gave(py, self.folders, result, &raised, ended.as_ref(), &test);
        let Readings {
            in_order,
            shown,
            alone,
            refused,
            replay,
        } = readings;
        let expectations = expectations(in_order, shown, alone, replay, |index| {
            tested.text(index).to_owned()
        });
        let owned = |faults: Vec<(&'static str, String)>| {
            faults
                .into_iter()
                .map(|(check, words)| (check.to_owned(), words))
                .collect()
        };
        let mut form = form;
        if let Some(line) = own {
            form.push((
                "hook-replaced",
                format!(
                    "line {line} replaced the warning filters, and a test keeps the filters \
                     that the run began with"
                ),
            ));
        }
        let facts = Facts {
            form: owned(inputs.suppressed.into_iter().chain(form).collect()),
            called,
            with,
            mark: mark.map(|(assert, held)| (assert.to_owned(), held)),
            path,
            swallowed,
            tries: tested.tries().to_vec(),
            refused,
            expectations,
            missed,
            stated: tested.states_expectation(),
            pieces,
            loaded: self.warned_as_it_loaded.clone(),
            warned,
        };
        (Ok(Some(facts)), landed)
    }

    /// The inputs of `test` and its stocks, which fixtures builds in an
    /// interrupt window, as its case `named` gives them when it has one, or
    /// what `call` gives in their place: `None` when the first interrupt landed
    /// since `window` opened, the project error of an input that fixtures
    /// refused or of a fixture that raised, or the facts of a test that a stock
    /// of `blocked` blocks. In their place, it undoes each stock that fixtures
    /// built before it stopped.
    fn build(
        &self,
        window: &Window,
        test: &Bound<'py, PyAny>,
        named: Option<&str>,
        blocked: &[Changed],
        suppressed: &[String],
    ) -> ControlFlow<Given, (purba_fixtures::Inputs<'py>, purba_fixtures::Stocks)> {
        let case = match self.case(named) {
            Ok(case) => case,
            Err(error) => return ControlFlow::Break((Err(error), window.interrupt.kept())),
        };
        let undoing = self.undoing();
        let suppressed: Vec<&str> = suppressed.iter().map(String::as_str).collect();
        let ((built, stocks), _) = interrupt::calling(self.py, || {
            let case = case.as_ref().map(|(name, object)| (*name, object));
            purba_fixtures::inputs(test, case, blocked, &suppressed, &undoing)
        });
        let given = if window.interrupt.kept() {
            (Ok(None), true)
        } else {
            match built {
                Ok(inputs) => return ControlFlow::Continue((inputs, stocks)),
                Err(purba_fixtures::Unbuilt::Refused(words)) => (Err(Error::project(words)), false),
                Err(purba_fixtures::Unbuilt::Raised(words, frame)) => {
                    (Err(Error::project(words).raised_in(frame)), false)
                }
                Err(purba_fixtures::Unbuilt::Blocked(words)) => {
                    let facts = Facts {
                        called: Called::Blocked(words),
                        ..Facts::default()
                    };
                    (Ok(Some(facts)), false)
                }
            }
        };
        self.undo(stocks);
        ControlFlow::Break(given)
    }

    /// Undoes `stocks` in an interrupt window, so that the first interrupt
    /// stops the method that it lands in alone. Keeps what the undo gives for
    /// [`Worker::undone`], and says whether the first interrupt landed in it.
    fn undo(&self, stocks: purba_fixtures::Stocks) -> bool {
        let undoing = self.undoing();
        let (undone, landed) = interrupt::calling(self.py, || stocks.undo(self.py, true, &undoing));
        let mut kept = self.undone.borrow_mut();
        kept.errors.extend(undone.errors);
        kept.changed.extend(undone.changed);
        landed
    }

    /// What fixtures reads from this process: each file from the root, the
    /// line of the frame that a raise came from, and whether purba's signal
    /// handler kept the first interrupt.
    fn undoing(&self) -> purba_fixtures::Undoing<'py> {
        let (py, folders) = (self.py, self.folders);
        purba_fixtures::Undoing {
            shown: Box::new(move |file: &str| whence::from_root(folders, file)),
            frame: Box::new(move |err: &PyErr| whence::of(py, folders, err, None)),
            kept: Box::new(interrupt::kept_now),
        }
    }

    /// What the undo of the test's stocks gave, once.
    fn undone(&self) -> purba_fixtures::Undone {
        std::mem::take(&mut self.undone.borrow_mut())
    }

    /// Runs `function` of the module that `load` loaded again, with the
    /// inputs of its case `named` when it has one, as a replay that reads only
    /// the expectation at `index`. It builds the stocks again, and `REPLAYS`
    /// keeps them. At that expectation, `REPLAYS` undoes them, sends the
    /// verdict and ends the process. It returns when the call returned before
    /// it reached that expectation, or when the first interrupt landed as the
    /// inputs built.
    ///
    /// # Errors
    ///
    /// The module did not load, or has no `function`, or binds no `named`. Or
    /// the build of the inputs stopped, and the error is the one that
    /// [`Worker::build`] gives.
    fn replay(&self, function: &str, named: Option<&str>, index: usize) -> Result<(), Error> {
        let py = self.py;
        let loaded = self.module()?;
        let test = loaded
            .module()
            .getattr(function)
            .map_err(|err| error(&err))?;
        let case = self.case(named)?;
        let undoing = self.undoing();
        let (built, landed) = interrupt::calling(py, || {
            let case = case.as_ref().map(|(name, object)| (*name, object));
            // The case that a replay repeats ran with each fault that a
            // suppression let through, so the replay lets each through too.
            let (built, stocks) =
                purba_fixtures::inputs(&test, case, &[], &purba_fixtures::SUPPRESSIBLE, &undoing);
            REPLAYS.keep(stocks, self.folders);
            built.map(|inputs| {
                loaded.replay(&REPLAYS, index, || {
                    purba_kit::tester(py, || {
                        test.call(&inputs.args, Some(&inputs.kwargs))
                            .and_then(|value| awaited(test.py(), value))
                    })
                })
            })
        });
        match built {
            Ok(_) => Ok(()),
            Err(_) if landed => Ok(()),
            Err(purba_fixtures::Unbuilt::Raised(words, frame)) => {
                Err(Error::project(words).raised_in(frame))
            }
            // A replay gives fixtures no blocked stock, so no `Blocked` comes back.
            Err(
                purba_fixtures::Unbuilt::Refused(words) | purba_fixtures::Unbuilt::Blocked(words),
            ) => Err(Error::project(words)),
        }
    }
}

/// The words of each distinct warning of `warned` in turn, beside the line it
/// sorts at: what led to it, then what `CPython` shows of it, its file named
/// from the root of `folders`. The build sorts first, the call with no line of
/// the test after each line, and the undo last.
fn said(folders: &whence::Folders, warned: &[warning::Warned]) -> Vec<(usize, String)> {
    let mut said: Vec<(usize, String)> = Vec::new();
    for warning in warned {
        let (line, led) = match warning.at {
            warning::At::Load => (0, "importing the file gave".to_owned()),
            warning::At::Build => (0, "the build of its inputs gave".to_owned()),
            warning::At::Line(line) => (line, format!("line {line} gave")),
            warning::At::Call => (usize::MAX - 1, "the call of the test gave".to_owned()),
            warning::At::Undo => (usize::MAX, "the undo of its stocks gave".to_owned()),
        };
        let words = format!(
            "{led} {}: {} ({}:{})",
            warning.category,
            warning.message,
            whence::from_root(folders, &warning.file),
            warning.line
        );
        if !said.iter().any(|(_, held)| *held == words) {
            said.push((line, words));
        }
    }
    said
}

/// What the call of `test` gave as its `result`, and the text of the `with`
/// whose entry or cleanup raised what it raised, when one of `raised` did. The
/// raise of a piece that failed, `ended`, ends the call as a return would, since
/// the words of the piece are among the lines that missed.
fn gave(
    py: Python<'_>,
    folders: &whence::Folders,
    result: PyResult<()>,
    raised: &[(Py<PyAny>, String)],
    ended: Option<&Py<PyAny>>,
    test: &Bound<'_, PyAny>,
) -> (Called, Option<String>) {
    let err = match result {
        Err(err) if !ended.is_some_and(|ended| ended.bind(py).is(err.value(py))) => err,
        _ => return (Called::Returned, None),
    };
    let err = &err;
    let value = err.value(py);
    let told = purba_kit::told(err);
    let with = raised
        .iter()
        .find(|(exception, _)| exception.bind(py).is(value))
        .map(|(_, text)| format!("{text} {}", told.text));
    let called = Called::Raised {
        exception: told.text,
        notes: told.notes,
        whence: whence::of(py, folders, err, Some(test)),
        assertion: err.is_instance_of::<PyAssertionError>(py),
    };
    (called, with)
}

/// One record of each expectation that the readings name, with the text that
/// `text` gives for its index: first each read in order, in the order read,
/// then each other that a reader read alone or that a replay must read alone.
fn expectations(
    in_order: Vec<(usize, bool)>,
    shown: Vec<(usize, Shown)>,
    alone: Vec<(usize, Verdict)>,
    replay: Vec<usize>,
    text: impl Fn(usize) -> String,
) -> Vec<Expectation> {
    let mut records = Vec::new();
    for (index, held) in in_order {
        record(&mut records, index, &text).in_order = Some(held);
    }
    for (index, shown) in shown {
        record(&mut records, index, &text).shown = Some(shown);
    }
    for (index, verdict) in alone {
        record(&mut records, index, &text).alone = Some(verdict);
    }
    for index in replay {
        record(&mut records, index, &text).replay = true;
    }
    records
}

/// The record of the expectation at `index`, which joins `records` with the
/// text that `text` gives when no record has `index`.
fn record<'r>(
    records: &'r mut Vec<Expectation>,
    index: usize,
    text: &impl Fn(usize) -> String,
) -> &'r mut Expectation {
    let at = records
        .iter()
        .position(|record| record.index == index)
        .unwrap_or_else(|| {
            records.push(Expectation {
                index,
                text: text(index),
                in_order: None,
                shown: None,
                alone: None,
                replay: false,
            });
            records.len() - 1
        });
    &mut records[at]
}

#[cfg(test)]
mod tests {
    use std::sync::PoisonError;

    use purba_assertion::{Alone, Ends, Readers, Verdict};
    use pyo3::Python;

    use super::{Held, READERS, STARTED, grew, read};
    use crate::descriptors::Descriptor;
    use crate::mappings::Mapping;

    #[test]
    fn the_process_that_forks_a_reader_gets_the_verdict_that_the_reader_ends_with() {
        Python::initialize();
        let alone = Python::attach(|py| match read(py, 1..2) {
            Alone::Reader(_) => READERS.end(Verdict::Fails),
            alone => alone,
        });
        assert_eq!(
            alone,
            Alone::Read(vec![(1, Verdict::Fails)], None),
            "the process that forked the reader gets the reader's verdict"
        );
    }

    #[test]
    fn a_case_that_holds_what_it_did_not_hold_as_it_started_forks_no_reader() {
        Python::initialize();
        // Each process holds descriptors, so it holds more than none.
        *STARTED.lock().unwrap_or_else(PoisonError::into_inner) = Held {
            descriptors: Some(Vec::new()),
            mappings: Some(Vec::new()),
        };
        let alone = Python::attach(|py| match READERS.alone(py, 1..3) {
            Alone::Reader(_) => READERS.end(Verdict::Raises),
            alone => alone,
        });
        assert_eq!(
            alone,
            Alone::Replay,
            "each later expectation is left to a replay, and no reader is forked"
        );
    }

    /// Whether `now` holds an item that `before` lacks, where both lists read.
    fn new<T: PartialEq>(before: &[T], now: &[T]) -> bool {
        grew(Some(before), Some(now))
    }

    #[test]
    fn a_list_that_did_not_read_counts_as_one_that_holds_a_new_item() {
        let read = || Held {
            descriptors: Some(Vec::new()),
            mappings: Some(Vec::new()),
        };
        let no_descriptors = || Held {
            descriptors: None,
            ..read()
        };
        let no_mappings = || Held {
            mappings: None,
            ..read()
        };
        assert!(
            no_descriptors().grew(&read()),
            "a first list of descriptors that did not read counts as one that holds a new one"
        );
        assert!(
            read().grew(&no_descriptors()),
            "a later list of descriptors that did not read counts as one that holds a new one"
        );
        assert!(
            no_mappings().grew(&read()),
            "a first list of mappings that did not read counts as one that holds a new one"
        );
        assert!(
            read().grew(&no_mappings()),
            "a later list of mappings that did not read counts as one that holds a new one"
        );
        assert!(
            !read().grew(&read()),
            "lists that read and hold the same items hold no new one"
        );
    }

    #[test]
    fn a_descriptor_that_the_first_list_lacks_was_opened() {
        let before: [Descriptor; 1] = [(3, 1, 10)];
        assert!(
            new(&before, &[(3, 1, 10), (4, 1, 11)]),
            "descriptor 4 is new"
        );
        assert!(
            new(&before, &[(3, 1, 10), (5, 1, 10)]),
            "descriptor 5 opens the same file again, with an offset of its own"
        );
        assert!(
            new(&before, &[(3, 1, 12)]),
            "descriptor 3 now reaches another file, so it was opened again"
        );
        assert!(
            new(&before, &[(3, 2, 10)]),
            "descriptor 3 now reaches a file on another device, so it was opened again"
        );
        assert!(
            new(&[(3, 1, 10), (4, 1, 11)], &[(5, 1, 12)]),
            "descriptor 5 is new, though the later list is shorter"
        );
        assert!(
            !new(&before, &[(3, 1, 10)]),
            "the same list holds nothing new"
        );
        assert!(!new(&before, &[]), "a closed descriptor is nothing new");
    }

    #[test]
    fn a_mapping_that_the_first_list_lacks_was_made() {
        let first: [Mapping; 1] = [(0x1000, 0x2000, 1, 7)];
        assert!(
            new(&first, &[(0x1000, 0x3000, 1, 7)]),
            "a mapping that grew counts"
        );
        let two: [Mapping; 2] = [(0x1000, 0x2000, 1, 7), (0x5000, 0x6000, 1, 8)];
        assert!(
            !new(&two, &[(0x5000, 0x6000, 1, 8)]),
            "a list that lost one mapping and kept another holds no new mapping"
        );
    }
}
