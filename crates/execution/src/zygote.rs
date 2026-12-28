//! purba's side of the zygote. The zygote is a process that purba forks for one
//! module. It loads the module once, then forks a process for each test that
//! purba names to it. Each process writes what it found to purba as frames, on
//! one pipe. The code that runs in those processes is in `forked.rs`.
//!
//! When a Python thread other than the main one is alive after the load, or the
//! load left a file descriptor or a shared mapping that the zygote did not hold
//! before it, the zygote forks no test. purba then forks a zygote that loads
//! nothing, and each test's process loads the module before its test.

use std::fs::File;
use std::io::{self, ErrorKind};
use std::os::fd::OwnedFd;
use std::sync::OnceLock;

use purba_assertion::Verdict;
use purba_fixtures::Changed;

use crate::facts::{Called, Facts};
use crate::fork::{Forked, fork, gone, hold, lost, wait};
use crate::forked;
use crate::frame::Message;
use crate::interrupt::Window;
use crate::order::{Case, Decided, Refusal};
use crate::{Error, Module, Outcome, Purba, Suppressed, interrupt, outcome};

/// A zygote that purba forked, seen from purba. A dropped zygote ends, and
/// purba waits for it.
pub struct Zygote {
    pid: libc::pid_t,
    /// PROTOTYPE (#1903): gives the wait status, when a holder forked the zygote.
    status: Option<File>,
    tests: Option<File>,
    // PROTOTYPE (#1802): one pipe of frames for each slot; `slot` names the one read now.
    frames: Vec<File>,
    slot: usize,
    /// The wait status of the zygote, once purba reaped it.
    reaped: Option<libc::c_int>,
    /// Whether the line of the last case names the end of the module's
    /// process.
    named: bool,
    held: Texts,
}

/// PROTOTYPE: what purba holds of what the zygote and its children write.
#[derive(Default)]
struct Texts {
    load: Option<File>,
    /// Whether CPython wrote a text of its own in the load.
    spoke: bool,
    case: Option<crate::held::Holding>,
    replay: Option<crate::held::Holding>,
}

/// The end of the module's process, which a case met: its error, and whether
/// the line of the case names it.
#[derive(Debug)]
pub struct End {
    pub error: Error,
    pub named: bool,
}

/// What `Purba::zygote` gives for a module.
pub enum Started {
    /// The zygote, and the error of each thread that the load took.
    Loaded(Zygote, Vec<Error>),
    /// What stopped the module before its tests.
    Stopped(Stop),
    /// An interrupt is kept, so nothing loads.
    Unreached,
}

/// What `Zygote::run` gives for one test.
#[derive(Debug)]
pub enum Gave {
    /// The test ran.
    Ran(Ran),
    /// An interrupt is kept, so the test does not run.
    Unreached,
    /// The module's process ended at an earlier test, so the test does not run.
    Ended(End),
    /// The test takes a stock that an earlier case left changed or unchecked,
    /// so it does not run: the words that block it.
    Blocked(String),
}

/// A test that ran: its outcome, or the error in its place.
///
/// It also holds what its suppressions gave, the error of each thread, in the
/// order that the threads raised them, and each stock that its `restore` left
/// changed or unchecked.
#[derive(Debug)]
pub struct Ran {
    pub result: Result<Outcome, Error>,
    pub suppressed: Suppressed,
    pub threads: Vec<Thread>,
    pub changed: Vec<Changed>,
    /// PROTOTYPE: what the case wrote, when purba shows it.
    pub text: Vec<u8>,
}

/// What a test carries into its run.
///
/// It holds the name of each check that execution sees and that a suppression
/// of the test reaches, beside its reason, the reason of its known failure, if
/// any, and the name of its case, if any. It also holds each stock that an
/// earlier case left changed or unchecked.
#[derive(Debug, Default)]
pub struct Marks<'a> {
    pub suppressions: Vec<(&'a str, &'a str)>,
    pub known_failure: Option<&'a str>,
    pub case: Option<&'a str>,
    pub blocked: &'a [Changed],
}

/// The error of a thread's exception, beside the step that it charges. The
/// undo of a test's stocks gives its errors beside the test as `Test` too.
#[derive(Debug)]
pub enum Thread {
    /// The test that the test's process ran.
    Test(Error),
    /// The load of the module.
    Load(Error),
}

/// What a child of the zygote sent, up to its end: the facts of a test, the
/// verdict of a replay, the zygote's refusal to fork it or its word that a wait
/// of the module took it, each error that it sent or that a frame held, and
/// whether the first interrupt landed in its step, whether its undo gave a
/// project error, and each stock that its undo left changed or unchecked.
/// Its end is the wait status of the child, or the wait status of the module's
/// process, which ended first.
struct Sent {
    facts: Option<Facts>,
    verdict: Option<Verdict>,
    refused: Option<String>,
    taken: bool,
    errors: Vec<Error>,
    landed: bool,
    undo_raised: bool,
    changed: Vec<Changed>,
    end: Result<libc::c_int, libc::c_int>,
}

/// What `case` gives: what the test that ran gave, or the words that blocked
/// it.
enum Cased {
    Ran {
        result: Result<Outcome, Error>,
        suppressed: Suppressed,
        named: bool,
        changed: Vec<Changed>,
    },
    Blocked(String),
}

/// What the load of a zygote gave: its result, the error of each thread that
/// the load left, and whether each test's process loads the module again: a
/// thread alive after the load, or a file descriptor or a shared mapping that
/// the load left.
pub struct Load {
    pub result: Result<(), Error>,
    pub threads: Vec<Error>,
    pub reloads: bool,
}

/// What stopped a module before its tests: the error, and the error of each
/// thread that its load took.
#[derive(Debug)]
pub struct Stop {
    pub error: Error,
    pub threads: Vec<Error>,
    /// PROTOTYPE: what the module wrote as it loaded.
    pub text: Vec<u8>,
}

