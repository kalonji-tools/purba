//! The code of each forked process: the zygote, a test's process, and each
//! process that reads one expectation alone. `Worker` runs the steps of a test
//! in them. purba's side of the zygote is in `run.rs`.

use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::fs::File;
use std::iter;
use std::ops::{ControlFlow, Range};
use std::os::fd::OwnedFd;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

mod around;
pub mod directory;
mod seeds;
pub mod stock;
pub mod task;

use pyo3::exceptions::{PyAssertionError, PyKeyboardInterrupt};
use pyo3::types::{PyAnyMethods, PyDict, PyTuple};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python};

use purba_assertion::{
    Alone, Ends, Loaded, Readers, Readings, Reads, Replaced, Stop, Unread, Verdict, Watched,
};
use purba_config::Seconds;
use purba_errors::{Shown, catch};
use purba_fixtures::shared::{Values, Want};
use purba_fixtures::{Changed, Held, Unbuilt};

use crate::facts::{Called, Expectation, Facts, Found, Line, Step};
use crate::frame::{Message, Share};
use crate::limit::{self, Past};
use crate::process::{
    self, Child, Forked, Role, Timed, flush, forget_load, fork, name_stops, pid, read_again,
    see_debuggers, stopped, take_back, waiting,
};
use crate::step::{Gives, Met};
use crate::watch::{self, Case, CaseStep, Watch};
use crate::{Error, Module, Purba, caught, error, interrupt, step, whence};
use directory::First;
use task::Calls;

/// What a zygote holds for each case that can run at once: the pipe of its frames, and the
/// file of what it writes. The messages of the zygote itself go to the first pipe.
struct Seats {
    frames: Vec<File>,
    held: Vec<process::Held>,
}

/// A process that the zygote forked for a case beside others, and that still runs.
struct Running {
    child: Child,
    seat: usize,
}

impl Running {
    /// Tells purba on `frames` that the process ended, with its `status`, or with `None` where
    /// another part of the program took that.
    fn ended(&self, status: Option<libc::c_int>, frames: &mut File) {
        // purba can take the clock late, and the guard must not signal the pid of
        // a process that ended.
        process::clock(Timed::Test, self.seat).end(self.child.pid());
        if status.is_none() {
            send(frames, &Message::Taken);
        }
        send_kept(frames);
        send(frames, &Message::Ended(status.unwrap_or(0)));
    }
}

/// How often, in milliseconds, a zygote looks whether one of its children ended, when no
/// signal says so: a fork hook of the module can take `SIGCHLD`.
const LOOK: libc::c_int = 50;

/// The zygote's arm of the fork that purba makes for `module`: it lives as the
/// zygote on `tests_in` and `frames_out`, the ends that it keeps, and ends the
/// process. `held` takes what each case writes.
pub fn zygote(
    purba: &Purba<'_>,
    module: &Module,
    load: bool,
    (tests_in, tests_out): (OwnedFd, OwnedFd),
    (frames_in, frames_out): (Vec<OwnedFd>, Vec<OwnedFd>),
    held: Vec<process::Held>,
) -> ! {
    drop((tests_out, frames_in));
    // The life of the child unwinds a panic before it reaches this frame, so
    // the error goes on a copy of the pipe.
    let spare = frames_out[0].try_clone().map(File::from);
    let payload = std::panic::catch_unwind(AssertUnwindSafe(|| {
        live_as_zygote(
            Worker::new(purba.py, purba.hook, &purba.folders, purba.seed),
            module,
            load,
            purba.limit,
            File::from(tests_in),
            Seats {
                frames: frames_out.into_iter().map(File::from).collect(),
                held,
            },
        );
    }))
    .err();
    if let (Ok(mut spare), Some(payload)) = (spare, payload) {
        let error = caught(payload.as_ref());
        drop(Message::Error(error).write(&mut spare));
    }
    exit(125)
}

/// The zygote's life, in the child of the fork, with `worker`. A process that the load forks
/// and that returns from the load ends with no frame, and runs no test.
fn live_as_zygote(
    mut worker: Worker<'_>,
    module: &Module,
    load: bool,
    limit: Seconds,
    tests: File,
    mut seats: Seats,
) -> ! {
    let py = worker.py;
    READERS.let_go();
    let frames = &mut seats.frames[0];
    call_atexit(py, "_clear");
    // A Python that refuses the handler dies at the ask, so its case has no undo.
    drop(limit::arm(py));
    see_debuggers(py);
    crate::proto_hold(py, "zygote");
    // Python can keep a descriptor of `/dev/urandom` as it imports `random`:
    // https://github.com/python/cpython/blob/v3.14.4/Python/bootstrap_hash.c#L329-L354
    // So this comes before the watch lists what the zygote holds. An error comes
    // again in the load of the module, which hands it on.
    drop(worker.seed_load(module));
    if load {
        watch::start();
        limit::start(py, Timed::Load, limit);
        let own = pid();
        let result = catch("execution", || {
            worker.load(module, || send(frames, &Message::Starts))
        });
        if pid() != own {
            exit(0);
        }
        limit::end();
        let failed = result.is_err();
        send(
            frames,
            &result.map_or_else(Message::Error, |()| Message::Loaded),
        );
        send_lines(&worker, frames);
        send_kept(frames);
        if failed {
            send(frames, &Message::Ready);
            end(py, limit);
        }
        // When Python cannot list the threads, a fork cannot stand for this process.
        // Nor can one stand for the parent of a process that the load left alive.
        if watch::shares(py).unwrap_or(true) || worker.watch.load_left_a_process() {
            send(frames, &Message::Reloads);
            end(py, limit);
        }
    }
    crate::proto_hold(py, "after");
    // Each case of an async test then forks with `asyncio` imported. An error comes again
    // in the first call of a case, which hands it on.
    if worker.loaded.as_ref().is_some_and(Loaded::has_async) {
        drop(task::prepare(py));
    }
    // A process that a later test's process leaves before its own mark is not the load's.
    // Its limit still differs from that of purba, so purba clears it.
    watch::mark(false);
    send(frames, &Message::Ready);
    let children = Children {
        module,
        loads: !load,
        limit,
    };
    forks_each(worker, &children, tests, seats)
}

