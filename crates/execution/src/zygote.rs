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

use purba_fixtures::Changed;

use crate::facts::{Called, Facts, Line};
use crate::forked;
use crate::frame::Message;
use crate::interrupt::Window;
use crate::outcome::{Next, Sent};
use crate::process::{Child, Forked, Role, fork, gone, lost, waiting};
use crate::{Error, Module, Outcome, Purba, Suppressed, interrupt, outcome, process};

/// A zygote that purba forked, seen from purba. A dropped zygote ends, and
/// purba waits for it.
pub struct Zygote {
    child: Child,
    tests: Option<File>,
    frames: File,
    /// The wait status of the zygote, once purba reaped it.
    reaped: Option<libc::c_int>,
    /// Whether the line of the last case names the end of the module's
    /// process.
    named: bool,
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
/// It also holds what its suppressions gave, each line beside its outcome, in
/// the order that the lines came, and each stock that its `restore` left
/// changed or unchecked.
#[derive(Debug)]
pub struct Ran {
    pub result: Result<Outcome, Error>,
    pub suppressed: Suppressed,
    pub lines: Vec<Line>,
    pub changed: Vec<Changed>,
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
        let mut zygote = match self.forked(module, true) {
            Ok(zygote) => zygote,
            Err(error) => {
                return Started::Stopped(Stop {
                    error,
                    threads: Vec::new(),
                });
            }
        };
        let Load {
            result,
            threads,
            reloads,
        } = self.loaded(&mut zygote);
        if let Err(error) = result {
            return Started::Stopped(Stop { error, threads });
        }
        // Once an interrupt is kept, `run` asks no zygote, so the ended one serves.
        if !reloads || interrupt::kept(self.py) {
            return Started::Loaded(zygote, threads);
        }
        drop(zygote);
        let mut zygote = match self.forked(module, false) {
            Ok(zygote) => zygote,
            Err(error) => return Started::Stopped(Stop { error, threads }),
        };
        match self.loaded(&mut zygote).result {
            Ok(()) => Started::Loaded(zygote, threads),
            Err(error) => Started::Stopped(Stop { error, threads }),
        }
    }

    /// Waits for `zygote` to load, and gives what the load gave.
    fn loaded(&self, zygote: &mut Zygote) -> Load {
        waiting(self.py, || zygote.loaded())
    }

    /// Forks a zygote for `module`. With `load`, the zygote loads the module
    /// once, and each test's process runs its test. Without it, each test's
    /// process loads the module, then runs its test.
    ///
    /// # Errors
    ///
    /// A project error when the operating system refused a pipe or the fork, or when
    /// a debugger raised as it forked.
    fn forked(&self, module: &Module, load: bool) -> Result<Zygote, Error> {
        let fork_error = |error: io::Error| Error::project(format!("purba cannot fork: {error}"));
        let (tests_in, tests_out) = pipe().map_err(fork_error)?;
        let (frames_in, frames_out) = pipe().map_err(fork_error)?;
        match fork(self.py, Role::Zygote).map_err(fork_error)? {
            Forked::Child => forked::zygote(
                self,
                module,
                load,
                (tests_in, tests_out),
                (frames_in, frames_out),
            ),
            Forked::Parent(child) => Ok(Zygote {
                child,
                tests: Some(File::from(tests_out)),
                frames: File::from(frames_in),
                reaped: None,
                named: false,
            }),
        }
    }
}

impl Zygote {
    /// Reads what the load gave. A zygote that loads nothing gives a load that
    /// returned.
    ///
    /// A zygote that ends before its load ends gives a project error that names
    /// the signal or the exit code, unless a first interrupt arrived. That one can
    /// arrive before this call, as purba forks the zygote.
    pub(crate) fn loaded(&mut self) -> Load {
        let mut load = Load {
            result: Ok(()),
            threads: Vec::new(),
            reloads: false,
        };
        let end = loop {
            match self.own() {
                Ok(Message::Ready) => break None,
                Ok(Message::Reloads) => {
                    load.reloads = true;
                    break None;
                }
                Ok(Message::Loaded) => load.result = Ok(()),
                Ok(Message::Error(error)) => load.result = Err(error),
                Ok(Message::Beside(line)) => load.threads.push(line.error()),
                Ok(_) => {}
                Err(end) => break Some(end),
            }
        };
        if let Some((unreadable, status)) = end {
            if let Some(error) = unreadable {
                load.result = Err(error);
            } else if load.result.is_ok() && interrupt::first() == 0 {
                load.result = Err(Error::project(lost(status, "its load ended")));
            }
        }
        load
    }