impl Purba<'_> {
    /// Forks the zygote that forks a process for each test of `module`. Gives
    /// the zygote and the error of each thread that the load took, or what
    /// stopped the module, or `Unreached` when purba's signal handler kept an
    /// interrupt before the fork.
    ///
    /// The zygote loads the module. When a Python thread is alive after the
    /// load, or the load left a file descriptor or a shared mapping, that
    /// zygote ends. A zygote that loads nothing then forks the processes. Each
    /// of them loads the module again before its test. When purba's signal
    /// handler kept an interrupt in the load, no zygote forks again, and it
    /// gives the zygote that ended.
    ///
    /// The module stops when a zygote cannot fork, when the load fails, or
    /// when a zygote ends before it is ready.
    #[must_use]
    pub fn zygote(&self, module: &Module) -> Started {
        if interrupt::kept(self.py) {
            return Started::Unreached;
        }
        crate::death::start(); // PROTOTYPE (#1874)
        // PROTOTYPE (#1903): a holder starts before the pipes of the module open. Else it
        // keeps their ends, and the zygote never reads the end of its asks.
        crate::turn::start(&[]);
        INHERITED.get_or_init(hold);
        crate::holder::ready(self);
        // An interrupt can land in a shared import, and the module's own load would run it again.
        if interrupt::kept(self.py) {
            return Started::Unreached;
        }
        let mut zygote = match self.forked(module, true) {
            Ok(zygote) => zygote,
            Err(error) => {
                return Started::Stopped(Stop {
                    error,
                    threads: Vec::new(),
                    text: Vec::new(),
                });
            }
        };
        let Load {
            result,
            threads,
            reloads,
        } = zygote.loaded();
        if let Err(error) = result {
            zygote.wait();
            let text = zygote.held.load.take().map(crate::held::text_of);
            return Started::Stopped(Stop {
                error,
                threads,
                text: text.unwrap_or_default(),
            });
        }
        // Once an interrupt is kept, `run` asks no zygote, so the ended one serves.
        if !reloads || interrupt::kept(self.py) {
            return Started::Loaded(zygote, threads);
        }
        let spoke = crate::held::take_spoke(zygote.pid);
        let first = zygote.held.load.take();
        drop(zygote);
        let stopped = |error, threads| {
            Started::Stopped(Stop {
                error,
                threads,
                text: Vec::new(),
            })
        };
        let mut zygote = match self.forked(module, false) {
            Ok(zygote) => zygote,
            Err(error) => return stopped(error, threads),
        };
        if spoke {
            zygote.held.load = first;
            zygote.held.spoke = true;
        }
        match zygote.loaded().result {
            Ok(()) => Started::Loaded(zygote, threads),
            Err(error) => stopped(error, threads),
        }
    }

    /// Forks a zygote for `module`. With `load`, the zygote loads the module
    /// once, and each test's process runs its test. Without it, each test's
    /// process loads the module, then runs its test.
    ///
    /// # Errors
    ///
    /// A project error when the operating system refused a pipe or the fork.
    fn forked(&self, module: &Module, load: bool) -> Result<Zygote, Error> {
        let fork_error = |error: io::Error| Error::project(format!("purba cannot fork: {error}"));
        let (tests_in, tests_out) = pipe().map_err(fork_error)?;
        let mut ins = Vec::new();
        let mut outs = Vec::new();
        // PROTOTYPE: one pipe more, the last, for each replay.
        for _ in 0..=slots() {
            let (frames_in, frames_out) = pipe().map_err(fork_error)?;
            ins.push(frames_in);
            outs.push(frames_out);
        }
        let inherited = *INHERITED.get_or_init(hold);
        // PROTOTYPE (#1808): the page of the terminal, and the file of the load.
        let fds: Vec<_> = ins.iter().map(std::os::fd::AsRawFd::as_raw_fd).collect();
        crate::turn::start(&fds);
        let written = crate::held::for_load();
        // PROTOTYPE: the zygote writes one byte for each ask: the place of its child.
        let (placed_in, placed_out) = pipe().map_err(fork_error)?;
        // PROTOTYPE (#1903): a holder that has libraries of the module forks its zygote.
        let raw = |fd: &OwnedFd| std::os::fd::AsRawFd::as_raw_fd(fd);
        let ends = crate::holder::Ends {
            tests: raw(&tests_in),
            placed: raw(&placed_out),
            written: written.as_ref().map(std::os::fd::AsRawFd::as_raw_fd),
            outs: outs.iter().map(raw).collect(),
        };
        let mut status = None;
        let forked = match crate::holder::zygote(self, load, &ends) {
            Some((pid, ends)) => {
                drop((tests_in, outs));
                status = Some(ends);
                Forked::Parent(pid)
            }
            None => match fork(self.py).map_err(fork_error)? {
                Forked::Child => {
                    crate::holder::stop();
                    drop(placed_in);
                    *forked::PLACE
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) =
                        Some(File::from(placed_out));
                    // PROTOTYPE: before anything of the module runs.
                    crate::held::start(self.py, written);
                    forked::zygote(
                        self,
                        module,
                        load,
                        true,
                        &inherited,
                        (tests_in, Some(tests_out)),
                        (ins, outs),
                    )
                }
                parent @ Forked::Parent(_) => {
                    drop((tests_in, outs));
                    parent
                }
            },
        };
        match forked {
            Forked::Child => unreachable!("PROTOTYPE: the child lives above"),
            Forked::Parent(pid) => {
                drop(placed_out);
                *PLACED
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) =
                    (Some(File::from(placed_in)), Vec::new());
                ASKED.store(0, std::sync::atomic::Ordering::SeqCst);
                interrupt::follow_zygote(pid);
                Ok(Zygote {
                    pid,
                    status,
                    tests: Some(File::from(tests_out)),
                    frames: ins.into_iter().map(File::from).collect(),
                    slot: 0,
                    reaped: None,
                    named: false,
                    held: Texts {
                        load: written,
                        ..Texts::default()
                    },
                })
            }
        }
    }
}

/// PROTOTYPE: whether the outcome of a case counts against the run.
fn counts(result: &Result<Outcome, Error>) -> bool {
    !matches!(
        result.as_ref().map(Outcome::kind),
        Ok(crate::Kind::Passed | crate::Kind::KnownFailure { .. } | crate::Kind::Skipped { .. })
    )
}

/// PROTOTYPE: whether purba runs a case again for the walk, and writes none of its output.
pub static QUIET: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// PROTOTYPE: how many asks reached the zygote that runs now.
static ASKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// PROTOTYPE: the pipe of places from the zygote, and each place read so far.
static PLACED: std::sync::Mutex<(Option<File>, Vec<u8>)> =
    std::sync::Mutex::new((None, Vec::new()));

/// PROTOTYPE: the place of the child of the ask at `index`, as the zygote wrote
/// it; `None` when the pipe ended.
fn placed(index: usize) -> Option<usize> {
    use std::io::Read;
    let mut placed = PLACED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (pipe, read) = &mut *placed;
    while read.len() <= index {
        let mut byte = [0u8];
        match pipe.as_mut().map(|pipe| pipe.read_exact(&mut byte)) {
            Some(Ok(())) => read.push(byte[0]),
            _ => return None,
        }
    }
    Some(usize::from(read[index]))
}

impl Zygote {
    /// PROTOTYPE: whether the test `function` takes a stock, as the zygote
    /// named after its load; true for each test when it named none.
    pub fn takes_stock(&self, function: &str) -> bool {
        static NAMED: std::sync::Mutex<Option<(libc::pid_t, Option<Vec<String>>)>> =
            std::sync::Mutex::new(None);
        let mut named = NAMED
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if named.as_ref().is_none_or(|(pid, _)| *pid != self.pid) {
            let file = crate::forked::stocks_file(self.pid);
            let read = std::fs::read_to_string(&file).ok();
            drop(std::fs::remove_file(file));
            let names = read.map(|text| text.lines().map(str::to_owned).collect());
            *named = Some((self.pid, names));
        }
        named
            .as_ref()
            .and_then(|(_, names)| names.as_ref())
            .is_none_or(|names| names.iter().any(|name| name == function))
    }

    /// PROTOTYPE: what the module wrote as it loaded, when an interrupt landed
    /// in the load, or CPython wrote in it.
    pub(crate) fn wrote_as_it_loaded(&mut self) -> Option<Vec<u8>> {
        let written = self.held.load.take()?;
        if crate::interrupted() {
            self.wait();
            return Some(crate::held::text_of(written));
        }
        if self.held.spoke || crate::held::take_spoke(self.pid) {
            return Some(crate::held::text_of(written));
        }
        crate::held::forget(&written);
        None
    }

    /// Reads what the load gave. A zygote that loads nothing gives a load that
    /// returned.
    ///
    /// A zygote that ends before its load ends gives a project error that names
    /// the signal or the exit code, unless the first interrupt arrived as it
    /// loaded.
    pub(crate) fn loaded(&mut self) -> Load {
        let mut load = Load {
            result: Ok(()),
            threads: Vec::new(),
            reloads: false,
        };
        let window = Window::open();
        let mut threads = Vec::new();
        let end = loop {
            match self.own(Thread::Load, &mut threads) {
                Ok(Message::Ready) => break None,
                Ok(Message::Reloads) => {
                    load.reloads = true;
                    break None;
                }
                Ok(Message::Loaded) => load.result = Ok(()),
                Ok(Message::Error(error)) => load.result = Err(error),
                Ok(_) => {}
                Err(end) => break Some(end),
            }
        };
        load.threads = threads
            .into_iter()
            .map(|(Thread::Test(error) | Thread::Load(error))| error)
            .collect();
        if let Some((unreadable, status)) = end {
            if let Some(error) = unreadable {
                load.result = Err(error);
            } else if load.result.is_ok() && !window.arrived() {
                load.result = Err(Error::project(lost(status, "its load ended")));
            }
        }
        load
    }