/// Forks a process for each test and each replay that purba asks for on `tests`. It waits for
/// one that runs alone, and while others run it takes the next ask. Ends the zygote once purba
/// asks for nothing further.
fn forks_each(
    mut worker: Worker<'_>,
    children: &Children<'_>,
    mut tests: File,
    mut seats: Seats,
) -> ! {
    let py = worker.py;
    let wake = process::wake().unwrap_or(&NO_WAKE);
    let mut running: Vec<Running> = Vec::new();
    let mut asks = true;
    loop {
        running.retain(|one| {
            let status = one.child.now();
            let runs = matches!(status, Ok(None));
            if !runs {
                one.ended(status.ok().flatten(), &mut seats.frames[one.seat]);
            }
            runs
        });
        if !asks && running.is_empty() {
            process::forks_for(0, &seats.held[0]);
            end(py, children.limit);
        }
        let look = if running.is_empty() { -1 } else { LOOK };
        let asked = waiting(py, || wake.wait([asks.then_some(&tests)], look));
        if asked.is_empty() {
            continue;
        }
        let Ok(Some(Ok(message))) = waiting(py, || Message::read(&mut tests)) else {
            asks = false;
            continue;
        };
        // The process of a test that waited for it died before it read this.
        if matches!(message, Message::Walked | Message::Shares(_)) {
            continue;
        }
        if let Message::Plans(cases) = &message {
            let alone = cases
                .iter()
                .map(|(function, case)| worker.takes_a_stock(function, case.as_deref()))
                .collect();
            send(&mut seats.frames[0], &Message::Alone(alone));
            continue;
        }
        let Some(request) = Request::of(message) else {
            asks = false;
            continue;
        };
        let seat = request.seat.unwrap_or(0);
        let frames = &mut seats.frames[seat];
        // purba can ask just before the first interrupt reaches it.
        if stopped() != 0 && !interrupt::met() {
            send_kept(frames);
            send(frames, &Message::Unreached);
            continue;
        }
        process::forks_for(seat, &seats.held[seat]);
        let role = match request.way {
            Way::Test => Role::Test,
            Way::Replay(..) => Role::Replay,
        };
        match fork(py, role, || send(frames, &Message::Forking)) {
            Ok(Forked::Child) => {
                let own = seats.frames.swap_remove(seat);
                drop(seats);
                let tests = request.seat.is_none().then_some(tests);
                live_as_child(py, &mut worker, children, &request, (tests, own))
            }
            Ok(Forked::Parent(child)) => {
                let first = children.first(request.limit);
                limit::start_forked(py, Timed::Test, child.pid(), first);
                let one = Running { child, seat };
                if request.seat.is_some() {
                    running.push(one);
                } else {
                    // Its process reads what purba answers on `tests`.
                    let status = waiting(py, || one.child.wait());
                    one.ended(status, frames);
                }
            }
            Err(error) => {
                let refusal = match request.way {
                    Way::Replay(..) => Message::Refused(format!("{CANNOT_READ}: {error}")),
                    Way::Test => {
                        Message::Error(Error::project(format!("purba cannot fork: {error}")))
                    }
                };
                send(frames, &refusal);
                send(frames, &Message::Ended(0));
            }
        }
    }
}

/// The wake of a zygote that the operating system gives no pipe. It looks each [`LOOK`].
static NO_WAKE: process::Wake = process::Wake::none();

/// What the zygote asks of a child: to run a test, or to replay it and read
/// the expectation at an index, alone or after each one before it.
#[derive(Clone, Copy)]
enum Way {
    Test,
    Replay(usize, Reads),
}

/// What a message of purba asks of a child.
struct Request {
    function: String,
    /// The name of the test's case, when it has one.
    named: Option<String>,
    way: Way,
    blocked: Vec<Changed>,
    suppressed: Vec<String>,
    directory: OsString,
    limit: Seconds,
    /// The line of each stop of the case, or no text for a replay.
    stop_line: String,
    seat: Option<usize>,
}

impl Request {
    /// What `message` asks, or `None` when it asks for no child.
    fn of(message: Message) -> Option<Self> {
        match message {
            Message::Test {
                function,
                case,
                blocked,
                suppressed,
                directory,
                limit,
                stop_line,
                seat,
            } => Some(Self {
                function,
                named: case,
                way: Way::Test,
                blocked,
                suppressed,
                directory,
                limit: Seconds::new(limit),
                stop_line,
                seat,
            }),
            Message::Replay {
                function,
                case,
                index,
                reads,
                met,
                directory,
                limit,
                seat,
            } => {
                if met {
                    interrupt::meet();
                }
                Some(Self {
                    function,
                    named: case,
                    way: Way::Replay(index, reads),
                    blocked: Vec::new(),
                    // The case that a replay repeats ran with each fault that a
                    // suppression let through, so the replay lets each through too.
                    suppressed: purba_fixtures::SUPPRESSIBLE.map(str::to_owned).to_vec(),
                    directory,
                    limit: Seconds::new(limit),
                    stop_line: String::new(),
                    seat,
                })
            }
            _ => None,
        }
    }
}

/// What each child of a zygote starts from: the module, and whether the child
/// loads it. A child loads it when the zygote loaded nothing, since the first
/// zygote's load left a thread or a process alive, a file descriptor or a shared
/// mapping.
struct Children<'m> {
    module: &'m Module,
    loads: bool,
    /// The time limit of that load.
    limit: Seconds,
}

impl Children<'_> {
    /// The limit that a child starts with, whose test has `limit`.
    const fn first(&self, limit: Seconds) -> Seconds {
        if self.loads { self.limit } else { limit }
    }
}

/// What a message asks of a child: the test's function, the name of its case,
/// the stocks that block it, and the checks that its suppressions reach.
type Asked<'a> = (&'a str, Option<&'a str>, &'a [Changed], &'a [String]);

