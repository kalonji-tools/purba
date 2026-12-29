//! The code of each forked process: the zygote, a test's process, and each
//! process that reads one expectation alone. `Worker` runs the steps of a test
//! in them. purba's side of the zygote is in `zygote.rs`.

use std::cell::RefCell;
use std::fs::File;
use std::iter;
use std::ops::{ControlFlow, Range};
use std::os::fd::OwnedFd;
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use pyo3::exceptions::PyAssertionError;
use pyo3::types::PyAnyMethods;
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python};

use purba_assertion::{
    Alone, Ends, Loaded, Readers, Readings, Replaced, Stop, Unread, Verdict, Watched,
};
use purba_errors::{Shown, catch, panic};
use purba_fixtures::Changed;

use crate::facts::{Called, Expectation, Facts, Line, Step};
use crate::frame::Message;
use crate::process::{Forked, Role, flush, fork, pid, waiting};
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
    (tests_in, tests_out): (OwnedFd, OwnedFd),
    (frames_in, frames_out): (OwnedFd, OwnedFd),
) -> ! {
    drop((tests_out, frames_in));
    // The life of the child unwinds a panic before it reaches this frame, so
    // the error goes on a copy of the pipe.
    let spare = frames_out.try_clone().map(File::from);
    let payload = std::panic::catch_unwind(AssertUnwindSafe(|| {
        live_as_zygote(
            Worker::new(purba.py, purba.hook, &purba.folders),
            module,
            load,
            File::from(tests_in),
            File::from(frames_out),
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
    mut frames: File,
) -> ! {
    let py = worker.py;
    call_atexit(py, "_clear");
    if load {
        let before = Held::now();
        let result = catch("execution", || worker.load(module));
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
        // When Python cannot list the threads, a fork cannot stand for this process.
        if shares(py, &before).unwrap_or(true) {
            send(&mut frames, &Message::Reloads);
            end(py);
        }
    }
    send(&mut frames, &Message::Ready);
    let children = Children {
        module,
        loads: !load,
    };
    while let Ok(Some(Ok(message))) = waiting(py, || Message::read(&mut tests)) {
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
                met,
            } => {
                if met {
                    interrupt::meet();
                }
                (function, case, Way::Replay(index), Vec::new(), Vec::new())
            }
            _ => break,
        };
        let role = match way {
            Way::Test => Role::Test,
            Way::Replay(_) => Role::Replay,
        };
        match fork(py, role) {
            Ok(Forked::Child) => {
                drop(tests);
                live_as_child(
                    py,
                    &mut worker,
                    &children,
                    (&function, named.as_deref(), &blocked, &suppressed),
                    way,
                    frames,
                )
            }
            Ok(Forked::Parent(child)) => {
                let status = waiting(py, || child.wait());
                if status.is_none() {
                    send(&mut frames, &Message::Taken);
                }
                send(&mut frames, &Message::Ended(status.unwrap_or(0)));
            }
            Err(error) => {
                let refusal = match way {
                    Way::Replay(_) => Message::Refused(format!("{CANNOT_READ}: {error}")),
                    Way::Test => {
                        Message::Error(Error::project(format!("purba cannot fork: {error}")))
                    }
                };
                send(&mut frames, &refusal);
                send(&mut frames, &Message::Ended(0));
            }
        }
    }
    end(py)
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
fn threaded(py: Python<'_>) -> PyResult<bool> {
    thread::taken(py).map_or(Ok(false), |hook| Ok(!hook.get().others(py)?.is_empty()))
}

/// Whether a process that this one forks cannot stand for it: a Python thread
/// other than the main one is alive, and a fork keeps only the thread that
/// called it; or this one holds a file descriptor or a shared mapping that
/// `before` lacks, and a fork shares it.
fn shares(py: Python<'_>, before: &Held) -> PyResult<bool> {
    Ok(threaded(py)? || before.grew(&Held::now()))
}

/// What a process holds that each process it forks shares: its file
/// descriptors and its shared mappings. A list is `None` when it did not read.
struct Held {
    descriptors: Option<Vec<descriptors::Descriptor>>,
    mappings: Option<Vec<mappings::Mapping>>,
}

impl Held {
    /// What this process holds now.
    fn now() -> Self {
        Self {
            descriptors: descriptors::listed(),
            mappings: mappings::listed(),
        }
    }

    /// Whether `now` holds a descriptor or a mapping that `self` lacks.
    fn grew(&self, now: &Self) -> bool {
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
/// each thing that its step met: its facts, each line and each changed or
/// unchecked stock of the undo of its stocks, its own error, a panic that the
/// hook noted, and whether the first interrupt landed in the step. It decides
/// nothing from them. It then joins its threads, runs its `atexit` functions,
/// and sends the line of each thread that raised.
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
    let own = pid();
    send(&mut frames, &Message::Forked(own));
    if let Way::Replay(_) = way {
        silence();
        purba_kit::no_debugger(py);
        REPLAYS.hold(own, &frames);
    } else {
        READERS.hold(own, &frames);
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
            worker.load(children.module)?;
            // The load in the first zygote already handed on the errors of these
            // threads.
            drop(worker.threads());
        }
        // An interrupt can land before this: in the zygote as it forks, or in a debugger
        // that follows the fork, which runs Python here.
        if interrupt::came(py) {
            met.interrupted = true;
            return Ok(());
        }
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
        let (joined, landed) = interrupt::calling(py, || join(py, worker));
        if let Ok(Some(err)) = joined
            && !landed
        {
            let words = format!(
                "purba cannot list the threads of the test: {}",
                purba_kit::told(&err).text
            );
            send(
                &mut frames,
                &Message::Beside(of_a_thread(words, Step::Test)),
            );
        }
        call_atexit(py, "_run_exitfuncs");
        send_threads(worker, &mut frames);
    }
    send_kept(&mut frames);
    flush(py);
    exit(0)
}

/// Points stdout and stderr at `/dev/null`.
fn silence() {
    if let Ok(null) = File::options().write(true).open("/dev/null") {
        use std::os::fd::AsRawFd;
        for target in [libc::STDOUT_FILENO, libc::STDERR_FILENO] {
            // SAFETY: both descriptors are open, and `dup2` only points
            // `target` at the file of `null`.
            unsafe { libc::dup2(null.as_raw_fd(), target) };
        }
    }
}

/// Calls what `threading` holds for its shutdown, which stops the idle workers of
/// each executor. Then marks the main thread as done, and joins each other thread
/// that is not a daemon, until none is alive. An interrupt raises in a join, and
/// ends the wait. Gives what Python raised when it could not list the threads, since
/// a thread can then run on.
///
/// `_SHUTTING_DOWN` refuses an executor that a thread loads only now, since nothing
/// would stop its workers.
///
/// This does not call `threading._shutdown`, since from 3.13 on that prints the
/// traceback of an interrupt:
/// <https://github.com/python/cpython/blob/v3.13.13/Modules/_threadmodule.c#L2365-L2371>
fn join(py: Python<'_>, worker: &Worker<'_>) -> PyResult<Option<PyErr>> {
    let threading = py.import("threading")?;
    threading.setattr("_SHUTTING_DOWN", true)?;
    let calls = threading.getattr("_threading_atexits")?;
    for call in calls.call_method0("__reversed__")?.try_iter()? {
        call?.call0()?;
    }
    worker.hook.get().end_main(py)?;
    loop {
        let mut joined = false;
        let threads = match worker.hook.get().others(py) {
            Ok(threads) => threads,
            Err(err) => return Ok(Some(err)),
        };
        for thread in threads {
            let thread = thread.bind(py);
            if !thread.getattr("daemon")?.is_truthy()? {
                thread.call_method0("join")?;
                joined = true;
            }
        }
        if !joined {
            return Ok(None);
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

/// Writes the line of each thread's exception that the worker took.
fn send_threads(worker: &Worker<'_>, frames: &mut File) {
    for line in worker.threads() {
        send(frames, &Message::Beside(line));
    }
}

/// The line of `words` about a thread, which charges `step`.
const fn of_a_thread(words: String, step: Step) -> Line {
    Line {
        check: None,
        words,
        rows: None,
        charges: step,
        ends_replays: false,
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
fn call_atexit(py: Python<'_>, function: &str) {
    drop(
        py.import("atexit")
            .and_then(|atexit| atexit.getattr(function))
            .and_then(|call| purba_kit::tester(py, || call.call0())),
    );
}

/// Ends the zygote: runs each `atexit` function that its load registered, and
/// writes what Python buffered.
fn end(py: Python<'_>) -> ! {
    call_atexit(py, "_run_exitfuncs");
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

/// Names what a case replaced since the filters were last held: a hook of the
/// process or the warning filters, as the hook names them, or else the events
/// of the watch of the paths. Gives `None` when it replaced none.
fn replaced(py: Python<'_>) -> PyResult<Option<purba_assertion::Replaced>> {
    Ok(thread::replaced(py)?.or_else(paths::replaced))
}

/// The readers of a case: a process that the case's process forks for each
/// expectation after the first, before any reading, to read that expectation
/// alone. A reader ends with its verdict as its exit code. The steps of a case
/// also ask here what it replaced, and the first expectation stops the watch
/// of its paths.
struct Forks {
    frames: Mutex<Option<(libc::pid_t, File)>>,
}

static READERS: Forks = Forks {
    frames: Mutex::new(None),
};

impl Forks {
    /// Holds a copy of the pipe of frames of the test's process `pid`.
    fn hold(&self, pid: libc::pid_t, frames: &File) {
        if let Ok(copy) = frames.try_clone() {
            *self.frames.lock().unwrap_or_else(PoisonError::into_inner) = Some((pid, copy));
        }
    }

    /// Tells purba the pid of the reader that runs now, or 0 once that reader
    /// ended. `case` is the pid of the test's process. A process that the test
    /// forks tells nothing.
    fn tell(&self, case: libc::pid_t, reader: libc::pid_t) {
        let mut held = self.frames.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, frames)) = held.as_mut().filter(|(pid, _)| *pid == case) {
            send(frames, &Message::Reader(reader));
        }
    }
}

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
    fn alone(&self, py: Python<'_>, later: Range<usize>) -> PyResult<Alone> {
        paths::stop();
        if shares(py, &STARTED.lock().unwrap_or_else(PoisonError::into_inner))? {
            return Ok(Alone::Replay);
        }
        Ok(read(py, later))
    }

    fn replaced(&self, py: Python<'_>) -> PyResult<Option<Replaced>> {
        replaced(py)
    }
}

/// Forks a reader for each expectation in `later`, one at a time, and waits
/// for each. Gives [`Alone::Reader`] in a reader. In the process that forked
/// them, it gives the verdict of each, and why it forked no more: a refused
/// fork, or a reader that another wait took. After a first interrupt that the
/// test's own signal handler did not take, it forks no more.
fn read(py: Python<'_>, later: Range<usize>) -> Alone {
    let case = pid();
    let mut verdicts = Vec::new();
    for index in later {
        if interrupt::first() != 0 {
            break;
        }
        let reader = match fork(py, Role::Reader) {
            Ok(Forked::Child) => {
                // Python's hooks drop an interrupt that arrived during the fork,
                // and this process ignores each later one.
                if interrupt::first() != 0 {
                    exit(RAISES);
                }
                READERS.tell(case, pid());
                return Alone::Reader(index);
            }
            Ok(Forked::Parent(reader)) => reader,
            Err(error) => {
                let refused = Stop::Refused(format!("{CANNOT_READ}: {error}"));
                return Alone::Read(verdicts, Some(refused));
            }
        };
        let status = waiting(py, || reader.wait());
        READERS.tell(case, 0);
        let Some(status) = status else {
            return Alone::Read(verdicts, Some(Stop::Reaped(index)));
        };
        verdicts.push((index, verdict(status)));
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
        let recorder = warning::recorder(py);
        warning::show_every_warning(py);
        thread::hold_filters(py);
        recorder.set(warning::Stage::Load(read.to_string_lossy().into_owned()));
        let (own, interrupted) = interrupt::starting(py, || {
            let loaded = paths::load(py, || {
                let shown = module.path.as_path();
                let loaded = purba_assertion::load_shown(py, &read, shown, &module.rewrite)
                    .map_err(|err| error(&err))?;
                if let Some(replaced) = thread::replaced(py).map_err(|err| error(&err))? {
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
        let met = self.close(&window, Step::Load, interrupted);
        let (kept, result) = match step::decide(own.transpose(), met) {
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
    /// order threads raised them, as a line that charges the step that left the
    /// thread alive. A thread with no step charges the load or the test that
    /// ran last. Before any load or test, it takes nothing.
    fn threads(&self) -> Vec<Line> {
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
                of_a_thread(raised.text, step)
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
    /// the call, it writes the text of each raise and lets go of the raise. Then, or
    /// after a build that stopped, it undoes each stock that
    /// fixtures built. Also says whether the first interrupt landed in the
    /// step. Each warning of the build, the call or the undo counts, and the
    /// facts hold its words, with those of the load that a suppression let
    /// through.
    /// Gives the facts of the case, or `None` when the first interrupt landed
    /// before the call. When a thread was alive at the first expectation, or
    /// Python could not list the threads, or the case held a file descriptor
    /// that it opened or a shared mapping that it made, the facts hold each
    /// later expectation for a replay.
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
        let (inputs, stocks) = match self.build(window, &test, named, blocked, suppressed) {
            ControlFlow::Continue(built) => built,
            ControlFlow::Break(given) => return given,
        };
        let tested = loaded.test(function);
        let before = tested.first_expectation().unwrap_or(usize::MAX);
        thread::hold_filters(py);
        let code = test.getattr("__code__").ok();
        recorder.set(warning::Stage::Call(
            code.as_ref().map(|code| code.clone().unbind()),
        ));
        let watch = paths::Watch::start(py, code.as_ref(), before);
        let mut landed = false;
        let watched = loaded.watch(&READERS, || {
            let (called, inside) = interrupt::starting(py, || {
                std::panic::catch_unwind(AssertUnwindSafe(|| {
                    purba_kit::tester(py, || test.call(&inputs.args, Some(&inputs.kwargs)))
                }))
            });
            landed = inside;
            Ok(called)
        });
        let path = watch.finish(py);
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
            unread,
        } = watched;
        // The text of a raise runs its own `__str__`, whose warning is not the test's.
        recorder.set(warning::Stage::Off);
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
        // A file that the frames of a raise left open still warns.
        recorder.set(warning::Stage::Call(None));
        drop((result, unread, raised, ended));
        recorder.set(warning::Stage::Undo);
        landed |= self.undo(stocks);
        let warned = said(self.folders, &recorder.take());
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
        let owned = |faults: Vec<(&'static str, String)>| {
            faults
                .into_iter()
                .map(|(check, words)| (check.to_owned(), words))
                .collect()
        };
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
        let (started, _) = interrupt::starting(self.py, || {
            let case = case.as_ref().map(|(name, object)| (*name, object));
            purba_fixtures::inputs(test, case, blocked, &suppressed, &undoing)
        });
        let Some((built, stocks)) = started else {
            return ControlFlow::Break((Ok(None), true));
        };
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
    /// it reached that expectation, or when the first interrupt landed before
    /// the call.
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
        let (started, landed) = interrupt::starting(py, || {
            let case = case.as_ref().map(|(name, object)| (*name, object));
            // The case that a replay repeats ran with each fault that a
            // suppression let through, so the replay lets each through too.
            let (built, stocks) =
                purba_fixtures::inputs(&test, case, &[], &purba_fixtures::SUPPRESSIBLE, &undoing);
            REPLAYS.keep(stocks, self.folders);
            let inputs = built?;
            // A fixture can catch the interrupt.
            if !interrupt::came(py) {
                drop(loaded.replay(&REPLAYS, index, || {
                    purba_kit::tester(py, || test.call(&inputs.args, Some(&inputs.kwargs)))
                }));
            }
            Ok(())
        });
        match started {
            None | Some(Ok(())) => Ok(()),
            Some(Err(_)) if landed => Ok(()),
            Some(Err(purba_fixtures::Unbuilt::Raised(words, frame))) => {
                Err(Error::project(words).raised_in(frame))
            }
            // A replay gives fixtures no blocked stock, so no `Blocked` comes back.
            Some(Err(
                purba_fixtures::Unbuilt::Refused(words) | purba_fixtures::Unbuilt::Blocked(words),
            )) => Err(Error::project(words)),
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
    use std::sync::PoisonError;

    use purba_assertion::{Alone, Ends, Readers, Stop, Verdict};
    use pyo3::Python;

    use super::{Held, READERS, STARTED, grew, read};
    use crate::descriptors::Descriptor;
    use crate::frame::Message;
    use crate::mappings::Mapping;
    use crate::process::{self, pid};

    // One test checks the verdict and the pid, since the tests of this crate
    // share the pid that `process` keeps, and can run at once.
    #[test]
    fn the_process_that_forks_a_reader_gets_its_verdict_and_forgets_its_pid() {
        let (mut told, frames) = std::io::pipe().expect("a pipe opens");
        READERS.hold(pid(), &File::from(OwnedFd::from(frames)));
        Python::initialize();
        let alone = Python::attach(|py| match read(py, 1..2) {
            Alone::Reader(_) => READERS.end(Verdict::Fails),
            alone => alone,
        });
        let taken = Python::attach(|py| {
            let hook = c"import os
left = [1]
os.register_at_fork(after_in_parent=lambda: left and left.pop() and os.waitpid(-1, 0))";
            py.run(hook, None, None).expect("the hook registers");
            match read(py, 2..3) {
                Alone::Reader(_) => READERS.end(Verdict::Fails),
                alone => alone,
            }
        });
        // The pipe ends once no process holds its write end.
        drop(
            READERS
                .frames
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take(),
        );
        let mut pids = Vec::new();
        while let Some(message) = Message::read(&mut told).expect("the pipe gives each frame") {
            match message {
                Ok(Message::Reader(pid)) => pids.push(pid),
                other => panic!("purba hears of nothing but the reader: {other:?}"),
            }
        }

        assert_eq!(
            alone,
            Alone::Read(vec![(1, Verdict::Fails)], None),
            "the process that forked the reader gets the reader's verdict"
        );
        assert_eq!(
            taken,
            Alone::Read(Vec::new(), Some(Stop::Reaped(2))),
            "a wait in a hook took the second reader"
        );
        assert!(
            matches!(pids[..], [reader, 0, taken, 0] if reader > 0 && taken > 0),
            "purba hears the pid of each reader, then 0 once it ended: {pids:?}"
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
        // Each process holds descriptors, so it holds more than none.
        *STARTED.lock().unwrap_or_else(PoisonError::into_inner) = Held {
            descriptors: Some(Vec::new()),
            mappings: Some(Vec::new()),
        };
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