    /// Reads the next message that is the caller's own. On the way, it takes
    /// each message that every caller takes alike. They are an interrupt that
    /// a child kept, the pid of a test's process that the zygote forked, and
    /// the error of a thread. The error of a thread goes into `threads`, as the
    /// `Thread` of its step. A test's thread gets `running`, the step that runs:
    /// the load as the zygote loads, and the test in a case. A load's thread
    /// gets the load.
    ///
    /// When no message comes, it calls `abandon`. It then gives the error of
    /// the frame and the wait status. The error is `None` when the pipe ended
    /// or failed.
    fn own(
        &mut self,
        running: fn(Error) -> Thread,
        threads: &mut Vec<Thread>,
    ) -> Result<Message, (Option<Error>, libc::c_int)> {
        loop {
            match self.next() {
                Ok(Message::Kept(signum)) => interrupt::adopt(signum),
                Ok(Message::Forked(pid)) => {
                    if slots() == 1 {
                        interrupt::follow_test(pid);
                    }
                    // PROTOTYPE: the first child of a run is the case.
                    if self.held.case.is_none() {
                        self.held.case = crate::held::Holding::open(pid);
                        crate::turn::reads(pid);
                    } else {
                        self.held.replay = crate::held::Holding::open(pid);
                    }
                }
                Ok(Message::TestThread(text)) => threads.push(running(Error::project(text))),
                Ok(Message::LoadThread(text)) => {
                    threads.push(Thread::Load(Error::project(text)));
                }
                Ok(message) => return Ok(message),
                // PROTOTYPE (#1808): the other pipes still hold the cases that ended.
                Err(_) if crate::turn::killed() => return Err((None, 0)),
                Err(unreadable) => {
                    interrupt::follow_test(0);
                    return Err((unreadable, self.abandon()));
                }
            }
        }
    }

    /// Reads the next message from the zygote, a test's process or a replay.
    /// Gives an error when no message comes: the internal error of a frame that
    /// holds no message, or `None` when the pipe ended or failed. Either way, the
    /// reader then calls `abandon`, since no frame after it can be trusted.
    fn next(&mut self) -> Result<Message, Option<Error>> {
        match Message::read(&mut self.frames[self.slot]) {
            Ok(Some(read)) => read.map_err(Some),
            Ok(None) | Err(_) => Err(None),
        }
    }

    /// Closes the pipe of test names, reads each frame left until the pipe of
    /// frames ends, and waits for the zygote to end. Gives its wait status. A
    /// process that still writes frames then never waits on a full pipe.
    fn abandon(&mut self) -> libc::c_int {
        self.tests = None;
        // PROTOTYPE (#1802): drains slot by slot; a child that fills another slot's pipe meanwhile blocks.
        for frames in &mut self.frames {
            drop(io::copy(frames, &mut io::sink()));
        }
        self.wait()
    }

    /// Asks the zygote to fork a process for the test `function`, which
    /// carries `marks`. Reads the facts of its case, and the error of each
    /// thread that it found, beside the step that left the thread. When the
    /// facts name later expectations, it asks for a replay of each, and then
    /// decides the outcome and the warnings of the case in one order, with the
    /// readings alone that a test's process that forked its readers would
    /// have. The known failure then turns a case that failed or passed.
    ///
    /// The process can give `Interrupted` or an error in place of the outcome.
    /// A case with no outcome gives a project error when the module's process
    /// ended, else `Interrupted` when the first interrupt arrived as it ran,
    /// else `Raised`, which names the signal or the exit code of the test's
    /// process.
    ///
    /// When the module's process ends before each replay sent its reading, the
    /// case gets its end as a refusal, as when the zygote cannot fork a
    /// replay.
    ///
    /// It runs no test when purba's signal handler kept an interrupt, and
    /// gives `Unreached`. Else, once the module's process ended, it runs no
    /// test, and gives that end.
    ///
    /// A test that takes a stock of `marks.blocked` gives `Blocked` with its
    /// words, and its process builds nothing.
    pub fn run(&mut self, function: &str, marks: &Marks<'_>) -> Gave {
        let asked = self.ask_test(function, marks);
        self.take(0, asked, function, marks)
    }

    /// PROTOTYPE (#1802): the first half of `run`: asks the zygote to fork the
    /// test, and reads nothing. `take` reads its case later.
    pub fn ask_test(&mut self, function: &str, marks: &Marks<'_>) -> Asked {
        if crate::interrupted() {
            return Asked::Gave(Gave::Unreached);
        }
        if let Some(status) = self.reaped {
            return Asked::Gave(Gave::Ended(End {
                error: Error::project(gone(status)),
                named: self.named,
            }));
        }
        let test = Message::Test {
            function: function.to_owned(),
            case: marks.case.map(ToOwned::to_owned),
            blocked: marks.blocked.to_vec(),
            suppressed: marks
                .suppressions
                .iter()
                .filter(|(check, _)| purba_fixtures::SUPPRESSIBLE.contains(check))
                .map(|(check, _)| (*check).to_owned())
                .collect(),
        };
        Asked::Sent(
            self.ask(&test)
                .map(|()| ASKED.load(std::sync::atomic::Ordering::SeqCst) - 1),
        )
    }

    /// PROTOTYPE (#1802): the second half of `run`: reads the case of a test
    /// that `ask_test` asked for, from the pipe of `slot`.
    pub fn take(&mut self, slot: usize, asked: Asked, function: &str, marks: &Marks<'_>) -> Gave {
        let asked = match asked {
            Asked::Gave(gave) => return gave,
            Asked::Sent(asked) => asked,
        };
        let _ = slot;
        let mut threads = Vec::new();
        let cased = match asked {
            Ok(index) => {
                let place = placed(index);
                // PROTOTYPE (#1807): the zygote read no ask after an interrupt.
                if place.is_none() && crate::death::stopped() != 0 {
                    return Gave::Unreached;
                }
                self.slot = place.unwrap_or(0);
                self.case(function, marks, &mut threads)
            }
            Err(status) => Cased::Ran {
                result: Err(Error::project(gone(status))),
                suppressed: Suppressed::default(),
                named: true,
                changed: Vec::new(),
            },
        };
        self.held.replay = None;
        let written = self.held.case.take();
        match cased {
            Cased::Ran {
                result,
                suppressed,
                named,
                changed,
            } => {
                self.named = named;
                // PROTOTYPE: only a case that counts against the run shows.
                let shown = counts(&result)
                    || !threads.is_empty()
                    || crate::held::shows()
                    || written.as_ref().is_some_and(crate::held::Holding::spoke);
                let text = written.filter(|_| shown).map(crate::held::Holding::take);
                Gave::Ran(Ran {
                    result,
                    suppressed,
                    threads,
                    changed,
                    text: text.unwrap_or_default(),
                })
            }
            Cased::Blocked(words) => {
                self.named = false;
                Gave::Blocked(words)
            }
        }
    }