/// The life of a child of the zygote: a test's process, or a replay, as the `way` of its
/// request says. Each child says that it started, loads the module when `children` says
/// so, and sends what it found. A process that the load or the test forks, and that returns
/// from it, ends with no frame.
///
/// A test's process runs the test `function`, as its case `named` gives its
/// inputs when it has one, and which a stock of `blocked` can block. `directory`
/// is the temporary directory of the child, from the first input on. Fixtures
/// lets through each fault of a check of `suppressed`. The test's process ends
/// each process that the case left alive, and sends their line. It sends each
/// thing that its step met: its facts, each line and each changed or unchecked
/// stock of the undo of its stocks, its own error, a panic that the hook noted,
/// and whether the first interrupt landed in the step. It decides nothing from
/// them. It then joins its threads, runs its `atexit` functions, and sends the
/// line of each thread that raised.
///
/// A replay does the same, and reads only the expectation at its index, alone or
/// after each one before it. In place of the facts, it sends what they say of that
/// expectation. It writes nothing to stdout or stderr, and sends no error of a
/// thread, since the case did both once.
///
/// A child that runs alone reads what purba answers on `tests`.
fn live_as_child(
    py: Python<'_>,
    worker: &mut Worker<'_>,
    children: &Children<'_>,
    request: &Request,
    (mut tests, mut frames): (Option<File>, File),
) -> ! {
    let Request {
        function,
        named,
        way,
        blocked,
        suppressed,
        directory,
        limit,
        stop_line,
        ..
    } = request;
    let (way, named, limit) = (*way, named.as_deref(), *limit);
    name_stops(stop_line);
    let directory = Path::new(directory);
    let own = pid();
    limit::start(py, Timed::Test, children.first(limit));
    send(&mut frames, &Message::Forked);
    if let Way::Replay(..) = way {
        read_again();
        purba_kit::no_debugger(py);
        READERS.hold(own, &frames, None);
    } else {
        READERS.hold(own, &frames, Some(directory));
    }
    around::hold(own, &frames);
    watch::start();
    call_atexit(py, "_clear");
    let mut facts = None;
    let mut met = Met {
        panic: None,
        interrupted: false,
    };
    let result = catch("execution", || {
        if children.loads {
            let loaded = worker.load(children.module, || ());
            if pid() != own {
                exit(0);
            }
            // A load that something stopped shows its text, and gives no error here.
            if loaded.is_ok() && !interrupt::came(py) {
                forget_load(py);
            }
            // purba charges no case with a file that a load changed, so it walks now.
            send(&mut frames, &Message::Loaded);
            wait_for_walk(py, tests.as_mut());
            limit::start(py, Timed::Test, limit);
            loaded?;
            // The load in the first zygote already handed on the errors of these
            // threads.
            drop(worker.watch.lines());
        }
        // The test can fork a process, which must not keep the pipe. So the worker lets go of
        // it once purba gave the shared stocks, before the first input.
        worker.tests.set(tests);
        // An interrupt can land before this: in the zygote as it forks, or in a debugger
        // that follows the fork, which runs Python here.
        if interrupt::came(py) {
            met.interrupted = true;
            return Ok(());
        }
        directory::point(py, directory).map_err(|err| error(&err))?;
        seeds::case(
            py,
            worker.seed,
            children.module.path.as_path(),
            function,
            named,
        )
        .map_err(|err| error(&err))?;
        if let Way::Replay(..) = way {
            // The load can start a debugger of its own.
            purba_kit::no_debugger(py);
        }
        let own;
        (facts, own, met) = worker.gather((function, named, blocked, suppressed), way);
        own
    });
    if pid() != own {
        exit(0);
    }
    let tasks = worker.watch.tasks();
    let left = worker.watch.children();
    if let Some(facts) = facts {
        send(
            &mut frames,
            &match way {
                Way::Test => Message::Facts(Box::new(facts)),
                Way::Replay(index, _) => Message::Found(Found::of(facts, index)),
            },
        );
    }
    send_undone(&mut frames, worker.undone());
    for line in tasks.into_iter().chain(left) {
        send(&mut frames, &Message::Beside(line));
    }
    send_met(&mut frames, result, met, way);
    let unlisted = worker.watch.join();
    limit::exiting(|| call_atexit(py, "_run_exitfuncs"));
    if matches!(way, Way::Test) {
        if let Some(line) = unlisted {
            send(&mut frames, &Message::Beside(line));
        }
        send_lines(worker, &mut frames);
        if let Some(line) = worker.watch.ignored() {
            send(&mut frames, &Message::Beside(line));
        }
    }
    flush(py);
    exit(0)
}

/// Waits until purba says on `tests` that it walked the tree. The clock of this process
/// stands still meanwhile.
fn wait_for_walk(py: Python<'_>, tests: Option<&mut File>) {
    drop(limit::still(|| waiting(py, || tests.map(Message::read))));
}

/// The fixture whose code runs as fixtures calls `name`: the stock of a method, such as
/// `Users` for `Users.open`, or else `name`. An object that has no name gives its text,
/// which can hold a dot too.
fn fixture_of(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((stock, method)) if purba_kit::is_method(method) => stock,
        _ => name,
    }
}

/// Writes what the step of a child met: its own error, a panic that the hook noted, and for
/// a test whether the first interrupt landed in it. An interrupt that the test's own signal
/// handler took landed too when it left an expectation that no process read alone.
fn send_met(frames: &mut File, result: Result<(), Error>, met: Met, way: Way) {
    if let Err(error) = result {
        send(frames, &Message::Error(error));
    }
    if let Some(noted) = met.panic {
        let panicked = crate::internal(noted.caught_by("execution"));
        send(frames, &Message::Error(panicked));
    }
    let landed = met.interrupted || READERS.cut.load(Ordering::SeqCst);
    if matches!(way, Way::Test) && landed {
        send(frames, &Message::Interrupted);
    }
}

/// Writes the first interrupt that reached the run, if one did. purba can be the one process
/// that it did not reach.
fn send_kept(frames: &mut File) {
    let signum = stopped();
    if signum != 0 {
        send(frames, &Message::Kept(signum));
    }
}

/// Writes what an undo gave: a line for each project error, and each stock that
/// it left changed or unchecked. Each line ends the replays, since a replay
/// would open a stock that the undo did not put back.
fn send_undone(frames: &mut File, undone: purba_fixtures::Undone) {
    for (check, words, rows) in undone.errors {
        let line = Line {
            check: check.map(str::to_owned),
            words,
            rows,
            charges: Step::Test,
            ends_replays: true,
        };
        send(frames, &Message::Beside(line));
    }
    for changed in undone.changed {
        send(frames, &Message::Changed(changed));
    }
}

/// Writes each line beside the outcome that the watch found.
fn send_lines(worker: &Worker<'_>, frames: &mut File) {
    for line in worker.watch.lines() {
        send(frames, &Message::Beside(line));
    }
}

/// Writes `message`. The pipe refuses it once purba died. The process then goes on, so
/// that its undo and its `atexit` functions still run, and the guard ends it. The process
/// waits while purba reads nothing, so its clock stands still.
fn send(frames: &mut File, message: &Message) {
    limit::still(|| drop(message.write(frames)));
}

/// Calls `function` of the module `atexit`. Its error has no test to charge.
fn call_atexit(py: Python<'_>, function: &str) {
    drop(
        py.import("atexit")
            .and_then(|atexit| atexit.getattr(function))
            .and_then(|call| purba_kit::tester(py, || call.call0())),
    );
}