    /// Reads the next message that is the caller's own. On the way, it takes
    /// each message that every caller takes alike. They are an interrupt that
    /// a child kept, the pid of a test's process that the zygote forked, and the
    /// pid of a reader.
    ///
    /// When no message comes, it calls `abandon`. It then gives the error of
    /// the frame and the wait status. The error is `None` when the pipe ended
    /// or failed.
    fn own(&mut self) -> Result<Message, (Option<Error>, libc::c_int)> {
        loop {
            match self.next() {
                Ok(Message::Kept(signum)) => interrupt::adopt(signum),
                Ok(Message::Forked(pid)) => process::follow_test(pid),
                Ok(Message::Reader(pid)) => process::follow_reader(pid),
                Ok(message) => return Ok(message),
                Err(unreadable) => {
                    process::follow_test(0);
                    return Err((unreadable, self.abandon()));
                }
            }
        }
    }

    /// Reads the next message from the zygote, a test's process, a reader or a
    /// replay. Gives an error when no message comes: the internal error of a frame
    /// that holds no message, or `None` when the pipe ended or failed. Either way,
    /// the caller then calls `abandon`, since no frame after it can be trusted.
    fn next(&mut self) -> Result<Message, Option<Error>> {
        match Message::read(&mut self.frames) {
            Ok(Some(read)) => read.map_err(Some),
            Ok(None) | Err(_) => Err(None),
        }
    }

    /// Closes the pipe of test names, reads each frame left until the pipe of
    /// frames ends, and waits for the zygote to end. Gives its wait status. A
    /// process that still writes frames then never waits on a full pipe.
    fn abandon(&mut self) -> libc::c_int {
        self.tests = None;
        drop(io::copy(&mut self.frames, &mut io::sink()));
        self.wait()
    }