    /// Reads the case of the test `function`, which the zygote forked, and
    /// asks for its replays. Gives what `order` decides from all that the case
    /// met: the outcome or what takes its place, what the suppressions of the
    /// case gave, whether the end of the module's process took the place of
    /// the outcome, and each stock that its undo or the undo of a replay left
    /// changed or unchecked. A case whose undo raised or left a stock changed
    /// gets no replay, since a replay would open a stock that the undo did not
    /// put back. Gives the words that blocked a test, which never ran.
    fn case(&mut self, function: &str, marks: &Marks<'_>, threads: &mut Vec<Thread>) -> Cased {
        let window = Window::open();
        let Sent {
            facts,
            taken,
            mut errors,
            landed,
            undo_raised,
            mut changed,
            end,
            ..
        } = self.sent(threads, None);
        if let Some(Facts {
            called: Called::Blocked(words),
            ..
        }) = facts
        {
            return Cased::Blocked(words);
        }
        if facts.is_none() && errors.is_empty() && taken {
            errors.push(Error::project(REAPED.to_owned()));
        }
        let mut case = Case {
            facts,
            errors,
            landed,
            arrived: false,
            end,
            refusal: None,
        };
        // PROTOTYPE (#1808): a second interrupt killed this case before its end,
        // or before the replay that its outcome needs.
        let killed = crate::turn::killed();
        if killed && (case.end.is_err() || !case.later().is_empty()) {
            case.landed = true;
            case.end = Ok(0);
            case.errors.clear();
        }
        if !killed && !undo_raised && changed.is_empty() {
            changed = self.replays(function, marks.case, &mut case, threads);
        }
        case.arrived = window.arrived();
        let Decided {
            own,
            suppressed,
            ended,
        } = crate::order::order(case, &marks.suppressions);
        Cased::Ran {
            result: crate::order::marked(own, marks.known_failure).map(outcome),
            suppressed,
            named: ended,
            changed,
        }
    }

    /// Writes `message` to the zygote. When the zygote no longer reads, it
    /// waits for it, and gives its wait status.
    fn ask(&mut self, message: &Message) -> Result<(), libc::c_int> {
        let asked = self.tests.as_mut().map_or_else(
            || Err(ErrorKind::BrokenPipe.into()),
            |tests| message.write(tests),
        );
        asked.map_err(|_| self.wait())?;
        ASKED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }

    /// Reads what a child of the zygote sends, until it ends. The test owns
    /// each thread that the child's test left, and each line of the undo of
    /// the child's stocks. `row` goes directly under each line that a replay
    /// sends.
    fn sent(&mut self, threads: &mut Vec<Thread>, row: Option<&str>) -> Sent {
        let mut sent = Sent {
            facts: None,
            verdict: None,
            refused: None,
            taken: false,
            errors: Vec::new(),
            landed: false,
            undo_raised: false,
            changed: Vec::new(),
            end: Ok(0),
        };
        sent.end = loop {
            match self.own(Thread::Test, threads) {
                Ok(Message::Ended(status)) => {
                    interrupt::follow_test(0);
                    break Ok(status);
                }
                Ok(Message::Facts(found)) => sent.facts = Some(*found),
                Ok(Message::Verdict(verdict)) => sent.verdict = Some(verdict),
                Ok(Message::Refused(words)) => sent.refused = Some(words),
                Ok(Message::Taken) => sent.taken = true,
                Ok(Message::Interrupted) => sent.landed = true,
                Ok(Message::Error(error)) => sent.errors.push(error),
                Ok(Message::UndoRaised) => sent.undo_raised = true,
                Ok(Message::Beside { words, frame }) => {
                    let error = Error::project(words).raised_in(frame);
                    threads.push(Thread::Test(with_row(error, row)));
                }
                Ok(Message::Changed(changed)) => sent.changed.push(changed),
                Ok(_) => {}
                Err((unreadable, status)) => {
                    sent.errors.extend(unreadable);
                    break Err(status);
                }
            }
        };
        sent
    }

    /// Asks the zygote for a replay of `function` for each of `case.later()`,
    /// in order, and puts each verdict in the record of its expectation. When
    /// the zygote cannot fork a replay, the module's process ends before a
    /// replay sent its reading, or a wait of the module took a replay that sent
    /// no verdict, it puts the refusal in the case and asks for no later
    /// replay, as a test's process does when it cannot fork a reader.
    /// When a replay sends an error or a frame holds no message, it adds the
    /// error to the case. When an interrupt lands during the replays, the case
    /// has `landed`. Either of these two keeps no verdict, and asks for no
    /// later replay. A replay whose undo gave a project error keeps its
    /// verdict, and asks for no later replay. Each error and each line of an
    /// undo that a replay gives names the expectation that it read, on the row
    /// under it.
    /// Gives each stock that the undo of a replay left changed or unchecked.
    fn replays(
        &mut self,
        function: &str,
        named: Option<&str>,
        case: &mut Case,
        threads: &mut Vec<Thread>,
    ) -> Vec<Changed> {
        let later = case.later();
        let window = Window::open();
        let mut alone = Vec::new();
        let mut refusal = None;
        let mut changed = Vec::new();
        for (index, text) in later {
            let (replayed, undo_raised, left) = self.replay(function, named, index, &text, threads);
            changed.extend(left);
            let replayed = match replayed {
                Ok(replayed) => replayed,
                Err(error) => {
                    case.errors.push(error);
                    return changed;
                }
            };
            if window.arrived() {
                case.landed = true;
                return changed;
            }
            match replayed {
                Ok(verdict) => alone.push((index, verdict)),
                Err(refused) => {
                    refusal = Some(refused);
                    break;
                }
            }
            if undo_raised {
                break;
            }
        }
        if let Some(facts) = case.facts.as_mut() {
            for (index, verdict) in alone {
                if let Some(owed) = facts
                    .expectations
                    .iter_mut()
                    .find(|owed| owed.index == index)
                {
                    owed.alone = Some(verdict);
                }
            }
        }
        case.refusal = refusal;
        changed
    }

    /// Asks the zygote for one replay of `function` that reads the expectation
    /// at `index` alone, and gives its verdict, or a refusal: the zygote could
    /// not fork it, the module's process ended before its verdict came, or a
    /// wait of the module took it before its verdict came. A replay that ends
    /// with no verdict gives `Raises`. In place of these, it gives the error
    /// that the replay sent, or the error of a frame that holds no message.
    /// Also says whether its undo gave a project error, and gives each stock
    /// that the undo left changed or unchecked. The error and each line of the
    /// undo get a row that names the expectation by its `text`.
    fn replay(
        &mut self,
        function: &str,
        named: Option<&str>,
        index: usize,
        text: &str,
        threads: &mut Vec<Thread>,
    ) -> (Result<Result<Verdict, Refusal>, Error>, bool, Vec<Changed>) {
        let row = format!("as purba read {text} alone");
        let replay = Message::Replay {
            function: function.to_owned(),
            case: named.map(ToOwned::to_owned),
            index,
        };
        if let Err(status) = self.ask(&replay) {
            return (Ok(Err(Refusal::End(status))), false, Vec::new());
        }
        // PROTOTYPE: a replay reads the place that the zygote gave it.
        self.slot = placed(ASKED.load(std::sync::atomic::Ordering::SeqCst) - 1).unwrap_or(0);
        let Sent {
            verdict,
            refused,
            taken,
            mut errors,
            undo_raised,
            changed,
            end,
            ..
        } = self.sent(threads, Some(&row));
        if let Some(error) = errors.pop() {
            return (Err(with_row(error, Some(&row))), undo_raised, changed);
        }
        let replayed = match (taken, refused, verdict, end) {
            (true, _, Some(verdict), _) | (false, None, Some(verdict), _) => Ok(verdict),
            (true, _, None, _) => Err(Refusal::Taken(text.to_owned())),
            (false, Some(refused), _, _) => Err(Refusal::Fork(refused)),
            (false, None, None, Ok(_)) => Ok(Verdict::Raises),
            (false, None, None, Err(status)) => Err(Refusal::End(status)),
        };
        (Ok(replayed), undo_raised, changed)
    }