/// Ends the zygote: ends each process that its load left alive, runs each
/// `atexit` function that its load registered, and writes what Python buffered.
/// `multiprocessing` registers one that waits for its processes. It has the time `limit`.
fn end(py: Python<'_>, limit: Seconds) -> ! {
    process::forks_no_more();
    limit::start(py, Timed::End, limit);
    drop(watch::end_children(py));
    limit::exiting(|| call_atexit(py, "_run_exitfuncs"));
    flush(py);
    exit(0)
}

/// Ends the process now, with no `atexit` function and no wait for threads.
fn exit(code: libc::c_int) -> ! {
    limit::end();
    // SAFETY: `_exit` takes any code, and ends the process.
    unsafe { libc::_exit(code) }
}

/// The readers of a case: a process that the case's process forks for each
/// expectation after the first, before any reading, to read that expectation
/// alone. A reader ends with its verdict as its exit code, or with [`SENT`]. Each
/// simple statement of the test before the first expectation also asks here what
/// the case replaced, and the watch hears here of the first expectation.
struct Forks {
    frames: Mutex<Option<(libc::pid_t, File)>>,
    /// The temporary directory of the case, and the pid of the case's process.
    directory: Mutex<Option<(libc::pid_t, PathBuf)>>,
    /// The expectation whose reader changed that directory so that purba could not
    /// put it back, and the words that follow its text.
    not_back: Mutex<Option<(usize, String)>>,
    /// The expectation whose reader ran past the time limit, and what the limit did.
    past: Mutex<Option<(usize, Past)>>,
    /// Whether an interrupt left an expectation that no process read alone.
    cut: AtomicBool,
}

static READERS: Forks = Forks {
    frames: Mutex::new(None),
    directory: Mutex::new(None),
    not_back: Mutex::new(None),
    past: Mutex::new(None),
    cut: AtomicBool::new(false),
};

impl Forks {
    /// Holds a copy of the pipe of frames of the process `pid` of a test or of a replay,
    /// and the temporary `directory` of a test.
    fn hold(&self, pid: libc::pid_t, frames: &File, directory: Option<&Path>) {
        *self
            .directory
            .lock()
            .unwrap_or_else(PoisonError::into_inner) =
            directory.map(|directory| (pid, directory.to_path_buf()));
        if let Ok(copy) = frames.try_clone() {
            *self.frames.lock().unwrap_or_else(PoisonError::into_inner) = Some((pid, copy));
        }
    }

    /// Lets go of what the case held whose test runs this purba.
    fn let_go(&self) {
        *self.frames.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// Takes the fault of a put-back that failed, if any. `text` gives the text of the
    /// expectation at an index.
    fn not_back<'t>(&self, text: impl Fn(usize) -> &'t str) -> Vec<(&'static str, String)> {
        let taken = self
            .not_back
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        taken
            .map(|(index, words)| {
                let words = format!("{} {words}", text(index));
                ("temporary-directory-changed-in-reading", words)
            })
            .into_iter()
            .collect()
    }

    /// Tells purba what the time limit did to a reader, if anything. `text` gives the text
    /// of the expectation at an index.
    fn tell_past<'t>(&self, text: impl Fn(usize) -> &'t str) {
        let taken = self
            .past
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some((index, past)) = taken {
            let row = format!("as purba read {} alone", text(index));
            self.tell(pid(), &Message::Past(past.under(&row)));
        }
    }

    /// Whether a reader ran past the time limit.
    fn is_past(&self) -> bool {
        let past = self.past.lock().unwrap_or_else(PoisonError::into_inner);
        past.is_some()
    }

    /// Sends `message` to purba. `case` is the pid of the test's process. A process that
    /// the test forks sends nothing.
    fn tell(&self, case: libc::pid_t, message: &Message) {
        let mut held = self.frames.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, frames)) = held.as_mut().filter(|(pid, _)| *pid == case) {
            send(frames, message);
        }
    }
}

/// Tells purba that the case of this process calls a debugger, also from a process that the
/// test forked. Says whether a case runs here.
pub fn stops() -> bool {
    let held = &mut *READERS
        .frames
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    held.as_mut()
        .map(|(_, frames)| send(frames, &Message::Stops))
        .is_some()
}

const HOLDS: libc::c_int = 0;
const FAILS: libc::c_int = 1;
const RAISES: libc::c_int = 2;
const REFUSED: libc::c_int = 3;
/// The reader sent the error that takes the place of the outcome of its case.
const SENT: libc::c_int = 4;

/// The refusal of a fork of a reader or of a replay, before the operating
/// system's error.
const CANNOT_READ: &str = "purba cannot fork to read an expectation alone";

impl Ends for Forks {
    fn end(&self, verdict: Verdict) -> ! {
        if around::sent() {
            exit(SENT);
        }
        exit(match verdict {
            Verdict::Holds => HOLDS,
            Verdict::Fails => FAILS,
            Verdict::Raises => RAISES,
            Verdict::Refused => REFUSED,
        })
    }

    fn passed(&self, py: Python<'_>, line: usize) -> PyResult<Option<String>> {
        watch::passed(py, line)
    }

    fn before(&self, py: Python<'_>, text: &str) -> PyResult<()> {
        around::before(py, text)
    }

    fn after(&self, py: Python<'_>, text: &str) -> PyResult<()> {
        around::after(py, text)
    }

    fn awaits<'p>(&self, py: Python<'p>) -> PyResult<Option<Bound<'p, PyAny>>> {
        around::awaits(py)
    }
}

impl Readers for Forks {
    fn alone(&self, py: Python<'_>, later: Range<usize>) -> PyResult<Alone> {
        if watch::reached_expectation(py)? {
            return Ok(Alone::Replay);
        }
        if later.is_empty() {
            return Ok(Alone::Read(Vec::new(), None));
        }
        // A child can hold a file of the directory open, and a put-back removes each file.
        if !watch::living_children().is_empty() {
            return in_time(read(py, later, None));
        }
        let held = self
            .directory
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        // A process that the test forks shares the directory with the case, so it
        // puts nothing back.
        let own = held.as_ref().filter(|(case, _)| *case == pid());
        let Some(first) = own.and_then(|(_, directory)| First::copy(directory)) else {
            return Ok(Alone::Replay);
        };
        drop(held);
        in_time(read(py, later, Some(&first)))
    }

    fn replaced(&self, py: Python<'_>) -> Option<Replaced> {
        watch::replaced(py)
    }
}

/// `alone`, or the raise that stops the case, when a reader ran past the time limit.
fn in_time(alone: Alone) -> PyResult<Alone> {
    if READERS.is_past() {
        return Err(limit::raise());
    }
    Ok(alone)
}