    /// Asks the zygote to fork a process for the test `function`, which
    /// carries `marks`. Then asks for each replay that the outcome of its case
    /// needs, until that outcome is decided.
    ///
    /// It runs no test when purba's signal handler kept an interrupt, and
    /// gives `Unreached`. Else, once the module's process ended, it runs no
    /// test, and gives that end.
    ///
    /// A test that takes a stock of `marks.blocked` gives `Blocked` with its
    /// words, and its process builds nothing.
    pub fn run(&mut self, function: &str, marks: &Marks<'_>) -> Gave {
        if crate::interrupted() {
            return Gave::Unreached;
        }
        if let Some(status) = self.reaped {
            return Gave::Ended(End {
                error: Error::project(gone(status)),
                named: self.named,
            });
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
        let mut changed = Vec::new();
        let asked = self.ask(&test);
        let window = Window::open();
        let sent = self.sent(asked, &mut changed);
        if let Some(Facts {
            called: Called::Blocked(words),
            ..
        }) = sent.facts
        {
            self.named = false;
            return Gave::Blocked(words);
        }
        let mut next = outcome::first(sent, window.arrived(), marks);
        let window = Window::open();
        if window.opened_late() {
            interrupt::meet();
        }
        loop {
            match next {
                Next::Read(reading) => {
                    let mut sent = self.replay(
                        function,
                        marks.case,
                        reading.index,
                        &reading.text,
                        &mut changed,
                    );
                    sent.landed = window.arrived();
                    next = reading.gave(sent);
                }
                Next::Decided(decided) => {
                    self.named = decided.ended;
                    return Gave::Ran(Ran {
                        result: decided.own.map(crate::outcome),
                        suppressed: decided.suppressed,
                        lines: decided.lines,
                        changed,
                    });
                }
            }
        }
    }

    /// Writes `message` to the zygote. When the zygote no longer reads, it
    /// waits for it, and gives its wait status.
    fn ask(&mut self, message: &Message) -> Result<(), libc::c_int> {
        let asked = self.tests.as_mut().map_or_else(
            || Err(ErrorKind::BrokenPipe.into()),
            |tests| message.write(tests),
        );
        asked.map_err(|_| self.wait())
    }

    /// Reads what a child of the zygote sends, until it ends. When the zygote
    /// took no ask, as `asked` says, no child sends anything. `changed` gains
    /// each stock that the undo of the child left changed or unchecked.
    fn sent(&mut self, asked: Result<(), libc::c_int>, changed: &mut Vec<Changed>) -> Sent {
        let mut sent = Sent::nothing(asked.map(|()| 0));
        if sent.end.is_err() {
            return sent;
        }
        sent.end = loop {
            match self.own() {
                Ok(Message::Ended(status)) => {
                    process::follow_test(0);
                    break Ok(status);
                }
                Ok(Message::Facts(found)) => sent.facts = Some(*found),
                Ok(Message::Verdict(verdict)) => sent.verdict = Some(verdict),
                Ok(Message::Refused(words)) => sent.refused = Some(words),
                Ok(Message::Taken) => sent.taken = true,
                Ok(Message::Interrupted) => sent.landed = true,
                Ok(Message::Error(error)) => sent.errors.push(error),
                Ok(Message::Beside(line)) => sent.lines.push(line),
                Ok(Message::Changed(stock)) => changed.push(stock),
                Ok(_) => {}
                Err((unreadable, status)) => {
                    sent.errors.extend(unreadable);
                    break Err(status);
                }
            }
        };
        sent
    }

    /// Asks the zygote for a replay of `function` that reads the expectation at
    /// `index` alone, and gives what it sent. Each error and each line gets a
    /// row that names the expectation by its `text`.
    fn replay(
        &mut self,
        function: &str,
        named: Option<&str>,
        index: usize,
        text: &str,
        changed: &mut Vec<Changed>,
    ) -> Sent {
        let asked = self.ask(&Message::Replay {
            function: function.to_owned(),
            case: named.map(ToOwned::to_owned),
            index,
            met: interrupt::met(),
        });
        let row = format!("as purba read {text} alone");
        let sent = self.sent(asked, changed);
        Sent {
            errors: sent
                .errors
                .into_iter()
                .map(|error| {
                    let rows = under(&row, error.frame());
                    error.raised_in(Some(rows))
                })
                .collect(),
            lines: sent
                .lines
                .into_iter()
                .map(|line| Line {
                    rows: Some(under(&row, line.rows.as_deref())),
                    ..line
                })
                .collect(),
            ..sent
        }
    }

    /// Closes the pipe of test names, and waits for the zygote to end. Gives
    /// its wait status. Once it reaped the zygote, it gives that status again.
    fn wait(&mut self) -> libc::c_int {
        self.tests = None;
        if let Some(status) = self.reaped {
            return status;
        }
        // A wait that fails gives no status, as for the stand-in zygote of a test.
        let status = self.child.wait().unwrap_or(0);
        self.reaped = Some(status);
        status
    }
}

impl Drop for Zygote {
    /// Tells the zygote that no test is left, and waits for it to end.
    fn drop(&mut self) {
        self.wait();
    }
}

/// `rows`, with `row` above them.
fn under(row: &str, rows: Option<&str>) -> String {
    rows.map_or_else(|| row.to_owned(), |rows| format!("{row}\n{rows}"))
}

/// A pipe whose ends a process closes as it runs another program.
fn pipe() -> io::Result<(OwnedFd, OwnedFd)> {
    let (read, write) = io::pipe()?;
    Ok((read.into(), write.into()))
}

#[cfg(test)]
#[expect(
    clippy::disallowed_methods,
    reason = "a test of the zygote runs each step that hand runs"
)]
mod tests {
    use super::*;

    use std::io::Write;
    use std::net::Shutdown;
    use std::os::unix::net::UnixStream;
    use std::sync::mpsc;
    use std::time::Duration;

    use purba_assertion::Verdict;

    use crate::Kind;
    use crate::facts::{Expectation, How, PathFault, Step};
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
        /// Hears when the sender of the frames ends, and holds each end that
        /// it hands over.
        sent: mpsc::Receiver<Option<[File; 2]>>,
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
    /// each frame, then holds the pipe of frames open until the socket of test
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