    /// Closes the pipe of test names, and waits for the zygote to end. Gives
    /// its wait status. Once it reaped the zygote, it gives that status again.
    fn wait(&mut self) -> libc::c_int {
        self.tests = None;
        if let Some(status) = self.reaped {
            return status;
        }
        // Only a pid that is no child, as a stand-in zygote of the tests has, fails the wait.
        let status = match self.status.take() {
            Some(ends) => crate::holder::status(ends), // PROTOTYPE (#1903)
            None => wait(self.pid).unwrap_or(0),
        };
        self.reaped = Some(status);
        interrupt::follow_zygote(0);
        crate::death::reaped(); // PROTOTYPE (#1874)
        status
    }
}

impl Drop for Zygote {
    /// Tells the zygote that no test is left, and waits for it to end.
    fn drop(&mut self) {
        self.wait();
    }
}

/// `error`, with `row` above the lines under it, when `row` holds one.
fn with_row(error: Error, row: Option<&str>) -> Error {
    let Some(row) = row else {
        return error;
    };
    let lines = error
        .frame()
        .map_or_else(|| row.to_owned(), |lines| format!("{row}\n{lines}"));
    error.raised_in(Some(lines))
}

/// PROTOTYPE (#1802): what `ask_test` gives: whether the ask reached the
/// zygote, or what the test gives with no ask.
pub enum Asked {
    Sent(Result<usize, libc::c_int>),
    Gave(Gave),
}

/// PROTOTYPE (#1802): how many cases one zygote runs side by side, from
/// `PURBA_PROTO_CASES`; 1 when unset.
pub(crate) fn slots() -> usize {
    static SLOTS: OnceLock<usize> = OnceLock::new();
    *SLOTS.get_or_init(|| {
        std::env::var("PURBA_PROTO_CASES")
            .ok()
            .and_then(|n| n.parse().ok())
            .filter(|n| *n > 0)
            .unwrap_or(1)
    })
}

/// A pipe whose ends a process closes as it runs another program.
fn pipe() -> io::Result<(OwnedFd, OwnedFd)> {
    let (read, write) = io::pipe()?;
    Ok((read.into(), write.into()))
}

/// The project error of a test whose process a wait of its module took before
/// the process sent its facts or an error.
const REAPED: &str = "[reaped] a wait in the module took the test's process that purba forked; \
                      leave purba's children unwaited";

/// The action of `SIGCHLD` that purba's own process started with, which each
/// zygote puts back. purba's own process keeps the default from its first
/// zygote on, since Linux keeps an ignored `SIGCHLD` across `exec`, which
/// POSIX leaves to each system:
/// <https://pubs.opengroup.org/onlinepubs/9799919799/functions/exec.html>
static INHERITED: OnceLock<libc::sigaction> = OnceLock::new();

/// PROTOTYPE (#1903): the same, for a zygote that a holder forks.
pub(crate) fn inherited() -> libc::sigaction {
    *INHERITED.get_or_init(hold)
}

#[cfg(test)]
#[expect(
    clippy::disallowed_methods,
    reason = "a test of the zygote runs each step that hand runs"
)]
mod tests {
    use super::*;

    use std::io::Write;
    use std::sync::mpsc;
    use std::time::Duration;

    use crate::Kind;
    use crate::facts::Expectation;
    use crate::frame::tests::holding_no_message;

    #[test]
    fn each_end_of_the_zygotes_pipe_closes_as_a_process_runs_another_program() {
        use std::os::fd::AsRawFd;
        let (read, write) = pipe().expect("a pipe opens");
        for (end, name) in [(&read, "read"), (&write, "write")] {
            // SAFETY: `end` is an open descriptor, and `F_GETFD` only reads its flags.
            let flags = unsafe { libc::fcntl(end.as_raw_fd(), libc::F_GETFD) };
            assert!(flags >= 0, "fcntl reads the flags of the {name} end");
            assert_ne!(
                flags & libc::FD_CLOEXEC,
                0,
                "the {name} end closes as a process runs another program"
            );
        }
    }

    /// What a run of the case `test_one` gave, and how to end it.
    struct Ran {
        /// The outcome, or the `Debug` text of the error.
        outcome: Result<Kind, String>,
        /// Hears when the sender of the frames ends, and holds the pipe of
        /// frames that it hands over.
        sent: mpsc::Receiver<Option<File>>,
        /// Lets the `Zygote` drop.
        release: mpsc::Sender<()>,
    }

    /// The outcome of a test that `Zygote::run` ran, or the `Debug` text of
    /// its error.
    fn outcome_of(gave: Gave) -> Result<Kind, String> {
        match gave {
            Gave::Ran(ran) => ran
                .result
                .map(|outcome| outcome.kind().clone())
                .map_err(|error| format!("{error:?}")),
            other => panic!("the test runs: {other:?}"),
        }
    }

    /// Runs the case `test_one` on `frames`, as `Zygote::run` reads them.
    ///
    /// A thread stands in for the zygote and the test's process. It writes
    /// each frame, then holds the pipe of frames open until the pipe of test
    /// names closes, as a zygote does. The `Zygote` lives on after the run, as
    /// `hand` keeps it for the next test, until `release` drops. A run that
    /// waits for a frame that does not come fails the case after 10 seconds.
    fn run_on(frames: Vec<Vec<u8>>) -> Ran {
        run_ending(frames, Ends::Never)
    }

    /// Runs the case `test_one` on `frames`, as `run_on` does, from a stand-in
    /// that ends as `ends` says.
    fn run_ending(frames: Vec<Vec<u8>>, ends: Ends) -> Ran {
        let (mut zygote, sent) = zygote_on(frames, ends);
        let (done, outcome) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        std::thread::spawn(move || {
            drop(done.send(outcome_of(zygote.run("test_one", &Marks::default()))));
            released.recv().ok();
        });
        let outcome = outcome
            .recv_timeout(Duration::from_secs(10))
            .expect("the run returns without a frame that does not come");
        Ran {
            outcome,
            sent,
            release,
        }
    }

    /// When the stand-in for the zygote and the test's process ends, as its
    /// pipes show it.
    enum Ends {
        /// Never: it holds the pipe of frames open until the pipe of test
        /// names closes, as a zygote does.
        Never,
        /// Before the ask for a replay: it reads the ask for the case, closes
        /// the pipe of test names, writes each frame, and hands the pipe of
        /// frames to the receiver, which holds it open, as a process that the
        /// test forked can. The ask for a replay then fails, and a read for a
        /// frame waits.
        BeforeTheReplay,
        /// After its frames: it closes the pipe of frames after the last
        /// frame, and reads each ask until the pipe of test names closes. A
        /// read for a frame of the replay then finds the end.
        AfterItsFrames,
        /// Before the ask for the case: it closes both pipes, and writes no
        /// frame, as a zygote that died between two tests does. Once the
        /// receiver hears it end, the ask for the case fails.
        BeforeTheAsk,
    }

