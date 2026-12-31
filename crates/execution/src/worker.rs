//! The code of each forked process: the zygote, a test's process, and each
//! process that reads one expectation alone. `Worker` runs the steps of a test
//! in them. purba's side of the zygote is in `run.rs`.

use std::cell::RefCell;
use std::fs::File;
use std::iter;
use std::ops::{ControlFlow, Range};
use std::os::fd::OwnedFd;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

mod around;
pub mod directory;
mod seeds;

use pyo3::exceptions::PyAssertionError;
use pyo3::types::PyAnyMethods;
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python};

use purba_assertion::{
    Alone, Ends, Loaded, Reached, Readers, Readings, Reads, Replaced, Stop, Unread, Verdict,
    Watched,
};
use purba_errors::{Shown, catch};
use purba_fixtures::Changed;

use crate::facts::{Called, Expectation, Facts, Found, Line, Raise, Step};
use crate::frame::Message;
use crate::process::{Forked, Role, flush, fork, pid, waiting};
use crate::step::{Gives, Met};
use crate::watch::{self, Case, CaseStep, Watch};
use crate::{Error, Module, Purba, caught, error, interrupt, step, whence};
use directory::First;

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
            Worker::new(purba.py, purba.hook, &purba.folders, purba.seed),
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
    // Python can keep a descriptor of `/dev/urandom` as it imports `random`:
    // https://github.com/python/cpython/blob/v3.14.4/Python/bootstrap_hash.c#L329-L354
    // So this comes before the watch lists what the zygote holds. An error comes
    // again in the load of the module, which hands it on.
    drop(worker.seed_load(module));
    if load {
        watch::start();
        let result = catch("execution", || {
            worker.load(module, || send(&mut frames, &Message::Starts))
        });
        let failed = result.is_err();
        send(
            &mut frames,
            &result.map_or_else(Message::Error, |()| Message::Loaded),
        );
        send_lines(&worker, &mut frames);
        send_kept(&mut frames);
        if failed {
            send(&mut frames, &Message::Ready);
            end(py);
        }
        // When Python cannot list the threads, a fork cannot stand for this process.
        // Nor can one stand for the parent of a process that the load left alive.
        if watch::shares(py).unwrap_or(true) || worker.watch.load_left_a_process() {
            send(&mut frames, &Message::Reloads);
            end(py);
        }
    }
    // A process that a later test's process leaves before its own mark is not the load's.
    // Its limit still differs from that of purba, so purba clears it.
    watch::mark(false);
    send(&mut frames, &Message::Ready);
    let children = Children {
        module,
        loads: !load,
    };
    while let Ok(Some(Ok(message))) = waiting(py, || Message::read(&mut tests)) {
        let (function, named, way, blocked, suppressed, directory) = match message {
            Message::Test {
                function,
                case,
                blocked,
                suppressed,
                directory,
            } => (function, case, Way::Test, blocked, suppressed, directory),
            Message::Replay {
                function,
                case,
                index,
                reads,
                met,
                directory,
            } => {
                if met {
                    interrupt::meet();
                }
                let way = Way::Replay(index, reads);
                (function, case, way, Vec::new(), Vec::new(), directory)
            }
            // The process of a test that waited for it died before it read this.
            Message::Walked => continue,
            _ => break,
        };
        let role = match way {
            Way::Test => Role::Test,
            Way::Replay(..) => Role::Replay,
        };
        match fork(py, role, || send(&mut frames, &Message::Forking)) {
            Ok(Forked::Child) => live_as_child(
                py,
                &mut worker,
                &children,
                (&function, named.as_deref(), &blocked, &suppressed),
                way,
                Path::new(&directory),
                (tests, frames),
            ),
            Ok(Forked::Parent(child)) => {
                let status = waiting(py, || child.wait());
                if status.is_none() {
                    send(&mut frames, &Message::Taken);
                }
                send(&mut frames, &Message::Ended(status.unwrap_or(0)));
            }
            Err(error) => {
                let refusal = match way {
                    Way::Replay(..) => Message::Refused(format!("{CANNOT_READ}: {error}")),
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
/// the expectation at an index, alone or after each one before it.
#[derive(Clone, Copy)]
enum Way {
    Test,
    Replay(usize, Reads),
}

/// What each child of a zygote starts from: the module, and whether the child
/// loads it. A child loads it when the zygote loaded nothing, since the first
/// zygote's load left a thread or a process alive, a file descriptor or a shared
/// mapping.
struct Children<'m> {
    module: &'m Module,
    loads: bool,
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
/// A replay runs the test again, and reads the expectation at its index, alone
/// or after each one before it. It ends at that expectation, and `REPLAYS`
/// undoes its stocks. It sends what that undo gave, then what it read. It
/// writes nothing to stdout or stderr, since the case wrote what the test
/// writes once. It sends no error of a thread, since the case sent them once.
fn live_as_child(
    py: Python<'_>,
    worker: &mut Worker<'_>,
    children: &Children<'_>,
    (function, named, blocked, suppressed): Asked<'_>,
    way: Way,
    directory: &Path,
    (mut tests, mut frames): (File, File),
) -> ! {
    let own = pid();
    send(&mut frames, &Message::Forked(own));
    if let Way::Replay(..) = way {
        silence();
        purba_kit::no_debugger(py);
        REPLAYS.hold(own, &frames);
    } else {
        READERS.hold(own, &frames, directory);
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
            // purba charges no case with a file that a load changed, so it walks now. A
            // process that the load forked asks for no walk, and leaves the answer alone.
            if matches!(way, Way::Test) && pid() == own {
                send(&mut frames, &Message::Loaded);
                drop(waiting(py, || Message::read(&mut tests)));
            }
            loaded?;
            // The load in the first zygote already handed on the errors of these
            // threads.
            drop(worker.watch.lines());
        }
        // The test can fork a process, which must not keep the pipe.
        drop(tests);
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
        match way {
            Way::Test => {
                let (gathered, own, step) = worker.gather(function, named, blocked, suppressed);
                facts = gathered;
                met = step;
                own
            }
            Way::Replay(index, reads) => {
                // The load can start a debugger of its own.
                purba_kit::no_debugger(py);
                worker.replay(function, named, index, reads)
            }
        }
    });
    if pid() != own {
        exit(0);
    }
    let left = match way {
        Way::Test => worker.watch.children(),
        Way::Replay(..) => None,
    };
    if let Some(facts) = facts {
        send(&mut frames, &Message::Facts(Box::new(facts)));
    }
    send_undone(&mut frames, worker.undone());
    if let Some(line) = left {
        send(&mut frames, &Message::Beside(line));
    }
    if let Way::Replay(..) = way {
        send_undone(&mut frames, REPLAYS.undo(py));
    }
    match (way, result) {
        (Way::Replay(..), Ok(())) if !met.interrupted => REPLAYS.end(&Reached::Raises(None)),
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
        if let Some(line) = worker.watch.join() {
            send(&mut frames, &Message::Beside(line));
        }
        call_atexit(py, "_run_exitfuncs");
        send_lines(worker, &mut frames);
    }
    send_kept(&mut frames);
    flush(py);
    exit(0)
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

/// Writes each line beside the outcome that the watch found.
fn send_lines(worker: &Worker<'_>, frames: &mut File) {
    for line in worker.watch.lines() {
        send(frames, &Message::Beside(line));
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

/// Ends the zygote: ends each process that its load left alive, runs each
/// `atexit` function that its load registered, and writes what Python buffered.
/// `multiprocessing` registers one that waits for its processes.
fn end(py: Python<'_>) -> ! {
    drop(watch::end_children(py));
    call_atexit(py, "_run_exitfuncs");
    flush(py);
    exit(0)
}

/// Ends the process now, with no `atexit` function and no wait for threads.
fn exit(code: libc::c_int) -> ! {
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
}

static READERS: Forks = Forks {
    frames: Mutex::new(None),
    directory: Mutex::new(None),
    not_back: Mutex::new(None),
};

impl Forks {
    /// Holds a copy of the pipe of frames of the test's process `pid`, and its
    /// temporary `directory`.
    fn hold(&self, pid: libc::pid_t, frames: &File, directory: &Path) {
        *self
            .directory
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some((pid, directory.to_path_buf()));
        if let Ok(copy) = frames.try_clone() {
            *self.frames.lock().unwrap_or_else(PoisonError::into_inner) = Some((pid, copy));
        }
    }

    /// Takes the expectation after which a put-back failed, and its words.
    fn not_back(&self) -> Option<(usize, String)> {
        self.not_back
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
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
    fn end(&self, reached: &Reached<'_, '_>) -> ! {
        if around::sent() {
            exit(SENT);
        }
        exit(match reached.verdict() {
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
            return Ok(read(py, later, None));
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
        Ok(read(py, later, Some(&first)))
    }

    fn replaced(&self, py: Python<'_>) -> Option<Replaced> {
        watch::replaced(py)
    }
}

/// Forks a reader for each expectation in `later`, one at a time, and waits
/// for each. After each, it puts the temporary directory back as `first` was, if any.
/// Gives [`Alone::Reader`] in a reader. In the process that forked them, it gives
/// the verdict of each, and why it forked no more: a refused fork, or a reader
/// that another wait took. After a first interrupt that the test's own signal
/// handler did not take, a put-back that failed, or a fault that a reader sent, it
/// forks no more.
fn read(py: Python<'_>, later: Range<usize>, first: Option<&First>) -> Alone {
    let case = pid();
    let mut verdicts = Vec::new();
    for index in later {
        if interrupt::first() != 0 {
            break;
        }
        let reader = match fork(py, Role::Reader, || {}) {
            Ok(Forked::Child) => {
                // Python's hooks drop an interrupt that arrived during the fork,
                // and this process ignores each later one.
                if interrupt::first() != 0 {
                    exit(RAISES);
                }
                READERS.tell(case, &Message::Reader(pid()));
                around::reads();
                return Alone::Reader(index);
            }
            Ok(Forked::Parent(reader)) => reader,
            Err(error) => {
                let refused = Stop::Refused(format!("{CANNOT_READ}: {error}"));
                return Alone::Read(verdicts, Some(refused));
            }
        };
        let status = waiting(py, || reader.wait());
        READERS.tell(case, &Message::Reader(0));
        let back = first.map_or(Ok(()), First::put_back);
        let Some(status) = status else {
            return Alone::Read(verdicts, Some(Stop::Reaped(index)));
        };
        verdicts.push((index, verdict(status)));
        if libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == SENT {
            around::reader_sent();
            break;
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

/// How a replay ends. A replay forks no reader. It ends by taking the words of
/// what it read, as the case would show them, and undoing its stocks. Then it
/// sends what the undo gave, what it read and the first interrupt that it kept
/// to purba, as frames, on the pipe that it holds. A process that the test
/// forks in the replay ends as a reader does.
struct Replays {
    frames: Mutex<Option<(libc::pid_t, File)>>,
    /// The test, beside the folders that the line of a raise reads.
    test: Mutex<Option<(Py<PyAny>, whence::Folders)>>,
    stocks: Mutex<Option<purba_fixtures::Stocks>>,
}

static REPLAYS: Replays = Replays {
    frames: Mutex::new(None),
    test: Mutex::new(None),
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

    /// Keeps the stocks that the replay of `test` built, for its end to undo,
    /// and the `folders` that the line of a raise reads.
    fn keep(
        &self,
        test: &Bound<'_, PyAny>,
        stocks: purba_fixtures::Stocks,
        folders: &whence::Folders,
    ) {
        *self.test.lock().unwrap_or_else(PoisonError::into_inner) =
            Some((test.clone().unbind(), folders.clone()));
        *self.stocks.lock().unwrap_or_else(PoisonError::into_inner) = Some(stocks);
    }

    /// The test that the replay runs, and the folders, once `keep` has them.
    fn test<'py>(&self, py: Python<'py>) -> Option<(Bound<'py, PyAny>, whence::Folders)> {
        self.test
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map(|(test, folders)| (test.bind(py).clone(), folders.clone()))
    }

    /// What the replay read, from what it `reached`: with the value that did
    /// not hold, or with the raise, as a case that raised shows it.
    fn found(&self, py: Python<'_>, reached: &Reached<'_, '_>) -> Found {
        match reached {
            Reached::Holds => Found::Holds,
            Reached::Fails(judged) => Found::Fails(judged.reading()),
            Reached::Raises(err) => Found::Raises(err.map(|err| {
                let told = purba_kit::told(err);
                let whence = self
                    .test(py)
                    .and_then(|(test, folders)| whence::of(py, &folders, err, Some(&test)));
                Raise {
                    exception: told.text,
                    rows: purba_kit::under(&told.notes, whence),
                }
            })),
            Reached::Refused => Found::Refused,
        }
    }

    /// Undoes the stocks that the replay built, once, as the undo of a case
    /// does, with the fingerprint after each `restore`, and gives what the
    /// undo gave.
    fn undo(&self, py: Python<'_>) -> purba_fixtures::Undone {
        around::let_go();
        let kept = self
            .stocks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let (Some(stocks), Some((_, folders))) = (kept, self.test(py)) else {
            return purba_fixtures::Undone::default();
        };
        let undoing = purba_fixtures::Undoing {
            shown: Box::new(|file: &str| whence::from_root(&folders, file)),
            frame: Box::new(|err: &PyErr| whence::of(py, &folders, err, None)),
            kept: Box::new(interrupt::kept_now),
            // No warning of a replay counts.
            calls: Box::new(|_, _| Ok(())),
        };
        watch::put_filters_back(py);
        stocks.undo(py, true, &undoing)
    }
}

impl Ends for Replays {
    fn end(&self, reached: &Reached<'_, '_>) -> ! {
        let held = self
            .frames
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let own = pid();
        if let Some((replay, mut frames)) = held
            && replay == own
        {
            // The undo can change a value that the words show.
            let (found, undone) = Python::attach(|py| (self.found(py, reached), self.undo(py)));
            send_undone(&mut frames, undone);
            send(&mut frames, &Message::Found(found));
            send_kept(&mut frames);
            exit(0)
        }
        READERS.end(reached)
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
/// `watch`, which looks at what the step did. It runs the build and the call of
/// a replay with no watch.
struct Worker<'py> {
    py: Python<'py>,
    loaded: Option<Loaded<'py>>,
    path: Option<PathBuf>,
    folders: &'py whence::Folders,
    seed: u32,
    watch: Watch<'py>,
    undone: RefCell<purba_fixtures::Undone>,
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
        }
    }

    /// Calls `function` of the module that `load` loaded, with the inputs of
    /// its case `named` when it has one, and gathers the
    /// facts of its case, when the call ran. Also gives the step's own error,
    /// and what the step met: a panic that the hook noted, and whether the
    /// first interrupt landed in the step. When it landed before the test's
    /// call, the call does not run. It decides nothing from them. A stock of
    /// `blocked` blocks the test. `suppressed` names each check of fixtures that
    /// a suppression of the test reaches.
    fn gather(
        &self,
        function: &str,
        named: Option<&str>,
        blocked: &[Changed],
        suppressed: &[String],
    ) -> (Option<Facts>, Result<(), Error>, Met) {
        let (own, met) = self
            .watch
            .case(|case| self.call(case, function, named, blocked, suppressed));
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
    /// The load raised, or the watch refused it. An internal error when the
    /// module caught a panic and the panic hook noted it. A later call names the
    /// module that did not load.
    fn load(&mut self, module: &Module, starts: impl FnOnce()) -> Result<(), Error> {
        let read = module.path.at(&self.folders.root);
        self.path = Some(read.clone());
        self.seed_load(module)?;
        let py = self.py;
        let (own, met) = self
            .watch
            .load(&read, module.suppressing_load_warnings, || {
                let shown = module.path.as_path();
                purba_assertion::load_shown(
                    py,
                    &read,
                    shown,
                    &module.rewrite,
                    &self.folders.pythonpath,
                    starts,
                )
                .map_err(|err| error(&err))
            });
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
        function: &str,
        named: Option<&str>,
        blocked: &[Changed],
        suppressed: &[String],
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
        let built = case.around(step, || self.build(case, &test, named, blocked, suppressed));
        let (inputs, stocks) = match built {
            ControlFlow::Continue(built) => built,
            ControlFlow::Break(given) => return given,
        };
        case.keeps(inputs.suppressed);
        around::keep(py, &stocks, self.folders);
        let call = CaseStep::Call {
            test: &test,
            before: tested.first_expectation().unwrap_or(usize::MAX),
        };
        let mut landed = false;
        let watched = case.around(call, || {
            let mut watched = loaded.watch(&READERS, || {
                let (called, inside) = interrupt::starting(py, || {
                    std::panic::catch_unwind(AssertUnwindSafe(|| {
                        purba_kit::tester(py, || test.call(&inputs.args, Some(&inputs.kwargs)))
                    }))
                });
                landed = inside;
                Ok(called)
            });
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
        case.around(CaseStep::LetGo, || {
            drop((result, unread, raised, ended));
            around::let_go();
        });
        landed |= case.around(CaseStep::Undo, || self.undo(stocks));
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
        if let Some((index, words)) = READERS.not_back() {
            let words = format!("{} {words}", tested.text(index));
            case.keeps(vec![("temporary-directory-changed-in-reading", words)]);
        }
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
        (Ok(Some(facts)), landed)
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
        named: Option<&str>,
        blocked: &[Changed],
        suppressed: &[String],
    ) -> ControlFlow<Given, (purba_fixtures::Inputs<'py>, purba_fixtures::Stocks)> {
        let bound = match self.case(named) {
            Ok(bound) => bound,
            Err(error) => return ControlFlow::Break((Err(error), case.interrupted())),
        };
        let undoing = self.undoing();
        let suppressed: Vec<&str> = suppressed.iter().map(String::as_str).collect();
        let (started, _) = interrupt::starting(self.py, || {
            let bound = bound.as_ref().map(|(name, object)| (*name, object));
            purba_fixtures::inputs(test, bound, blocked, &suppressed, &undoing)
        });
        let Some((built, stocks)) = started else {
            return ControlFlow::Break((Ok(None), true));
        };
        let given = if case.interrupted() {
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
            calls: Box::new(move |name, function| {
                READERS.tell(pid(), &Message::Takes(fixture_of(&name).to_owned()));
                watch::calls(py, name, function)
            }),
        }
    }

    /// What the undo of the test's stocks gave, once.
    fn undone(&self) -> purba_fixtures::Undone {
        std::mem::take(&mut self.undone.borrow_mut())
    }

    /// Runs `function` of the module that `load` loaded again, with the
    /// inputs of its case `named` when it has one, as a replay of the
    /// expectation at `index`, which `reads` that one alone or after each one
    /// before it. It builds the stocks again, and `REPLAYS` keeps them. At that
    /// expectation, or when the call ends before it, `REPLAYS` undoes them,
    /// sends what the replay read and ends the process. It returns when the
    /// first interrupt landed before the call.
    ///
    /// # Errors
    ///
    /// The module did not load, or has no `function`, or binds no `named`. Or
    /// the build of the inputs stopped, and the error is the one that
    /// [`Worker::build`] gives.
    fn replay(
        &self,
        function: &str,
        named: Option<&str>,
        index: usize,
        reads: Reads,
    ) -> Result<(), Error> {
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
            around::keep(py, &stocks, self.folders);
            REPLAYS.keep(&test, stocks, self.folders);
            let inputs = built?;
            watch::put_filters_back(py);
            // A fixture can catch the interrupt.
            if !interrupt::came(py) {
                drop(loaded.replay(&REPLAYS, index, reads, || {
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

    use purba_assertion::{Alone, Ends, Reached, Readers, Stop, Verdict};
    use pyo3::Python;

    use super::directory::{self, First, Of};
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
    // share the pid that `process` keeps, and can run at once.
    #[test]
    fn the_process_that_forks_a_reader_gets_its_verdict_and_forgets_its_pid() {
        let (mut told, frames) = std::io::pipe().expect("a pipe opens");
        let directory = directory::make().expect("purba makes a directory");
        let first = First::copy(&directory).expect("purba copies the directory");
        READERS.hold(pid(), &File::from(OwnedFd::from(frames)), &directory);
        Python::initialize();
        let alone = Python::attach(|py| match read(py, 1..2, Some(&first)) {
            Alone::Reader(_) => READERS.end(&Reached::Refused),
            alone => alone,
        });
        let taken = Python::attach(|py| {
            let hook = c"import os
left = [1]
os.register_at_fork(after_in_parent=lambda: left and left.pop() and os.waitpid(-1, 0))";
            py.run(hook, None, None).expect("the hook registers");
            match read(py, 2..3, Some(&first)) {
                Alone::Reader(_) => READERS.end(&Reached::Refused),
                alone => alone,
            }
        });
        directory::remove(&directory, Of::Case).expect("purba removes the directory");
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
            Alone::Read(vec![(1, Verdict::Refused)], None),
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
        watch::start();
        // Not a file: another test of this process can hold the same one, at the
        // number that this test then gets, and it counts as held before.
        let _held = std::io::pipe().expect("a pipe opens");
        let alone = Python::attach(
            |py| match READERS.alone(py, 1..3).expect("the threads list") {
                Alone::Reader(_) => READERS.end(&Reached::Raises(None)),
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