    /// When the stand-in for the zygote and the test's process ends, as the
    /// `Zygote` sees it.
    enum Ends {
        /// Never: it holds the pipe of frames open until the socket of test
        /// names closes, as a zygote does.
        Never,
        /// Before the ask for a replay: it reads the ask for the case, shuts the
        /// socket of test names down, and writes each frame. It hands its end of
        /// the socket and of the pipe to the receiver, which holds both open, as
        /// a process that another test of this crate forked can. The ask for a
        /// replay then fails, and a read for a frame waits.
        BeforeTheReplay,
        /// After its frames: it closes the pipe of frames after the last
        /// frame, and reads each ask until the socket of test names closes. A
        /// read for a frame of the replay then finds the end.
        AfterItsFrames,
        /// Before the ask for the case, as a zygote that died between two tests
        /// does: it shuts the socket down, writes no frame, and hands both ends
        /// over, as `BeforeTheReplay` does. Once the receiver hears it end, the ask
        /// for the case fails.
        BeforeTheAsk,
    }

    /// A `Zygote` of the module `test_one.py` that reads `frames`, and a
    /// receiver that hears when their sender ends, and holds each end that it
    /// hands over.
    ///
    /// A thread stands in for the zygote and the test's process. It writes
    /// each frame, and ends as `ends` says.
    fn zygote_on(frames: Vec<Vec<u8>>, ends: Ends) -> (Zygote, mpsc::Receiver<Option<[File; 2]>>) {
        let (frames_in, frames_out) = pipe().expect("a pipe opens");
        // A pipe takes an ask while any process holds a copy of its read end. A
        // socket that is shut down for writing takes none:
        // <https://pubs.opengroup.org/onlinepubs/9799919799/functions/write.html>
        let (tests_in, tests_out) = UnixStream::pair().expect("a pair of sockets opens");
        let asking = tests_out.try_clone().expect("the socket gives a copy");
        let (sender_done, sent) = mpsc::channel();
        std::thread::spawn(move || {
            let mut asks = File::from(OwnedFd::from(tests_in));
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
                    drop(asking);
                    write_each();
                    drop(io::copy(&mut asks, &mut io::sink()));
                    drop(sending);
                    None
                }
                Ends::BeforeTheReplay => {
                    drop(Message::read(&mut asks));
                    asking
                        .shutdown(Shutdown::Write)
                        .expect("the socket shuts down");
                    write_each();
                    Some([asks, sending])
                }
                Ends::AfterItsFrames => {
                    drop(asking);
                    write_each();
                    drop(sending);
                    drop(io::copy(&mut asks, &mut io::sink()));
                    None
                }
                Ends::BeforeTheAsk => {
                    asking
                        .shutdown(Shutdown::Write)
                        .expect("the socket shuts down");
                    Some([asks, sending])
                }
            };
            sender_done.send(held).ok();
        });
        let zygote = Zygote {
            child: Child::none(),
            tests: Some(File::from(OwnedFd::from(tests_out))),
            frames: File::from(frames_in),
            reaped: None,
            named: false,
        };
        (zygote, sent)
    }

    /// A line with no check that charges `charges`, with `rows` under it.
    fn line(rows: Option<&str>, charges: Step) -> Line {
        Line {
            check: None,
            words: "a fault".to_owned(),
            rows: rows.map(str::to_owned),
            charges,
            ends_replays: false,
        }
    }

    /// What a replay that reads the expectation at index 1 of `test_one` sends on
    /// `frames`. One that waits for a frame that does not come fails the case after
    /// 10 seconds.
    fn replay_on(frames: Vec<Vec<u8>>) -> Sent {
        let (mut zygote, _sent) = zygote_on(frames, Ends::Never);
        let (done, replayed) = mpsc::channel();
        std::thread::spawn(move || {
            let sent = zygote.replay("test_one", None, 1, "assert x == 1", &mut Vec::new());
            drop(done.send(sent));
        });
        replayed
            .recv_timeout(Duration::from_secs(10))
            .expect("the replay returns without a frame that does not come")
    }

    #[test]
    fn a_replay_keeps_what_each_line_charges_and_names_its_expectation_under_it() {
        let sent = replay_on(vec![
            frame_of(&Message::Forked(0)),
            frame_of(&Message::Beside(line(Some("a row"), Step::Test))),
            frame_of(&Message::Beside(line(None, Step::Load))),
            frame_of(&Message::Verdict(Verdict::Holds)),
            frame_of(&Message::Ended(0)),
        ]);
        assert_eq!(
            sent.verdict,
            Some(Verdict::Holds),
            "a replay that sends that its expectation holds reads that it holds"
        );
        let lines: Vec<_> = sent
            .lines
            .into_iter()
            .map(|line| (line.charges, line.rows))
            .collect();
        let row = "as purba read assert x == 1 alone";
        assert_eq!(
            lines,
            [
                (Step::Test, Some(format!("{row}\na row"))),
                (Step::Load, Some(row.to_owned())),
            ],
            "each line charges what the replay says, and its first row names the expectation"
        );
    }

    /// The outcome and the count of the lines of a case with two expectations,
    /// whose process sends `lines`, and whose replay reads the second one as
    /// one that does not hold.
    fn case_beside(lines: Vec<Line>) -> (Result<Kind, String>, usize) {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        let frames = lines
            .into_iter()
            .map(|line| frame_of(&Message::Beside(line)))
            .chain(case(sent))
            .chain(replayed(Verdict::Fails))
            .collect();
        let (mut zygote, _sent) = zygote_on(frames, Ends::Never);
        let (done, ran) = mpsc::channel();
        std::thread::spawn(move || {
            let Gave::Ran(ran) = zygote.run("test_one", &Marks::default()) else {
                panic!("the test runs");
            };
            let outcome = ran
                .result
                .map(|outcome| outcome.kind().clone())
                .map_err(|error| error.to_string());
            drop(done.send((outcome, ran.lines.len())));
        });
        ran.recv_timeout(Duration::from_secs(10))
            .expect("the run returns without a frame that does not come")
    }

    #[test]
    fn a_line_says_itself_whether_purba_asks_for_a_replay_after_it() {
        let ends = || Line {
            ends_replays: true,
            ..line(None, Step::Test)
        };
        for lines in [
            vec![ends()],
            vec![ends(), line(None, Step::Test)],
            vec![line(None, Step::Test), ends()],
        ] {
            let count = lines.len();
            assert_eq!(
                case_beside(lines),
                (Ok(Kind::Passed), count),
                "one line ends the replays, so the reading in order stands"
            );
        }
        for charges in [Step::Test, Step::Load] {
            assert_eq!(
                case_beside(vec![line(None, charges)]),
                (
                    Err(
                        "[readings-differ] assert x == 1 holds after the expectations before \
                         it, and not when read alone"
                            .to_owned()
                    ),
                    1
                ),
                "a replay reads the second expectation alone after a line of {charges:?}"
            );
        }
    }

    #[test]
    fn a_frame_that_holds_no_message_ends_the_replay_with_its_error() {
        let (no_message, error) = holding_no_message();
        let sent = replay_on(vec![no_message]);
        let errors: Vec<_> = sent
            .errors
            .iter()
            .map(|error| format!("{error:?}"))
            .collect();
        assert_eq!(
            (sent.verdict, errors),
            (None, vec![rowed(error)]),
            "the internal error, under the row of its expectation, takes the place of the \
             verdict, as it does for a case"
        );
        assert!(
            sent.lines.is_empty(),
            "the replay sent no line: {:?}",
            sent.lines
        );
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
        let row = "as purba read assert x == 1 alone".to_owned();
        format!("{:?}", error.raised_in(Some(row)))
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
        let after = frame_of(&Message::Refused("x".repeat(1024)));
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
        let sent = Sent {
            facts: Some(facts.clone()),
            ..Sent::nothing(Ok(0))
        };
        match outcome::first(sent, false, &Marks::default()) {
            Next::Decided(decided) => decided.own.map_err(|error| format!("{error:?}")),
            Next::Read(reading) => panic!("no reading is left to a replay: {reading:?}"),
        }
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
        let error = "[readings-differ] assert x == 1 holds after the expectations before it, and \
                     raises when read alone";
        let ran = run_on(replay_of([]));
        assert_eq!(
            ran.outcome,
            Err(format!("{:?}", Error::project(error.to_owned()))),
            "a replay that exits 0 with no verdict did not read its expectation"
        );
        drop(ran.release);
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
        (mut zygote, _sent): (Zygote, mpsc::Receiver<Option<[File; 2]>>),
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
        let _held = sent
            .recv_timeout(Duration::from_secs(10))
            .expect("the stand-in ends");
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

    /// What `Zygote::run` gives for the case `test_one`, which carries `marks`,
    /// on `frames`.
    fn ran_on(frames: Vec<Vec<u8>>, marks: Marks<'static>) -> super::Ran {
        let (mut zygote, _sent) = zygote_on(frames, Ends::Never);
        let (done, ran) = mpsc::channel();
        std::thread::spawn(move || {
            let Gave::Ran(ran) = zygote.run("test_one", &marks) else {
                panic!("the test runs");
            };
            drop(done.send(ran));
        });
        ran.recv_timeout(Duration::from_secs(10))
            .expect("the run returns without a frame that does not come")
    }

    /// The frames of a case whose two expectations held in order, and of the
    /// replay of the second one, which sends `messages`.
    fn replay_of(messages: impl IntoIterator<Item = Message>) -> Vec<Vec<u8>> {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        case(sent)
            .into_iter()
            .chain([frame_of(&Message::Forked(0))])
            .chain(messages.into_iter().map(|message| frame_of(&message)))
            .chain([frame_of(&Message::Ended(0))])
            .collect()
    }

    #[test]
    fn a_replay_that_a_wait_took_after_its_verdict_keeps_it() {
        let ran = run_on(replay_of([
            Message::Verdict(Verdict::Holds),
            Message::Taken,
        ]));
        assert_eq!(
            ran.outcome,
            Ok(Kind::Passed),
            "the verdict came before the wait took the replay, so the wait lost nothing"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_that_a_wait_took_keeps_each_verdict_before_it() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1)), owed(held_at(2))],
            ..held()
        };
        let taken = [Message::Forked(0), Message::Taken, Message::Ended(0)];
        let frames = case(sent)
            .into_iter()
            .chain(replayed(Verdict::Refused))
            .chain(taken.iter().map(frame_of))
            .collect();
        let ran = run_on(frames);
        let without_the_wait = Facts {
            expectations: vec![
                held_at(0),
                Expectation {
                    alone: Some(Verdict::Refused),
                    ..held_at(1)
                },
                held_at(2),
            ],
            ..held()
        };
        assert_eq!(
            ran.outcome,
            forked(&without_the_wait),
            "an assert that the replay before the wait reached beats the wait, as it beats a \
             refused fork"
        );
        drop(ran.release);
    }

    #[test]
    fn a_refused_fork_or_a_wait_decides_only_when_no_verdict_before_it_does() {
        let ended = Message::Ended(0);
        let taken = "[reaped] a wait in the module took the process that purba forked to read \
                     assert x == 2 alone; leave purba's children unwaited";
        let differs = "[readings-differ] assert x == 1 holds after the expectations before it, \
                       and not when read alone";
        for (first, second, gives, why) in [
            (
                vec![Message::Verdict(Verdict::Holds)],
                Message::Refused(REFUSAL.to_owned()),
                REFUSAL,
                "no replay read the third expectation",
            ),
            (
                vec![Message::Verdict(Verdict::Holds), Message::Taken],
                Message::Taken,
                taken,
                "a wait took both replays, and only the first sent its verdict",
            ),
            (
                vec![Message::Verdict(Verdict::Fails)],
                Message::Taken,
                differs,
                "the first replay differs from the reading in order, which beats the wait",
            ),
        ] {
            let replays = first.iter().chain([&ended, &second, &ended]).map(frame_of);
            let ran = run_on(case(two_owed()).into_iter().chain(replays).collect());
            assert_eq!(
                ran.outcome,
                Err(format!("{:?}", Error::project(gives.to_owned()))),
                "{why}"
            );
            drop(ran.release);
        }
    }

    #[test]
    fn a_replay_that_sends_two_errors_gives_the_last() {
        let error = |words: &str| Error::project(words.to_owned());
        let ran = run_on(replay_of([
            Message::Error(error("the first")),
            Message::Error(error("the last")),
        ]));
        assert_eq!(
            ran.outcome,
            Err(rowed(error("the last"))),
            "the last error that a replay sent takes the place of the outcome"
        );
        drop(ran.release);
    }

    #[test]
    fn a_line_of_a_replay_comes_beside_the_outcome_of_its_case() {
        let frames = replay_of([
            Message::Beside(line(None, Step::Test)),
            Message::Verdict(Verdict::Holds),
        ]);
        let words: Vec<_> = ran_on(frames, Marks::default())
            .lines
            .into_iter()
            .map(|line| line.words)
            .collect();
        assert_eq!(
            words,
            ["a fault"],
            "the line that the replay sent is a line of its case"
        );
    }

    #[test]
    fn a_replay_that_sends_an_error_drops_each_verdict_before_it() {
        let sent = Facts {
            path: vec![PathFault {
                line: 3,
                reached: None,
                how: How::DidNotRun,
            }],
            expectations: vec![held_at(0), owed(held_at(1)), owed(held_at(2))],
            ..held()
        };
        let frames = case(sent)
            .into_iter()
            .chain(replayed(Verdict::Refused))
            .chain(replay_with(Error::project("no load".to_owned())))
            .collect();
        let marks = Marks {
            suppressions: vec![("second-path", "a reason")],
            ..Marks::default()
        };
        let checks: Vec<_> = ran_on(frames, marks)
            .suppressed
            .warnings
            .into_iter()
            .map(|warning| warning.check)
            .collect();
        assert_eq!(
            checks,
            ["second-path"],
            "an assert that the first replay reached hides no warning, once the error of the \
             second one decides the case"
        );
    }

    #[test]
    fn a_wait_that_took_the_tests_process_counts_only_when_it_sent_nothing() {
        let error = || Error::project("test_one.py did not load".to_owned());
        let reaped = "[reaped] a wait in the module took the test's process that purba forked; \
                      leave purba's children unwaited";
        for (sent, gives, why) in [
            (
                None,
                Err(format!("{:?}", Error::project(reaped.to_owned()))),
                "a process that sent nothing leaves only the wait to name",
            ),
            (
                Some(Message::Error(error())),
                Err(format!("{:?}", error())),
                "the error that the process sent names its own fault",
            ),
            (
                Some(passed()),
                Ok(Kind::Passed),
                "the facts came before the wait took the process, so the wait lost nothing",
            ),
        ] {
            let frames = sent
                .iter()
                .chain([&Message::Taken, &Message::Ended(0)])
                .map(frame_of)
                .collect();
            let ran = run_on(frames);
            assert_eq!(ran.outcome, gives, "{why}");
            drop(ran.release);
        }
    }

    /// The facts of a case whose three expectations held in order, and whose
    /// last two a replay must read alone.
    fn two_owed() -> Facts {
        Facts {
            expectations: vec![held_at(0), owed(held_at(1)), owed(held_at(2))],
            ..held_three()
        }
    }

    #[test]
    fn a_module_process_that_ends_after_a_verdict_is_a_refusal_only_when_an_expectation_is_left() {
        let ending = |facts| {
            let verdict = frame_of(&Message::Verdict(Verdict::Holds));
            run_to_the_end(case(facts).into_iter().chain([verdict]).collect())
        };
        let one_owed = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        let end = format!("project error: {ENDED}");
        assert_eq!(
            ending(one_owed),
            (Ok(Kind::Passed), Some((end.clone(), false))),
            "each verdict came, so the end is a line of its own"
        );
        assert_eq!(
            ending(two_owed()),
            (the_end(), Some((end, true))),
            "no replay read the third expectation, so the case does not pass"
        );
    }

    #[test]
    fn an_error_of_a_replay_beats_its_verdict_and_a_wait_that_took_it() {
        let error = || Error::project("no load".to_owned());
        for (messages, why) in [
            (
                [Message::Verdict(Verdict::Holds), Message::Error(error())],
                "the error comes after a verdict",
            ),
            (
                [Message::Error(error()), Message::Taken],
                "the error names its own fault, and the wait lost nothing",
            ),
        ] {
            let ran = run_on(replay_of(messages));
            assert_eq!(ran.outcome, Err(rowed(error())), "{why}");
            drop(ran.release);
        }
    }

    #[test]
    fn no_replay_follows_an_error_a_refused_fork_or_a_wait_of_a_replay() {
        let error = || Error::project("no load".to_owned());
        let taken = "[reaped] a wait in the module took the process that purba forked to read \
                     assert x == 1 alone; leave purba's children unwaited";
        for (sent, gives) in [
            (Message::Error(error()), rowed(error())),
            (
                Message::Refused(REFUSAL.to_owned()),
                format!("{:?}", Error::project(REFUSAL.to_owned())),
            ),
            (
                Message::Taken,
                format!("{:?}", Error::project(taken.to_owned())),
            ),
        ] {
            let replay = [frame_of(&sent), frame_of(&Message::Ended(0))];
            let ran = run_on(case(two_owed()).into_iter().chain(replay).collect());
            assert_eq!(
                ran.outcome,
                Err(gives),
                "purba waits for no replay of the third expectation"
            );
            drop(ran.release);
        }
    }

    #[test]
    fn a_replay_follows_a_verdict_that_differs_from_the_reading_in_order() {
        for verdict in [Verdict::Fails, Verdict::Raises] {
            let frames = case(two_owed())
                .into_iter()
                .chain(replayed(verdict))
                .chain(replayed(Verdict::Refused))
                .collect();
            let refused = Facts {
                expectations: vec![
                    held_at(0),
                    held_at(1),
                    Expectation {
                        alone: Some(Verdict::Refused),
                        ..held_at(2)
                    },
                ],
                ..held_three()
            };
            let ran = run_on(frames);
            assert_eq!(
                ran.outcome,
                forked(&refused),
                "an assert that the second replay reached beats the first one, which gave \
                 {verdict:?}"
            );
            drop(ran.release);
        }
    }

    #[test]
    fn a_known_failure_turns_the_outcome_after_a_replay() {
        let marks = Marks {
            known_failure: Some("a reason"),
            ..Marks::default()
        };
        let ran = ran_on(replay_of([Message::Verdict(Verdict::Holds)]), marks);
        assert_eq!(
            outcome_of(Gave::Ran(ran)),
            Ok(Kind::KnownFailurePassed),
            "the mark turns a case that passed, also when a replay read its expectation"
        );
    }

    #[test]
    fn no_replay_follows_an_error_or_an_interrupt_of_the_case() {
        let error = || Error::project("no load".to_owned());
        for (sent, gives) in [
            (Message::Error(error()), Err(format!("{:?}", error()))),
            (Message::Interrupted, Ok(Kind::Interrupted)),
        ] {
            let [facts, ended] = case(two_owed());
            let ran = run_on(vec![facts, frame_of(&sent), ended]);
            assert_eq!(ran.outcome, gives, "purba waits for no replay");
            drop(ran.release);
        }
    }

    #[test]
    fn a_wait_that_took_the_tests_process_beats_the_end_of_the_modules_process() {
        let reaped = "[reaped] a wait in the module took the test's process that purba forked; \
                      leave purba's children unwaited";
        assert_eq!(
            run_to_the_end(vec![frame_of(&Message::Taken)]),
            (
                Err(format!("{:?}", Error::project(reaped.to_owned()))),
                Some((format!("project error: {ENDED}"), false))
            ),
            "the case's line is the wait, so the end is a line of its own"
        );
    }

    #[test]
    fn the_end_of_the_modules_process_is_a_refusal_after_a_line_that_ends_the_replays() {
        let ends = Line {
            ends_replays: true,
            ..line(None, Step::Test)
        };
        let [facts, _] = case(two_owed());
        assert_eq!(
            run_to_the_end(vec![facts, frame_of(&Message::Beside(ends))]),
            (the_end(), Some((format!("project error: {ENDED}"), true))),
            "no replay read the later expectations"
        );
    }
}