    /// A `Zygote` of the module `test_one.py` that reads `frames`, and a
    /// receiver that hears when their sender ends, and holds the pipe of
    /// frames that it hands over.
    ///
    /// A thread stands in for the zygote and the test's process. It writes
    /// each frame, and ends as `ends` says.
    fn zygote_on(frames: Vec<Vec<u8>>, ends: Ends) -> (Zygote, mpsc::Receiver<Option<File>>) {
        let (frames_in, frames_out) = pipe().expect("a pipe opens");
        let (tests_in, tests_out) = pipe().expect("a pipe opens");
        let (sender_done, sent) = mpsc::channel();
        std::thread::spawn(move || {
            let mut asks = File::from(tests_in);
            let mut sending = File::from(frames_out);
            let mut write_each = || {
                for frame in &frames {
                    if sending.write_all(frame).is_err() {
                        break;
                    }
                }
            };
            let held = match ends {
                Ends::Never => {
                    write_each();
                    drop(io::copy(&mut asks, &mut io::sink()));
                    drop(sending);
                    None
                }
                Ends::BeforeTheReplay => {
                    drop(Message::read(&mut asks));
                    drop(asks);
                    write_each();
                    Some(sending)
                }
                Ends::AfterItsFrames => {
                    write_each();
                    drop(sending);
                    drop(io::copy(&mut asks, &mut io::sink()));
                    None
                }
                Ends::BeforeTheAsk => {
                    drop(asks);
                    drop(sending);
                    None
                }
            };
            sender_done.send(held).ok();
        });
        let zygote = Zygote {
            // No child has this pid, so a wait for it returns at once.
            pid: libc::pid_t::MAX,
            status: None,
            tests: Some(File::from(tests_out)),
            frames: vec![File::from(frames_in)],
            slot: 0,
            reaped: None,
            named: false,
            held: Texts::default(),
        };
        (zygote, sent)
    }

    /// Replays the expectation at index 1 of `test_one` on `frames`. It gives
    /// the `Debug` text of the verdict or the error, beside the `Debug` text of
    /// each `Thread`. A replay that waits for a frame that does
    /// not come fails the case after 10 seconds.
    fn replay_on(frames: Vec<Vec<u8>>) -> (Result<String, String>, Vec<String>) {
        let (mut zygote, _sent) = zygote_on(frames, Ends::Never);
        let (done, replayed) = mpsc::channel();
        std::thread::spawn(move || {
            let mut threads = Vec::new();
            let (replayed, _, _) =
                zygote.replay("test_one", None, 1, "assert x == 1", &mut threads);
            let verdict = replayed
                .map(|verdict| format!("{:?}", verdict.map_err(|refused| refused.words())))
                .map_err(|error| format!("{error:?}"));
            let threads = threads
                .iter()
                .map(|thread| format!("{thread:?}"))
                .collect::<Vec<_>>();
            drop(done.send((verdict, threads)));
        });
        replayed
            .recv_timeout(Duration::from_secs(10))
            .expect("the replay returns without a frame that does not come")
    }

    #[test]
    fn a_replay_charges_each_thread_to_its_owner_and_reads_its_verdict() {
        let frames = vec![
            frame_of(&Message::Forked(0)),
            frame_of(&Message::TestThread("of the test".to_owned())),
            frame_of(&Message::LoadThread("of the load".to_owned())),
            frame_of(&Message::Verdict(Verdict::Holds)),
            frame_of(&Message::Ended(0)),
        ];
        let (verdict, threads) = replay_on(frames);
        assert_eq!(
            verdict,
            Ok(format!("{:?}", Ok::<_, String>(Verdict::Holds))),
            "a replay that sends that its expectation holds reads that it holds"
        );
        assert_eq!(
            threads,
            vec![
                format!(
                    "{:?}",
                    Thread::Test(Error::project("of the test".to_owned()))
                ),
                format!(
                    "{:?}",
                    Thread::Load(Error::project("of the load".to_owned()))
                ),
            ],
            "a replay charges a test's thread to the test, and a load's thread to the module, \
             as a case does"
        );
    }

    #[test]
    fn a_frame_that_holds_no_message_ends_the_replay_with_its_error() {
        let (no_message, error) = holding_no_message();
        let (verdict, threads) = replay_on(vec![no_message]);
        assert_eq!(
            verdict,
            Err(rowed(error)),
            "the internal error, under the row of its expectation, takes the place of the \
             verdict, as it does for a case"
        );
        assert!(threads.is_empty(), "no thread is charged: {threads:?}");
    }

    /// The bytes of the frame of `message`.
    fn frame_of(message: &Message) -> Vec<u8> {
        let mut pipe = Vec::new();
        message.write(&mut pipe).expect("a Vec takes the write");
        pipe
    }

    /// The record of the expectation at `index`, whose text is
    /// `assert x == <index>`, which no process read.
    fn unread(index: usize) -> Expectation {
        Expectation::unread(index, &format!("assert x == {index}"))
    }

    /// The record of the expectation at `index`, which held in order.
    fn held_at(index: usize) -> Expectation {
        Expectation {
            in_order: Some(true),
            ..unread(index)
        }
    }

    /// `expectation`, which a replay must read alone.
    fn owed(expectation: Expectation) -> Expectation {
        Expectation {
            replay: true,
            ..expectation
        }
    }

    /// The `Debug` text of `error` of the replay of the expectation at index 1,
    /// with the row that names it.
    fn rowed(error: Error) -> String {
        format!(
            "{:?}",
            with_row(error, Some("as purba read assert x == 1 alone"))
        )
    }

    /// The facts of a case whose one expectation held, so that it passed.
    fn passed() -> Message {
        Message::Facts(Box::new(Facts {
            expectations: vec![held_at(1)],
            stated: true,
            ..Facts::default()
        }))
    }

    #[test]
    fn a_case_skips_a_message_that_comes_out_of_its_turn() {
        let frames = vec![
            frame_of(&passed()),
            frame_of(&Message::Ready),
            frame_of(&Message::Loaded),
            frame_of(&Message::Ended(0)),
        ];
        assert_eq!(
            run_on(frames).outcome,
            Ok(Kind::Passed),
            "a message of the load, after the outcome of a case, changes nothing"
        );
    }

    #[test]
    fn a_frame_that_holds_no_message_ends_the_case_with_its_error() {
        let (no_message, error) = holding_no_message();
        let frames = vec![frame_of(&passed()), no_message];
        assert_eq!(
            run_on(frames).outcome,
            Err(format!("{error:?}")),
            "the internal error takes the place of the outcome, and the run waits for no \
             frame that its process does not send"
        );
    }

    #[test]
    fn a_frame_that_holds_no_message_reads_each_frame_after_it() {
        // More than a pipe holds: a sender that nobody reads waits on it.
        let after = frame_of(&Message::TestThread("x".repeat(1024)));
        let (no_message, error) = holding_no_message();
        let frames = std::iter::once(no_message)
            .chain(std::iter::repeat_n(after, 256))
            .collect();
        let ran = run_on(frames);
        assert_eq!(
            ran.outcome,
            Err(format!("{error:?}")),
            "the internal error takes the place of the outcome"
        );
        assert!(
            ran.sent.recv_timeout(Duration::from_secs(10)).is_ok(),
            "the run reads each frame after it, so its sender never waits on a full pipe"
        );
        drop(ran.release);
    }

    /// The words of a fork that the operating system refused.
    const REFUSAL: &str = "purba cannot fork to read an expectation alone: EAGAIN";

    /// The frames of a test's process that sent `facts`, and ended.
    fn case(facts: Facts) -> [Vec<u8>; 2] {
        [
            frame_of(&Message::Facts(Box::new(facts))),
            frame_of(&Message::Ended(0)),
        ]
    }

    /// The frames that the zygote sends when it cannot fork a replay.
    fn refused_replay() -> [Vec<u8>; 2] {
        [
            frame_of(&Message::Refused(REFUSAL.to_owned())),
            frame_of(&Message::Ended(0)),
        ]
    }

    /// The frames of a replay that sends `verdict`, and ends.
    fn replayed(verdict: Verdict) -> [Vec<u8>; 3] {
        [
            frame_of(&Message::Forked(0)),
            frame_of(&Message::Verdict(verdict)),
            frame_of(&Message::Ended(0)),
        ]
    }