/// Forks a reader for each expectation in `later`, one at a time, and waits
/// for each. After each, it puts the temporary directory back as `first` was, if any.
/// Gives [`Alone::Reader`] in a reader. In the process that forked them, it gives
/// the verdict of each, and why it forked no more: a refused fork, or a reader
/// that another wait took. After a first interrupt, a put-back that failed, or a fault
/// that a reader sent, it forks no more.
fn read(py: Python<'_>, later: Range<usize>, first: Option<&First>) -> Alone {
    let mut verdicts = Vec::new();
    for index in later {
        if stopped() != 0 {
            READERS.cut.store(true, Ordering::SeqCst);
            break;
        }
        if limit::asked() {
            break;
        }
        let reader = match fork(py, Role::Reader, || {}) {
            Ok(Forked::Child) => {
                // Python's hooks drop an interrupt that arrived during the fork,
                // and this process ignores each later one.
                if interrupt::first() != 0 {
                    exit(RAISES);
                }
                around::reads();
                limit::start_reader(py, pid());
                read_again();
                return Alone::Reader(index);
            }
            Ok(Forked::Parent(reader)) => {
                limit::start_reader(py, reader.pid());
                reader
            }
            Err(error) => {
                let refused = Stop::Refused(format!("{CANNOT_READ}: {error}"));
                return Alone::Read(verdicts, Some(refused));
            }
        };
        // The reader has a clock of its own.
        let status = limit::still(|| waiting(py, || reader.wait()));
        if let Some(past) = limit::taken(Timed::Reader, process::seat()) {
            *READERS.past.lock().unwrap_or_else(PoisonError::into_inner) = Some((index, past));
            break;
        }
        let back = first.map_or(Ok(()), First::put_back);
        let Some(status) = status else {
            return Alone::Read(verdicts, Some(Stop::Reaped(index)));
        };
        let verdict = verdict(status);
        verdicts.push((index, verdict));
        if libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == SENT {
            around::reader_sent();
            break;
        }
        // The interrupt can be why the reader raised. Then no process read this expectation
        // alone.
        if stopped() != 0 && matches!(verdict, Verdict::Raises) {
            READERS.cut.store(true, Ordering::SeqCst);
        }
        if let Err(words) = back {
            *READERS
                .not_back
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some((index, words));
            break;
        }
    }
    Alone::Read(verdicts, None)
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

/// Loads a module in a zygote, and runs a test in each child of the zygote.
///
/// It loads at most one module, the one of its process, and keeps it and its
/// path, or keeps only its path when its load failed. It keeps what the undo of
/// the test's stocks gave. It runs the load and each step of a case through
/// `watch`, which looks at what the step did.
struct Worker<'py> {
    py: Python<'py>,
    loaded: Option<Loaded<'py>>,
    path: Option<PathBuf>,
    folders: &'py whence::Folders,
    seed: u32,
    watch: Watch<'py>,
    undone: RefCell<purba_fixtures::Undone>,
    /// The pipe of purba's asks in the process of a case, until purba gave the shared stocks
    /// that the case takes.
    tests: Cell<Option<File>>,
}

/// What `call` gives: the facts of the case, or `None` when the first interrupt
/// landed before the call, or an error; and whether the first interrupt landed
/// in the step.
type Given = (Result<Option<Facts>, Error>, bool);

impl<'py> Worker<'py> {
    /// A worker that has loaded nothing. Its watch charges each thread through
    /// `hook`. It reads each module under the root of `folders`. `seed` is the
    /// seed of the run.
    const fn new(
        py: Python<'py>,
        hook: &'static Py<watch::Hook>,
        folders: &'py whence::Folders,
        seed: u32,
    ) -> Self {
        Self {
            py,
            loaded: None,
            path: None,
            folders,
            seed,
            watch: Watch::new(py, hook, folders),
            undone: RefCell::new(purba_fixtures::Undone {
                errors: Vec::new(),
                changed: Vec::new(),
            }),
            tests: Cell::new(None),
        }
    }

    /// Calls `function` of the module that `load` loaded, with the inputs of
    /// its case `named` when it has one, and gathers the
    /// facts of its case, when the call ran. Also gives the step's own error,
    /// and what the step met: a panic that the hook noted, and whether the
    /// first interrupt landed in the step. When it landed before the test's
    /// call, the call does not run. It decides nothing from them. A stock of
    /// `blocked` blocks the test. `suppressed` names each check of fixtures that
    /// a suppression of the test reaches. `way` says which expectations it reads.
    fn gather(&self, asked: Asked<'_>, way: Way) -> (Option<Facts>, Result<(), Error>, Met) {
        let (own, met) = self.watch.case(|case| self.call(case, asked, way));
        match own {
            Ok(facts) => (facts, Ok(()), met),
            Err(error) => (None, Err(error), met),
        }
    }

    /// Loads `module`, the one module of its process, and keeps it, or keeps no
    /// module when its load fails. It calls `starts` just before the module's
    /// package runs, or the module when it is in none. When the first interrupt
    /// landed in the load, it gives no project error, and keeps no module.
    ///
    /// # Errors
    ///
    /// A file hides a module, the load raised, or the watch refused the load. An
    /// internal error when the module caught a panic and the panic hook noted it. A
    /// later call names the module that did not load.
    fn load(&mut self, module: &Module, starts: impl FnOnce()) -> Result<(), Error> {
        let read = module.path.at(&self.folders.root);
        self.path = Some(read.clone());
        self.seed_load(module)?;
        let py = self.py;
        let (own, met) = self.watch.load(&read, module.lets, || {
            let shown = module.path.as_path();
            let (root, folders) = (&self.folders.root, &self.folders.pythonpath);
            let hidden = purba_assertion::hidden(py, &read, root, folders);
            if let Some(words) = hidden.map_err(|err| error(&err))? {
                return Err(Error::project(words));
            }
            purba_assertion::load_shown(py, &read, shown, &module.rewrite, folders, starts)
                .map_err(|err| unloaded(py, &err, self.folders))
        });
        take_back(py);
        self.loaded = match step::decide(own, met)? {
            Gives::Own(loaded) => loaded,
            Gives::Interrupted => None,
        };
        Ok(())
    }