    /// The line that `order` gives for `facts`, when a test's process with no
    /// thread alive sent them, as `Ran::outcome` holds it.
    fn forked(facts: &Facts) -> Result<Kind, String> {
        crate::order::order(Case::of(facts.clone()), &[])
            .own
            .map_err(|error| format!("{error:?}"))
    }

    /// The facts of a case whose call raised after its first expectation held.
    fn raised() -> Facts {
        Facts {
            called: crate::facts::Called::Raised {
                exception: "ValueError: boom".to_owned(),
                notes: vec![],
                whence: None,
                assertion: false,
            },
            expectations: vec![held_at(0)],
            stated: true,
            ..Facts::default()
        }
    }

    #[test]
    fn a_replay_that_the_zygote_cannot_fork_leaves_the_case_to_the_order() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(unread(1)), owed(unread(2))],
            ..raised()
        };
        let frames = case(sent).into_iter().chain(refused_replay()).collect();
        let ran = run_on(frames);
        let without_a_thread = Facts {
            refused: Some(REFUSAL.to_owned()),
            ..raised()
        };
        assert_eq!(
            ran.outcome,
            forked(&without_a_thread),
            "a case that raised gives raised, as it does when no thread is alive"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_that_the_zygote_cannot_fork_gives_its_refusal_at_the_step_of_a_fork() {
        let held = Facts {
            expectations: vec![held_at(0)],
            stated: true,
            ..Facts::default()
        };
        let sent = Facts {
            expectations: vec![held_at(0), owed(unread(1))],
            ..held.clone()
        };
        let frames = case(sent).into_iter().chain(refused_replay()).collect();
        let ran = run_on(frames);
        let without_a_thread = Facts {
            refused: Some(REFUSAL.to_owned()),
            ..held
        };
        assert_eq!(
            ran.outcome,
            forked(&without_a_thread),
            "a case that would pass gives the refusal as a project error, as it does when no \
             thread is alive"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_that_the_zygote_cannot_fork_keeps_each_verdict_before_it() {
        let held = Facts {
            expectations: vec![held_at(0), held_at(1), held_at(2)],
            stated: true,
            ..Facts::default()
        };
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1)), owed(held_at(2))],
            ..held.clone()
        };
        let frames = case(sent)
            .into_iter()
            .chain(replayed(Verdict::Refused))
            .chain(refused_replay())
            .collect();
        let ran = run_on(frames);
        let without_a_thread = Facts {
            expectations: vec![
                held_at(0),
                Expectation {
                    alone: Some(Verdict::Refused),
                    ..held_at(1)
                },
                held_at(2),
            ],
            refused: Some(REFUSAL.to_owned()),
            ..held
        };
        assert_eq!(
            ran.outcome,
            forked(&without_a_thread),
            "an assert that the replay before the refusal reached beats the refusal, as a \
             reader's does when no thread is alive"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_that_the_zygote_cannot_fork_leaves_no_frame_for_the_next_case() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(unread(1))],
            ..raised()
        };
        let frames = case(sent)
            .into_iter()
            .chain(refused_replay())
            .chain([frame_of(&passed()), frame_of(&Message::Ended(0))])
            .collect();
        let (mut zygote, _sent) = zygote_on(frames, Ends::Never);
        let (done, outcomes) = mpsc::channel();
        std::thread::spawn(move || {
            for _ in 0..2 {
                drop(done.send(outcome_of(zygote.run("test_one", &Marks::default()))));
            }
        });
        let next = || {
            outcomes
                .recv_timeout(Duration::from_secs(10))
                .expect("each run returns without a frame that does not come")
        };
        let first = next();
        assert_eq!(
            next(),
            Ok(Kind::Passed),
            "the case after a refused replay reads its own frames; the first case gave {first:?}"
        );
    }

    #[test]
    fn a_replay_whose_frame_holds_no_message_takes_the_place_of_the_outcome() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(unread(1))],
            ..raised()
        };
        let (no_message, error) = holding_no_message();
        let frames = case(sent)
            .into_iter()
            .chain([frame_of(&Message::Forked(0)), no_message])
            .collect();
        let ran = run_on(frames);
        assert_eq!(
            ran.outcome,
            Err(rowed(error)),
            "the internal error of the replay, under the row of its expectation, takes the place \
             of the line that the order gives"
        );
        drop(ran.release);
    }

    /// The words of the stand-in's process that ended. No child has its pid,
    /// so its wait status reads 0.
    const ENDED: &str = "the module's process exited 0";

    /// The facts of a case whose two expectations held in order.
    fn held() -> Facts {
        Facts {
            expectations: vec![held_at(0), held_at(1)],
            stated: true,
            ..Facts::default()
        }
    }

    #[test]
    fn a_replay_whose_module_process_ends_before_its_ask_leaves_a_case_that_raised_to_the_order() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(unread(1))],
            ..raised()
        };
        let ran = run_ending(case(sent).into(), Ends::BeforeTheReplay);
        let refused = Facts {
            refused: Some(ENDED.to_owned()),
            ..raised()
        };
        assert_eq!(
            ran.outcome,
            forked(&refused),
            "a case that raised gives raised, since the end is a refusal, as a fork that \
             failed is"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_whose_module_process_ends_before_its_ask_gives_the_refusal_of_its_end() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        let ran = run_ending(case(sent).into(), Ends::BeforeTheReplay);
        let refused = Facts {
            refused: Some(ENDED.to_owned()),
            ..held()
        };
        assert_eq!(
            ran.outcome,
            forked(&refused),
            "a case whose expectation no replay read alone gives the end of the module's \
             process, and does not pass"
        );
        drop(ran.release);
    }

    /// The facts of a case whose three expectations held in order.
    fn held_three() -> Facts {
        Facts {
            expectations: vec![held_at(0), held_at(1), held_at(2)],
            stated: true,
            ..Facts::default()
        }
    }

    /// Runs a case whose replay of the second expectation sends `verdict`,
    /// and whose module's process then ends before the replay of the third.
    fn ended_after_a_replay_of(verdict: Verdict) -> Ran {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1)), owed(held_at(2))],
            ..held_three()
        };
        let frames = case(sent).into_iter().chain(replayed(verdict)).collect();
        run_ending(frames, Ends::AfterItsFrames)
    }

    #[test]
    fn a_replay_whose_module_process_ends_before_its_frames_gives_the_refusal_of_its_end() {
        let ran = ended_after_a_replay_of(Verdict::Holds);
        let refused = Facts {
            expectations: vec![
                held_at(0),
                Expectation {
                    alone: Some(Verdict::Holds),
                    ..held_at(1)
                },
                held_at(2),
            ],
            refused: Some(ENDED.to_owned()),
            ..held_three()
        };
        assert_eq!(
            ran.outcome,
            forked(&refused),
            "a case whose last expectation no replay read alone gives the end of the \
             module's process, and does not pass"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_whose_module_process_ends_before_its_frames_keeps_each_verdict_before_it() {
        let ran = ended_after_a_replay_of(Verdict::Refused);
        let refused = Facts {
            expectations: vec![
                held_at(0),
                Expectation {
                    alone: Some(Verdict::Refused),
                    ..held_at(1)
                },
                held_at(2),
            ],
            refused: Some(ENDED.to_owned()),
            ..held_three()
        };
        assert_eq!(
            ran.outcome,
            forked(&refused),
            "an assert that the replay before the end reached beats the end, as it beats a \
             fork that failed"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_that_ends_with_no_verdict_reads_as_one_that_raised() {
        let (verdict, _) = replay_on(vec![
            frame_of(&Message::Forked(0)),
            frame_of(&Message::Ended(0)),
        ]);
        assert_eq!(
            verdict,
            Ok(format!("{:?}", Ok::<_, String>(Verdict::Raises))),
            "a replay that exits 0 with no verdict did not read its expectation"
        );
    }

    /// Runs the case `test_one` on `frames`, from a stand-in that ends after
    /// them. Gives the outcome, or the `Debug` text of the error, beside the
    /// end that the run of the next test then gives: the line of the end, and
    /// whether the case named it.
    fn run_to_the_end(frames: Vec<Vec<u8>>) -> (Result<Kind, String>, Option<(String, bool)>) {
        to_the_end(zygote_on(frames, Ends::AfterItsFrames))
    }

    /// Runs the case `test_one` on the stand-in `zygote`, whose receiver it
    /// holds, and gives what `run_to_the_end` gives.
    fn to_the_end(
        (mut zygote, _sent): (Zygote, mpsc::Receiver<Option<File>>),
    ) -> (Result<Kind, String>, Option<(String, bool)>) {
        let (done, ran) = mpsc::channel();
        std::thread::spawn(move || {
            let outcome = outcome_of(zygote.run("test_one", &Marks::default()));
            let end = match zygote.run("test_two", &Marks::default()) {
                Gave::Ended(end) => Some((end.error.line(), end.named)),
                Gave::Ran(_) | Gave::Unreached | Gave::Blocked(_) => None,
            };
            drop(done.send((outcome, end)));
        });
        ran.recv_timeout(Duration::from_secs(10))
            .expect("the run returns without a frame that does not come")
    }

    #[test]
    fn a_module_process_that_ends_after_a_case_with_no_replay_leaves_it_its_outcome() {
        let (outcome, end) = run_to_the_end(vec![frame_of(&passed())]);
        assert_eq!(
            outcome,
            Ok(Kind::Passed),
            "each reading came, so the end is no refusal of the case"
        );
        assert_eq!(
            end,
            Some((format!("project error: {ENDED}"), false)),
            "the end is given once, and the case's line does not name it"
        );
    }

    #[test]
    fn a_module_process_that_ends_before_a_replay_gives_an_end_that_the_case_named() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        let (_, end) = run_to_the_end(vec![frame_of(&Message::Facts(Box::new(sent)))]);
        assert_eq!(
            end,
            Some((format!("project error: {ENDED}"), true)),
            "the case's line is the end, so it names it"
        );
    }

    /// The outcome that a case whose line is the end gives, as `to_the_end`
    /// gives it.
    fn the_end() -> Result<Kind, String> {
        Err(format!("{:?}", Error::project(ENDED.to_owned())))
    }

    #[test]
    fn a_module_process_that_ends_before_the_facts_gives_an_end_that_the_case_named() {
        assert_eq!(
            run_to_the_end(Vec::new()),
            (the_end(), Some((format!("project error: {ENDED}"), true))),
            "a case with no facts takes the end as its line, so it names it"
        );
    }

    #[test]
    fn a_module_process_that_ends_before_the_ask_of_a_replay_gives_an_end_that_the_case_named() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        assert_eq!(
            to_the_end(zygote_on(case(sent).into(), Ends::BeforeTheReplay)),
            (the_end(), Some((format!("project error: {ENDED}"), true))),
            "the refusal of the replay is the end, and it is the case's line, so it names it"
        );
    }

    #[test]
    fn a_module_process_that_no_longer_reads_the_ask_of_a_test_gives_an_end_that_the_case_named() {
        let (zygote, sent) = zygote_on(Vec::new(), Ends::BeforeTheAsk);
        sent.recv_timeout(Duration::from_secs(10))
            .expect("the stand-in closes its pipes");
        assert_eq!(
            to_the_end((zygote, sent)),
            (the_end(), Some((format!("project error: {ENDED}"), true))),
            "the ask of the test finds the end, which is the case's line, so it names it"
        );
    }

    /// Runs a case whose replay of the second expectation the zygote refuses
    /// with `refusal`, and whose module's process then ends before the frame
    /// of the replay's end.
    fn ended_after_a_refusal(refusal: &Message) -> (Result<Kind, String>, Option<(String, bool)>) {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1)), owed(held_at(2))],
            ..held_three()
        };
        let frames = case(sent).into_iter().chain([frame_of(refusal)]).collect();
        run_to_the_end(frames)
    }

    #[test]
    fn a_module_process_that_ends_after_a_refused_fork_of_a_replay_is_not_named_by_the_case() {
        assert_eq!(
            ended_after_a_refusal(&Message::Refused(REFUSAL.to_owned())),
            (
                Err(format!("{:?}", Error::project(REFUSAL.to_owned()))),
                Some((format!("project error: {ENDED}"), false))
            ),
            "the case's line is the refused fork, so the end is a line of its own"
        );
    }

    #[test]
    fn a_module_process_that_ends_after_a_replay_that_a_wait_took_is_not_named_by_the_case() {
        let taken = "[reaped] a wait in the module took the process that purba forked to read \
                     assert x == 1 alone; leave purba's children unwaited";
        assert_eq!(
            ended_after_a_refusal(&Message::Taken),
            (
                Err(format!("{:?}", Error::project(taken.to_owned()))),
                Some((format!("project error: {ENDED}"), false))
            ),
            "the case's line is the replay that a wait took, so the end is a line of its own"
        );
    }

    #[test]
    fn a_module_process_that_ends_before_the_replay_of_a_case_that_raised_is_not_named() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(unread(1))],
            ..raised()
        };
        let (_, end) = to_the_end(zygote_on(case(sent).into(), Ends::BeforeTheReplay));
        assert_eq!(
            end,
            Some((format!("project error: {ENDED}"), false)),
            "the case's line is its raise, which beats the end, so the end is a line of its own"
        );
    }

    #[test]
    fn a_module_process_that_ends_after_the_facts_gives_the_refusal_of_its_end() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        let ran = run_ending(
            vec![frame_of(&Message::Facts(Box::new(sent)))],
            Ends::AfterItsFrames,
        );
        let refused = Facts {
            refused: Some(ENDED.to_owned()),
            ..held()
        };
        assert_eq!(
            ran.outcome,
            forked(&refused),
            "a case whose expectation no replay read alone gives the end of the module's \
             process, and does not pass"
        );
        drop(ran.release);
    }

    /// The frames of a replay that sends `error`, and that the zygote then
    /// sees end with the exit code of a panic.
    fn replay_with(error: Error) -> [Vec<u8>; 3] {
        [
            frame_of(&Message::Forked(0)),
            frame_of(&Message::Error(error)),
            frame_of(&Message::Ended(125 << 8)),
        ]
    }

    #[test]
    fn a_replay_that_sends_an_internal_error_gives_the_case_that_error() {
        let payload: Box<dyn std::any::Any + Send> = Box::new("a panic in the replay");
        let internal = crate::caught(payload.as_ref());
        let expected = rowed(crate::caught(payload.as_ref()));
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        let frames = case(sent)
            .into_iter()
            .chain(replay_with(internal))
            .collect();
        let ran = run_on(frames);
        assert_eq!(
            ran.outcome,
            Err(expected),
            "the internal error of the replay takes the place of the line that the order gives, \
             as it does for a case"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_that_sends_a_project_error_gives_the_case_that_error() {
        let error = Error::project("test_one.py did not load".to_owned());
        let expected = rowed(Error::project("test_one.py did not load".to_owned()));
        let sent = Facts {
            expectations: vec![held_at(0), owed(unread(1))],
            ..raised()
        };
        let frames = case(sent).into_iter().chain(replay_with(error)).collect();
        let ran = run_on(frames);
        assert_eq!(
            ran.outcome,
            Err(expected),
            "an error that the replay's own process sends takes the place of the line that the \
             order gives, and is no refusal of the zygote"
        );
        drop(ran.release);
    }
}