    /// Seeds each generator for the load of `module`.
    ///
    /// # Errors
    ///
    /// Python has no `random` with the functions that purba replaces.
    fn seed_load(&self, module: &Module) -> Result<(), Error> {
        let path = module.path.as_path();
        let file = module.path.at(&self.folders.root);
        seeds::load(self.py, self.seed, path, &file).map_err(|err| error(&err))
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

    /// Whether the test `function`, as its case `named` gives its inputs, takes a stock. One
    /// that purba cannot plan counts as one that does, and its case then says why.
    fn takes_a_stock(&self, function: &str, named: Option<&str>) -> bool {
        let Ok(loaded) = self.module() else {
            return true;
        };
        let (Ok(test), Ok(case)) = (loaded.module().getattr(function), self.case(named)) else {
            return true;
        };
        let sync = (!loaded.test(function).is_async()).then_some(function);
        let case = case.as_ref().map(|(name, object)| (*name, object));
        purba_fixtures::takes_a_stock(&test, case, sync)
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

    /// The module that `load` loaded and its test `function`, or what the call
    /// gives without a call: the error of a test that it cannot find or call,
    /// or the facts of a skipped test. Also says whether the first interrupt
    /// landed since `case` began.
    fn find(
        &self,
        case: &Case<'_, 'py>,
        function: &str,
    ) -> ControlFlow<Given, (&Loaded<'py>, Bound<'py, PyAny>)> {
        let loaded = match self.module() {
            Ok(loaded) => loaded,
            Err(error) => return ControlFlow::Break((Err(error), case.interrupted())),
        };
        let test = match loaded.module().getattr(function) {
            Ok(test) => test,
            Err(err) => return ControlFlow::Break((Err(error(&err)), case.interrupted())),
        };
        if let Some(reason) = purba_kit::skipped(&test) {
            let facts = Facts {
                called: Called::Skipped(reason),
                ..Facts::default()
            };
            return ControlFlow::Break((Ok(Some(facts)), case.interrupted()));
        }
        // A call of an object that is not callable runs no code, and gives
        // CPython's own `TypeError`.
        if !test.is_callable()
            && let Err(err) = test.call0()
        {
            return ControlFlow::Break((Err(error(&err)), case.interrupted()));
        }
        ControlFlow::Continue((loaded, test))
    }

    /// Looks `function` up in the module that `load` loaded. A function whose
    /// attribute of the kit holds the reason of `skip_if` is never called, and
    /// its facts hold that reason. Builds the inputs of any other through
    /// fixtures, from the object that the module binds to `named` when the
    /// test has cases, and calls it with them, unless
    /// the first interrupt landed since `case` began. It runs each step through
    /// [`Case::around`]. An input that fixtures refused, and a fixture that raised,
    /// give a project error. A stock of `blocked` gives facts that hold the
    /// words that block the test. Each fault of fixtures that a check of
    /// `suppressed` names goes into the facts as a fault of the form. After
    /// the call, it writes the text of each raise and lets go of the raise. Then, or
    /// after a build that stopped, it undoes each stock that
    /// fixtures built. Also says whether the first interrupt landed before the call,
    /// in the call or in the undo after the call. The facts hold what the watch saw.
    /// Gives the facts of the case, or `None` when the first interrupt landed
    /// before the call. When a thread was alive at the first expectation, or
    /// Python could not list the threads, or the case held a file descriptor
    /// that it opened or a shared mapping that it made, the facts hold each
    /// later expectation for a replay.
    fn call(
        &self,
        case: &Case<'_, 'py>,
        (function, named, blocked, suppressed): Asked<'_>,
        way: Way,
    ) -> Given {
        let py = self.py;
        let (loaded, test) = match self.find(case, function) {
            ControlFlow::Continue(found) => found,
            ControlFlow::Break(given) => return given,
        };
        let tested = loaded.test(function);
        let step = CaseStep::Build {
            def: tested.def().unwrap_or_default(),
        };
        let sync = (!tested.is_async()).then_some(function);
        let built = case.around(step, || {
            self.build(case, &test, sync, named, blocked, suppressed)
        });
        let (inputs, stocks) = match built {
            ControlFlow::Continue(built) => built,
            ControlFlow::Break(given) => return given,
        };
        case.keeps(inputs.suppressed);
        around::keep(py, &stocks, sync, self.folders);
        let call = CaseStep::Call {
            test: &test,
            before: tested.first_expectation().unwrap_or(usize::MAX),
        };
        let mut landed = false;
        let watched = case.around(call, || {
            let act = || {
                let (called, inside) = interrupt::starting(py, || {
                    run_test(&test, &inputs.args, &inputs.kwargs, tested.is_async())
                });
                landed = inside;
                Ok(called)
            };
            let mut watched = match way {
                Way::Test => loaded.watch(&READERS, act),
                Way::Replay(index, reads) => loaded.replay(&READERS, index, reads, act),
            };
            case.keeps(std::mem::take(&mut watched.form));
            watched
        });
        let Watched {
            result,
            mark,
            readings,
            form: _,
            raised,
            swallowed,
            missed,
            pieces,
            ended,
            unread,
        } = watched;
        let (lost, called, with, stopped) = case.around(CaseStep::Read, || {
            let lost: Vec<_> = unread
                .iter()
                .map(|lost| (lost.index, swallowed_by(py, self.folders, lost, &test)))
                .collect();
            let (err, stopped) = match &result {
                Ok(None) => (None, Some(Ok(None))),
                Ok(Some(Ok(called))) => (called.as_ref().err(), None),
                Ok(Some(Err(payload))) => (None, Some(Err(caught(payload.as_ref())))),
                Err(err) => (Some(err), None),
            };
            let (called, with) = gave(py, self.folders, err, &raised, ended.as_ref(), &test);
            (lost, called, with, stopped)
        });
        READERS.tell_past(|index| tested.text(index));
        case.around(CaseStep::LetGo, || {
            drop((result, unread, raised, ended));
            around::let_go();
            task::lets_go(py);
        });
        landed |= case.around(CaseStep::Undo, || self.undo(stocks, sync));
        if let Some(given) = stopped {
            return (given, landed);
        }
        let Readings {
            in_order,
            shown,
            alone,
            refused,
            replay,
        } = readings;
        let expectations = expectations(in_order, shown, lost, alone, replay, |index| {
            tested.text(index).to_owned()
        });
        case.keeps(READERS.not_back(|index| tested.text(index)));
        let facts = Facts {
            called,
            with,
            mark: mark.map(|(assert, held)| (assert.to_owned(), held)),
            swallowed,
            tries: tested.tries().to_vec(),
            refused,
            expectations,
            missed,
            stated: tested.states_expectation(),
            pieces,
            ..case.saw()
        };
        (Ok(Some(hides_no_failure(facts))), landed)
    }

    /// The inputs of `test` and its stocks, which fixtures builds in an
    /// interrupt window, as its case `named` gives them when it has one, or
    /// what `call` gives in their place: `None` when the first interrupt landed
    /// since `case` began, the project error of an input that fixtures
    /// refused or of a fixture that raised, or the facts of a test that a stock
    /// of `blocked` blocks. In their place, it undoes each stock that fixtures
    /// built before it stopped.
    fn build(
        &self,
        case: &Case<'_, 'py>,
        test: &Bound<'py, PyAny>,
        sync: Option<&str>,
        named: Option<&str>,
        blocked: &[Changed],
        suppressed: &[String],
    ) -> ControlFlow<Given, (purba_fixtures::Inputs<'py>, purba_fixtures::Stocks)> {
        let bound = match self.case(named) {
            Ok(bound) => bound,
            Err(error) => return ControlFlow::Break((Err(error), case.interrupted())),
        };
        let undoing = self.undoing(interrupt::kept_now, sync, Calls::Input);
        let suppressed: Vec<&str> = suppressed.iter().map(String::as_str).collect();
        let (started, _) = interrupt::starting(self.py, || {
            let bound = bound.as_ref().map(|(name, object)| (*name, object));
            purba_fixtures::inputs(test, bound, blocked, &suppressed, &undoing)
        });
        let Some((built, stocks)) = started else {
            return ControlFlow::Break((Ok(None), true));
        };
        let (given, landed) = if case.interrupted() {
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
        let undoing = self.undo(stocks, sync);
        ControlFlow::Break((given, landed || undoing))
    }

    /// Undoes `stocks` in an interrupt window, so that the first interrupt
    /// stops the method that it lands in alone. Keeps what the undo gives for
    /// [`Worker::undone`], and says whether the first interrupt landed in it. Then closes
    /// the loop of an async case. `sync` names the test, unless it is `async`.
    fn undo(&self, stocks: purba_fixtures::Stocks, sync: Option<&str>) -> bool {
        // The ask never raises in an undo, so only an interrupt can cut one.
        let undoing = self.undoing(interrupt::kept_signal, sync, Calls::Undo);
        let (undone, landed) = interrupt::calling(self.py, || {
            limit::undoing(|| {
                let undone = stocks.undo(self.py, true, &undoing);
                // shortcut: a raise as the loop closes is dropped, until a check names it.
                drop(task::close(self.py));
                undone
            })
        });
        let mut kept = self.undone.borrow_mut();
        kept.errors.extend(undone.errors);
        kept.changed.extend(undone.changed);
        landed
    }

    /// What fixtures reads from this process: each file from the root, the
    /// line of the frame that a raise came from, and whether an interrupt that
    /// can raise in the code of a fixture came, as `kept` says. `sync` names the test,
    /// unless it is `async`. An async one makes each call in its task, as `calls` says.
    fn undoing(
        &self,
        kept: fn() -> bool,
        sync: Option<&str>,
        calls: Calls,
    ) -> purba_fixtures::Undoing<'py> {
        let (py, folders) = (self.py, self.folders);
        let is_async = sync.is_none();
        let tests = Cell::new(self.tests.take());
        purba_fixtures::Undoing {
            sync: sync.map(str::to_owned),
            runs: Box::new(move |function, args, kwargs| {
                if is_async {
                    return task::run(function, args, kwargs, calls);
                }
                purba_kit::tester(function.py(), || function.call(args, kwargs))
            }),
            shown: Box::new(move |file: &str| whence::from_root(folders, file)),
            frame: Box::new(move |err: &PyErr| whence::of(py, folders, err, None)),
            kept: Box::new(kept),
            calls: Box::new(move |name, function| {
                READERS.tell(pid(), &Message::Takes(fixture_of(&name).to_owned()));
                watch::calls(py, name, function)
            }),
            holds: Box::new(|held| {
                let message = match held {
                    Held::Opens(stock) => Message::Opens(stock),
                    Held::Undid(key) => Message::Undid(key),
                };
                READERS.tell(pid(), &message);
            }),
            shares: Box::new(move |wants| shares(py, tests.take(), wants)),
        }
    }

    /// What the undo of the test's stocks gave, once.
    fn undone(&self) -> purba_fixtures::Undone {
        std::mem::take(&mut self.undone.borrow_mut())
    }
}

/// Asks purba for the value of each of `wants`, the shared stocks that the case takes, and
/// waits for them on `tests`. The clock of the case stands still meanwhile, since each call of
/// a method of such a stock has a clock of its own. It closes `tests` either way.
fn shares(py: Python<'_>, tests: Option<File>, wants: Vec<Want>) -> Result<Values, Unbuilt> {
    let Some(mut tests) = tests.filter(|_| !wants.is_empty()) else {
        return Ok(Values::new());
    };
    let path = py.import("sys")?.getattr("path")?;
    let path = path
        .try_iter()?
        .filter_map(|folder| folder.ok()?.extract().ok())
        .collect();
    READERS.tell(pid(), &Message::Wants { wants, path });
    let given = limit::still(|| waiting(py, || Message::read(&mut tests)));
    drop(tests);
    // An interrupt that came meanwhile raises here.
    py.check_signals()?;
    match given {
        Ok(Some(Ok(Message::Shares(share)))) => match share {
            Share::Values(values) => Ok(values),
            Share::Failed(words, rows) => Err(Unbuilt::Raised(words, rows)),
            Share::Blocked(words) => Err(Unbuilt::Blocked(words)),
            Share::Again => Err(Unbuilt::Blocked(String::new())),
            Share::Interrupted => Err(PyKeyboardInterrupt::new_err(()).into()),
        },
        _ => Err(Unbuilt::Refused(
            "purba ended before it gave a shared stock".to_owned(),
        )),
    }
}

/// Calls `test` with its inputs, in the task of its case when it `is_async`, and catches a
/// panic of the call.
fn run_test<'py>(
    test: &Bound<'py, PyAny>,
    args: &Bound<'py, PyTuple>,
    kwargs: &Bound<'py, PyDict>,
    is_async: bool,
) -> std::thread::Result<PyResult<Bound<'py, PyAny>>> {
    std::panic::catch_unwind(AssertUnwindSafe(|| {
        if is_async {
            return task::run(test, args, Some(kwargs), Calls::Test);
        }
        purba_kit::tester(test.py(), || test.call(args, Some(kwargs)))
    }))
}

/// The error of a load that raised `err`, with the lines of [`whence::of_load`] under it.
/// Where a folder of the root holds the module that the load did not find, the words of
/// that folder follow Python's message.
fn unloaded(py: Python<'_>, err: &PyErr, folders: &whence::Folders) -> Error {
    let told = purba_kit::told(err);
    let text = match purba_assertion::missing(py, err, &folders.root) {
        Some(found) => format!("{}; {found}", told.text),
        None => told.text,
    };
    let rows = whence::of_load(py, folders, err);
    Error::project(text).raised_in(purba_kit::under(&told.notes, rows))
}

/// What the call of `test` gave, which raised `err` or returned, and the text of
/// the `with` whose entry or cleanup raised what it raised, when one of `raised`
/// did. The raise of a piece that failed, `ended`, ends the call as a return
/// would, since the words of the piece are among the lines that missed.
fn gave(
    py: Python<'_>,
    folders: &whence::Folders,
    err: Option<&PyErr>,
    raised: &[(Py<PyAny>, String)],
    ended: Option<&Py<PyAny>>,
    test: &Bound<'_, PyAny>,
) -> (Called, Option<String>) {
    let err = match err {
        Some(err) if !ended.is_some_and(|ended| ended.bind(py).is(err.value(py))) => err,
        _ => return (Called::Returned, None),
    };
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

/// `facts`, without the raise that came as purba waited for the tasks of a test that had failed.
fn hides_no_failure(facts: Facts) -> Facts {
    if !task::raised_late() || !facts.failed() {
        return facts;
    }
    watch::Tasks::failed();
    Facts {
        called: Called::Returned,
        ..facts
    }
}

/// The rows of `lost`, an expectation of `test`, as [`Shown::Notes`] names them.
fn swallowed_by(
    py: Python<'_>,
    folders: &whence::Folders,
    lost: &Unread,
    test: &Bound<'_, PyAny>,
) -> Shown {
    let rows = |words: &str, err: &PyErr| {
        let told = purba_kit::told(err);
        iter::once(format!("{words} {}", told.text))
            .chain(told.notes)
            .chain(whence::of(py, folders, err, Some(test)))
    };
    Shown::Notes(
        rows("raised", &lost.raise)
            .chain(lost.cleanups.iter().flat_map(|(err, text)| rows(text, err)))
            .chain([format!("the with at line {} swallowed it", lost.with)])
            .collect(),
    )
}

/// One record of each expectation that the readings name, with the text that
/// `text` gives for its index: first each read in order, in the order read,
/// then each other that a reader read alone or that a replay must read alone.
/// `lost` holds what each expectation shows whose raise a `with` swallowed, or the
/// raise of a cleanup in its place.
fn expectations(
    in_order: Vec<(usize, bool)>,
    shown: Vec<(usize, Shown)>,
    lost: Vec<(usize, Shown)>,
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
    for (index, shown) in lost {
        let lost = record(&mut records, index, &text);
        // It has no reading in order, so none differs from the one alone.
        lost.in_order = None;
        lost.shown = Some(shown);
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
    use std::fs::File;
    use std::os::fd::OwnedFd;
    use std::process::Command;
    use std::sync::PoisonError;

    use purba_assertion::{Alone, Ends, Readers, Stop, Verdict};
    use pyo3::Python;

    use super::directory::{self, First};
    use super::{READERS, fixture_of, read};
    use crate::frame::Message;
    use crate::process::{self, pid};
    use crate::watch;

    #[test]
    fn a_method_of_a_stock_gives_its_stock_and_each_other_name_stays_whole() {
        let partial = "functools.partial(<function sales at 0x7f>, 2.5)";
        for (name, fixture) in [
            ("sales", "sales"),
            ("Users.open", "Users"),
            ("Shop.Users.sample", "Shop.Users"),
            (partial, partial),
            ("Maker(rate=0.5)", "Maker(rate=0.5)"),
        ] {
            assert_eq!(fixture_of(name), fixture, "fixtures calls {name}");
        }
    }

    // One test checks the verdict and the pid, since the tests of this crate
    // share the pid that `process` keeps, and can run at once. Its hook waits for any child, also
    // for one of another test. So the test runs its own binary again, and the inner run makes
    // the checks.
    #[test]
    fn the_process_that_forks_a_reader_gets_its_verdict_and_forgets_its_pid() {
        const INNER: &str = "PURBA_READER_VERDICT";
        const TEST_NAME: &str =
            "worker::tests::the_process_that_forks_a_reader_gets_its_verdict_and_forgets_its_pid";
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
        let (mut told, frames) = std::io::pipe().expect("a pipe opens");
        let directory = directory::make().expect("purba makes a directory");
        let first = First::copy(&directory).expect("purba copies the directory");
        READERS.hold(pid(), &File::from(OwnedFd::from(frames)), Some(&directory));
        Python::initialize();
        let alone = Python::attach(|py| match read(py, 1..2, Some(&first)) {
            Alone::Reader(_) => READERS.end(Verdict::Refused),
            alone => alone,
        });
        let taken = Python::attach(|py| {
            let hook = c"import os
left = [1]
os.register_at_fork(after_in_parent=lambda: left and left.pop() and os.waitpid(-1, 0))";
            py.run(hook, None, None).expect("the hook registers");
            match read(py, 2..3, Some(&first)) {
                Alone::Reader(_) => READERS.end(Verdict::Refused),
                alone => alone,
            }
        });
        directory::remove(&directory).expect("purba removes the directory");
        // The pipe ends once no process holds its write end.
        drop(
            READERS
                .frames
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take(),
        );
        let message = Message::read(&mut told).expect("the pipe gives each frame");
        assert!(message.is_none(), "purba hears of no reader: {message:?}");

        assert_eq!(
            alone,
            Alone::Read(vec![(1, Verdict::Refused)], None),
            "the process that forked the reader gets the reader's verdict"
        );
        assert_eq!(
            taken,
            Alone::Read(Vec::new(), Some(Stop::Reaped(2))),
            "a wait in a hook took the second reader"
        );
        assert_eq!(
            process::reader(),
            0,
            "the process that forked the reader forgets its pid once it ended"
        );
    }

    #[test]
    fn a_case_that_holds_what_it_did_not_hold_as_it_started_forks_no_reader() {
        Python::initialize();
        watch::start();
        // Not a file: another test of this process can hold the same one, at the
        // number that this test then gets, and it counts as held before.
        let _held = std::io::pipe().expect("a pipe opens");
        let alone = Python::attach(
            |py| match READERS.alone(py, 1..3).expect("the threads list") {
                Alone::Reader(_) => READERS.end(Verdict::Raises),
                alone => alone,
            },
        );
        assert_eq!(
            alone,
            Alone::Replay,
            "each later expectation is left to a replay, and no reader is forked"
        );
    }
}
