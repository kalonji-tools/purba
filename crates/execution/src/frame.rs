//! The frame that crosses a pipe between purba, a zygote, a test's process and a
//! reader: the length of a message in 4 bytes, and the message, as postcard
//! writes it.

use std::ffi::OsString;
use std::io::{self, ErrorKind, Read, Write};

use purba_assertion::Reads;
use purba_fixtures::Changed;
use purba_fixtures::shared::{Print, Values, Want};
use serde::{Deserialize, Serialize};

use crate::facts::{Facts, Found, Line};
use crate::limit::Past;
use crate::{Error, internal, panic};

/// Each message that crosses a pipe between purba, a zygote, a test's process
/// and a reader. Each one is one frame.
#[derive(Debug, Serialize, Deserialize)]
pub enum Message {
    /// purba names the test to run: the name of its function, the name of its
    /// case, if it has one, and each stock that an earlier case left changed
    /// or unchecked. It also names each check that fixtures sees and that a
    /// suppression of the test reaches, and the temporary directory of the test's
    /// process.
    Test {
        function: String,
        case: Option<String>,
        blocked: Vec<Changed>,
        suppressed: Vec<String>,
        directory: OsString,
        /// The time limit of the case, in seconds.
        limit: u32,
        /// The line that the terminal shows each time that the case calls a debugger.
        stop_line: String,
        /// The seat of the case, which says which pipe takes each message of its process. A
        /// case that runs alone has the first one and holds `None` here, and its process can
        /// read what purba answers.
        seat: Option<usize>,
    },
    /// purba asks for a replay of the test `function`, of its `case`, that
    /// reads the expectation at `index`, as `reads` says. `met` says whether
    /// the first interrupt came before the replays of that case. `directory` is
    /// the temporary directory of the replay.
    Replay {
        function: String,
        case: Option<String>,
        index: usize,
        reads: Reads,
        met: bool,
        directory: OsString,
        /// The time limit of the replay, in seconds.
        limit: u32,
        /// As for `Test`.
        seat: Option<usize>,
    },
    /// purba asks which of these tests, each with the name of its case, takes a stock.
    Plans(Vec<(String, Option<String>)>),
    /// For each test of `Plans`, whether it takes a stock.
    Alone(Vec<bool>),
    /// The case calls a debugger, and waits for its turn.
    Stops,
    /// The code of the module, or of its package, runs from now on.
    Starts,
    /// The load ended, and the zygote forks each test from now on.
    Ready,
    /// A thread or a process is alive after the load, or the load left a file
    /// descriptor or a shared mapping, so each test's process loads the module again,
    /// and the zygote ends.
    Reloads,
    /// The load returned, and kept its module or met an interrupt. The process of a test
    /// sends it after its own load, also after one that raised, and then waits for `Walked`.
    Loaded,
    /// The zygote is about to fork the process of a test or of a replay. purba then
    /// reads on, though the zygote ends.
    Forking,
    /// The process of a test or of a replay started, and put its pid on the page of the run.
    Forked,
    /// The zygote forks no process for the test or the replay, since an interrupt reached the
    /// run first.
    Unreached,
    /// purba walked the tree after the load in the process of a test, which goes on.
    Walked,
    /// The case takes these shared stocks, and waits for `Shares` before its first input.
    /// `path` is the `sys.path` of its process.
    Wants { wants: Vec<Want>, path: Vec<String> },
    /// What purba gives for `Wants`.
    Shares(Share),
    /// purba asks the process that holds a stock for the first fingerprint of this start, to
    /// compare it with that of the first start, if this is a new one.
    First(Option<Print>),
    /// purba asks it to compare a fingerprint with the first one.
    Compare,
    /// purba asks it to stop the stock, and to end.
    Stop,
    /// What it answers.
    Said(Said),
    /// Fixtures calls a fixture for the case: its name.
    Takes(String),
    /// The case is about to open a stock. A process that the time limit kills leaves it
    /// unchecked.
    Opens(Changed),
    /// The case undid the stock of this key.
    Undid(String),
    /// The process that read one expectation alone ran past the time limit.
    Past(Past),
    /// The facts of the case, from which purba decides its outcome.
    Facts(Box<Facts>),
    /// The first interrupt landed in the test's step. It comes after the
    /// facts, when the call ran, and after each error of the step.
    Interrupted,
    /// The error in place of the result of a load, or an error that a case
    /// met: the step's own error, or a panic that the hook noted. A case can
    /// send both.
    Error(#[serde(with = "error")] Error),
    /// A line beside the outcome of the test, or beside a load.
    Beside(Line),
    /// A stock that the undo of the test's process or of a replay left changed
    /// or unchecked.
    Changed(Changed),
    /// The first interrupt that reached the run: the number of its signal.
    Kept(i32),
    /// What a replay read of its expectation.
    Found(Found),
    /// The zygote could not fork a replay: its words.
    Refused(String),
    /// A wait of the module took the test's process or the replay, so purba
    /// keeps the facts or the verdict that the child sent before it.
    Taken,
    /// The test's process or the replay ended: its wait status.
    Ended(libc::c_int),
    /// purba asks a holder for a further one, which loads these libraries too. The socket of
    /// the new one follows.
    Hold(Vec<String>),
    /// purba asks a holder for the zygote of the module at this place of the run. The pipe of
    /// its asks follows, and then for each seat the pipe of frames and the file of what the
    /// case writes.
    Zygote {
        module: usize,
        load: bool,
        seats: usize,
    },
    /// The pid of the process that the holder forked, or the error of the operating system.
    Forks(Result<libc::pid_t, libc::c_int>),
    /// The holder is about to load the library at this place of those that it was asked for.
    Loads(usize),
    /// What Python showed as it compiled that library.
    Compiled(String),
    /// The holder has each of its libraries, and takes an ask from now on.
    Holds,
    /// A process that the holder forked ended: its pid, and its wait status.
    Reaped(libc::pid_t, libc::c_int),
}

/// What purba gives a case for the shared stocks that it takes.
#[derive(Debug, Serialize, Deserialize)]
pub enum Share {
    Values(Values),
    /// A stock did not start: the words and the rows of its project error.
    Failed(String, Option<String>),
    /// The words that block the case.
    Blocked(String),
    /// An earlier test changed a stock late. purba looks for that test once this process
    /// ended, and then starts the case again.
    Again,
    /// An interrupt ended the start or the fingerprint.
    Interrupted,
}

/// What a process that holds a shared stock answers.
#[derive(Debug, Serialize, Deserialize)]
pub enum Said {
    /// The pickle of the value that `start` gave.
    Started(Vec<u8>),
    /// The first fingerprint of this start, and the text of both when it differs from that of
    /// the first start.
    First(Print, Option<(String, String)>),
    Same,
    Differs(String, String),
    /// The words and the rows of a raise.
    Raised(String, Option<String>),
    /// What `stop` raised, and the name of each process that it left alive.
    Stopped {
        raised: Option<(String, Option<String>)>,
        left: Vec<String>,
    },
}

/// How an error crosses. The decision:
/// `docs/decisions/a-line-beside-an-outcome-travels-whole.md`
mod error {
    use purba_errors::ErrorKind;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::{Error, internal, panic};

    #[derive(Serialize, Deserialize)]
    enum Parts {
        Project { text: String, frame: Option<String> },
        Internal { part: String, message: String },
    }

    pub fn serialize<S: Serializer>(error: &Error, to: S) -> Result<S::Ok, S::Error> {
        // An error's `Display` is the text of a project error, and the message
        // of an internal error.
        let text = error.to_string();
        match error.kind() {
            ErrorKind::Project => Parts::Project {
                text,
                frame: error.frame().map(str::to_owned),
            },
            ErrorKind::Internal { part } => Parts::Internal {
                part: part.to_owned(),
                message: text,
            },
        }
        .serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Error, D::Error> {
        Ok(match Parts::deserialize(from)? {
            Parts::Project { text, frame } => Error::project(text).raised_in(frame),
            Parts::Internal { part, message } => internal(panic::Caught { part, message }),
        })
    }
}

impl Message {
    /// Writes the message as one frame.
    ///
    /// # Errors
    ///
    /// The pipe refused the write, or the message is longer than 4 bytes can
    /// say.
    pub fn write(&self, to: &mut impl Write) -> io::Result<()> {
        let message = postcard::to_allocvec(self).map_err(io::Error::other)?;
        let length = u32::try_from(message.len()).map_err(io::Error::other)?;
        to.write_all(&[&length.to_be_bytes(), message.as_slice()].concat())
    }

    /// Reads one message. Gives `None` when the pipe ends before a frame
    /// starts. A frame that holds no message gives an internal error of
    /// execution in its place.
    ///
    /// # Errors
    ///
    /// `UnexpectedEof` when the pipe ends inside a frame, or the error of the
    /// read.
    pub fn read(from: &mut impl Read) -> io::Result<Option<Result<Self, Error>>> {
        let mut length = Vec::new();
        from.by_ref().take(4).read_to_end(&mut length)?;
        if length.is_empty() {
            return Ok(None);
        }
        let length: [u8; 4] = length.try_into().map_err(|_| ErrorKind::UnexpectedEof)?;
        let length = usize::try_from(u32::from_be_bytes(length)).map_err(io::Error::other)?;
        let mut frame = vec![0; length];
        from.read_exact(&mut frame)?;
        Ok(Some(Self::of(&frame)))
    }

    /// Takes the first message out of `bytes`, which purba read from a pipe. Gives
    /// `None` when `bytes` does not hold its whole frame yet. A frame that holds no
    /// message gives an internal error of execution in its place.
    pub fn take(bytes: &mut Vec<u8>) -> Option<Result<Self, Error>> {
        let (length, rest) = bytes.split_first_chunk::<4>()?;
        let length = usize::try_from(u32::from_be_bytes(*length)).ok()?;
        let message = Self::of(rest.get(..length)?);
        bytes.drain(..4 + length);
        Some(message)
    }

    /// The message that `frame` holds after its length, or the internal error of a
    /// frame that holds none.
    fn of(frame: &[u8]) -> Result<Self, Error> {
        let why = match postcard::take_from_bytes(frame) {
            Ok((message, [])) => return Ok(message),
            Ok((_, left)) => format!("bytes left after it: {}", left.len()),
            Err(error) => error.to_string(),
        };
        Err(internal(panic::Caught {
            part: "execution".to_owned(),
            message: format!("a frame holds no message: {why}"),
        }))
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::facts::{Called, Expectation, How, PathFault, Raise, Step};
    use purba_assertion::{Swallowed, Try, Verdict};
    use purba_errors::Shown;
    use std::os::unix::ffi::OsStringExt;

    #[test]
    fn a_frame_shorter_than_its_length_is_an_unexpected_end() {
        let mut pipe = Vec::new();
        Message::Refused("é".to_owned())
            .write(&mut pipe)
            .expect("a Vec takes the write");
        for cut in 1..pipe.len() {
            let error = Message::read(&mut &pipe[..cut]).expect_err("a cut frame does not read");
            assert_eq!(
                error.kind(),
                ErrorKind::UnexpectedEof,
                "a frame cut after {cut} bytes"
            );
        }
    }

    #[test]
    fn a_message_is_taken_once_its_whole_frame_came() {
        let mut frame = Vec::new();
        Message::Refused("é".to_owned())
            .write(&mut frame)
            .expect("a Vec takes the write");
        for cut in 0..frame.len() {
            let mut bytes = frame[..cut].to_vec();
            assert!(
                Message::take(&mut bytes).is_none(),
                "the first {cut} bytes of a frame hold no message"
            );
            assert_eq!(
                bytes,
                frame[..cut],
                "the first {cut} bytes stay for the rest"
            );
        }
        let mut bytes = [&frame[..], &frame[..3]].concat();
        assert!(
            matches!(Message::take(&mut bytes), Some(Ok(Message::Refused(words))) if words == "é"),
            "a whole frame gives its message"
        );
        assert_eq!(bytes, frame[..3], "the start of the next frame stays");
        let mut bytes = frame.repeat(2);
        let both = [Message::take(&mut bytes), Message::take(&mut bytes)];
        assert!(
            both.iter().all(Option::is_some) && bytes.is_empty(),
            "two whole frames give two messages, and leave no byte"
        );
    }

    /// Facts that hold a fault of a path of each shape, a `with` that swallowed
    /// a raise, and a `try` of each shape, with `text` as the name of the code
    /// that a fault reached.
    fn facts_of_the_paths(text: impl Fn(&str) -> String) -> Facts {
        Facts {
            path: vec![
                PathFault {
                    line: 3,
                    reached: None,
                    how: How::DidNotRun,
                },
                PathFault {
                    line: 4,
                    reached: Some((12, text("key"))),
                    how: How::OneWay,
                },
            ],
            swallowed: vec![Swallowed {
                with: 6,
                skipped: 8,
                last: 11,
                piece: true,
            }],
            tries: vec![
                Try {
                    lines: 8..=11,
                    except: None,
                },
                Try {
                    lines: 13..=16,
                    except: Some(15..=16),
                },
            ],
            ..Facts::default()
        }
    }

    /// One message of each variant, with a NUL, a line feed and text that is
    /// not ASCII in its fields, an empty field, and each shape of a field that
    /// is optional.
    fn each_variant() -> Vec<Message> {
        let text = |words: &str| format!("{words}\0\n é");
        let mut each = tests_of_each_shape(text);
        each.extend(replays_of_each_shape(text));
        each.extend(asks_for_a_shared_stock(text));
        each.extend([
            Message::Opens(Changed {
                key: text("stocks:Users"),
                name: text("Users"),
                unchecked: true,
                case: String::new(),
            }),
            Message::Plans(vec![
                (text("test_one"), None),
                (text("test_one"), Some(text("few"))),
            ]),
            Message::Alone(vec![true, false]),
            Message::Stops,
            Message::Undid(text("stocks:Users")),
            Message::Past(Past {
                limit: 60,
                killed: true,
                interrupted: false,
                rows: Some(text("in send() at shop/report.py:7")),
            }),
            Message::Starts,
            Message::Ready,
            Message::Reloads,
            Message::Loaded,
            Message::Forking,
            Message::Forked,
            Message::Unreached,
            Message::Walked,
            Message::Takes(text("report")),
            Message::Facts(Box::new(Facts {
                form: vec![
                    (text("iterator-read"), text("words")),
                    (String::new(), String::new()),
                ],
                called: Called::Raised {
                    exception: text("ValueError: no"),
                    notes: vec![text("a note"), text("another")],
                    whence: Some(text("helper")),
                    assertion: true,
                },
                with: Some(text("with raises(ValueError):")),
                mark: Some((text("assert x == 1"), false)),
                refused: Some(text("purba cannot fork")),
                expectations: expectations_of_each_shape(text),
                missed: vec![text("try: x()")],
                stated: true,
                pieces: 2,
                ..facts_of_the_paths(text)
            })),
            Message::Interrupted,
            Message::Error(Error::project(text("[no-expectation] no expectation ran"))),
            Message::Error(
                Error::project(text("db raised ConnectionError: no"))
                    .raised_in(Some(text("raised in db() at test_raise.py:7"))),
            ),
            Message::Error(internal(panic::Caught {
                part: text("assertion"),
                message: text("a panic"),
            })),
            Message::Beside(Line {
                check: None,
                words: text("thread L raised ValueError"),
                rows: None,
                charges: Step::Load,
                ends_replays: false,
            }),
            Message::Beside(Line {
                check: Some(text("stock-left-changed")),
                words: text("Users after restore"),
                rows: Some(text("expected  1")),
                charges: Step::Test,
                ends_replays: true,
            }),
            Message::Changed(Changed {
                key: text("stocks:Users"),
                name: text("Users"),
                unchecked: true,
                case: String::new(),
            }),
            Message::Kept(libc::SIGTERM),
            Message::Found(Found::Holds),
            Message::Found(Found::Fails(None)),
            Message::Found(Found::Fails(Some(text("[1]")))),
            Message::Found(Found::Raises(None)),
            Message::Found(Found::Raises(Some(Raise {
                exception: text("OSError: down"),
                rows: Some(text("raised in down() at x.py:1")),
            }))),
            Message::Found(Found::Refused),
            Message::Refused(text("purba cannot fork to read an expectation alone")),
            Message::Taken,
            Message::Ended(256),
        ]);
        each.extend(facts_of_each_call(text));
        each.extend(asks_of_a_holder(text));
        each
    }

    /// Each message between purba and a holder.
    fn asks_of_a_holder(text: impl Fn(&str) -> String) -> [Message; 8] {
        [
            Message::Hold(vec![text("networkx"), String::new()]),
            Message::Zygote {
                module: 2,
                load: true,
                seats: 3,
            },
            Message::Forks(Ok(7)),
            Message::Forks(Err(libc::EAGAIN)),
            Message::Loads(1),
            Message::Compiled(text("a.py:1: SyntaxWarning: no")),
            Message::Holds,
            Message::Reaped(7, 256),
        ]
    }

    /// A record of an expectation with each shape of each field: an empty
    /// text, no reading in order, one that held, and one that did not with
    /// nothing shown, two values with no why, two values with a why, or the
    /// items of an `all()`; no verdict alone, or each verdict; and a replay or
    /// none.
    fn expectations_of_each_shape(text: impl Fn(&str) -> String) -> Vec<Expectation> {
        let record = |index: usize, in_order: Option<bool>, shown: Option<Shown>| Expectation {
            index,
            text: text(&format!("assert x == {index}")),
            in_order,
            shown,
            alone: None,
            replay: false,
        };
        vec![
            Expectation {
                alone: Some(Verdict::Holds),
                ..record(1, Some(true), None)
            },
            Expectation {
                alone: Some(Verdict::Fails),
                ..record(
                    2,
                    Some(false),
                    Some(Shown::Values {
                        expected: text("1"),
                        reading: text("2"),
                        why: None,
                    }),
                )
            },
            Expectation {
                alone: Some(Verdict::Raises),
                ..record(
                    3,
                    Some(false),
                    Some(Shown::Items {
                        heading: text("the first item that breaks"),
                        items: vec![text("0"), String::new()],
                    }),
                )
            },
            Expectation {
                replay: true,
                ..record(
                    4,
                    Some(false),
                    Some(Shown::Values {
                        expected: text("[1]"),
                        reading: text("[True]"),
                        why: Some(text("[0]: a bool is not an int")),
                    }),
                )
            },
            Expectation {
                alone: Some(Verdict::Refused),
                replay: true,
                ..record(5, Some(false), None)
            },
            Expectation {
                text: String::new(),
                ..record(6, None, None)
            },
        ]
    }

    /// Each message between a case, purba and a process that holds a shared stock.
    fn asks_for_a_shared_stock(text: impl Fn(&str) -> String) -> Vec<Message> {
        vec![
            Message::Wants {
                wants: vec![Want {
                    key: text("lib/web.py:Web"),
                    name: text("Web"),
                    module: text("web"),
                    file: Some("lib/web.py".into()),
                    needs: vec![text("lib/web.py:Folder")],
                    holds: vec![text("test_web.py:Row")],
                }],
                path: vec![text("lib")],
            },
            Message::Shares(Share::Values(vec![(text("lib/web.py:Web"), vec![0, 255])])),
            Message::Shares(Share::Failed(
                text("Web.start raised"),
                Some(text("raised in")),
            )),
            Message::Shares(Share::Blocked(text("Web did not start"))),
            Message::Shares(Share::Again),
            Message::Shares(Share::Interrupted),
            Message::First(None),
            Message::Compare,
            Message::Stop,
            Message::Said(Said::Started(vec![0, 255])),
            Message::Said(Said::Same),
            Message::Said(Said::Differs(text("0"), text("1"))),
            Message::Said(Said::Raised(text("Web.start raised"), None)),
            Message::Said(Said::Stopped {
                raised: Some((text("Web.stop raised"), None)),
                left: vec![text("pid 7: sleep 60")],
            }),
        ]
    }

    /// The message of a replay with a case, and with none.
    fn replays_of_each_shape(text: impl Fn(&str) -> String) -> [Message; 2] {
        [
            Message::Replay {
                function: text("test_one"),
                case: Some(text("few")),
                index: 2,
                reads: Reads::Alone,
                met: true,
                directory: text("/tmp/purba-XXXXXX").into(),
                limit: 60,
                seat: Some(1),
            },
            Message::Replay {
                function: text("test_one"),
                case: None,
                index: 2,
                reads: Reads::InOrder,
                met: false,
                directory: OsString::new(),
                limit: 60,
                seat: Some(1),
            },
        ]
    }

    /// The message of a test with no case and no name of a check, with a case,
    /// a blocked stock and two names, and with one name.
    fn tests_of_each_shape(text: impl Fn(&str) -> String) -> Vec<Message> {
        vec![
            Message::Test {
                function: text("test_one"),
                case: None,
                blocked: Vec::new(),
                suppressed: Vec::new(),
                directory: OsString::new(),
                limit: 60,
                stop_line: text("test_db.py::test_one in the debugger"),
                seat: Some(1),
            },
            Message::Test {
                function: text("test_one"),
                case: Some(text("few")),
                blocked: vec![Changed {
                    key: text("stocks:Users"),
                    name: text("Users"),
                    unchecked: false,
                    case: text("test_db.py::test_join"),
                }],
                suppressed: vec![text("value-by-position"), text("stock-parameter-set")],
                directory: text("/tmp/purba-XXXXXX").into(),
                limit: 60,
                stop_line: text("test_db.py::test_one in the debugger"),
                seat: Some(1),
            },
            Message::Test {
                function: text("test_one"),
                case: None,
                blocked: Vec::new(),
                suppressed: vec![text("stock-parameter-set")],
                directory: OsString::from_vec(b"/tmp/\xff".to_vec()),
                limit: 60,
                stop_line: text("test_db.py::test_one in the debugger"),
                seat: Some(1),
            },
        ]
    }

    /// The facts of a case for each way that its call ends but the one of
    /// `each_variant`, of a marked assert that held, and with no field set.
    fn facts_of_each_call(text: impl Fn(&str) -> String) -> Vec<Message> {
        vec![
            Message::Facts(Box::new(Facts {
                called: Called::Raised {
                    exception: text("ValueError: no"),
                    notes: vec![],
                    whence: None,
                    assertion: false,
                },
                ..Facts::default()
            })),
            Message::Facts(Box::new(Facts {
                called: Called::Skipped(text("needs a POSIX pipe")),
                ..Facts::default()
            })),
            Message::Facts(Box::new(Facts {
                called: Called::Blocked(text("test_db.py::test_join left Users changed")),
                ..Facts::default()
            })),
            Message::Facts(Box::new(Facts {
                mark: Some((text("assert x == 1"), true)),
                ..Facts::default()
            })),
            Message::Facts(Box::default()),
        ]
    }

    /// The number of arms of `variant`, one for each variant of `Message`.
    const VARIANTS: usize = 40;

    /// The name of the variant of `message`. A variant that this match lacks
    /// fails to compile. The count above it must then grow, and
    /// `each_variant` must send the new one.
    const fn variant(message: &Message) -> &'static str {
        match message {
            Message::Test { .. } => "Test",
            Message::Replay { .. } => "Replay",
            Message::Plans(_) => "Plans",
            Message::Alone(_) => "Alone",
            Message::Stops => "Stops",
            Message::Starts => "Starts",
            Message::Ready => "Ready",
            Message::Reloads => "Reloads",
            Message::Loaded => "Loaded",
            Message::Forking => "Forking",
            Message::Forked => "Forked",
            Message::Unreached => "Unreached",
            Message::Walked => "Walked",
            Message::Wants { .. } => "Wants",
            Message::Shares(_) => "Shares",
            Message::First(_) => "First",
            Message::Compare => "Compare",
            Message::Stop => "Stop",
            Message::Said(_) => "Said",
            Message::Takes(_) => "Takes",
            Message::Opens(_) => "Opens",
            Message::Undid(_) => "Undid",
            Message::Past(_) => "Past",
            Message::Facts(_) => "Facts",
            Message::Interrupted => "Interrupted",
            Message::Error(_) => "Error",
            Message::Beside(_) => "Beside",
            Message::Changed(_) => "Changed",
            Message::Kept(_) => "Kept",
            Message::Found(_) => "Found",
            Message::Refused(_) => "Refused",
            Message::Taken => "Taken",
            Message::Ended(_) => "Ended",
            Message::Hold(_) => "Hold",
            Message::Zygote { .. } => "Zygote",
            Message::Forks(_) => "Forks",
            Message::Loads(_) => "Loads",
            Message::Compiled(_) => "Compiled",
            Message::Holds => "Holds",
            Message::Reaped(..) => "Reaped",
        }
    }

    #[test]
    fn each_message_reads_back_as_itself() {
        let sent = each_variant();
        let mut pipe = Vec::new();
        for message in &sent {
            message.write(&mut pipe).expect("a Vec takes the write");
        }
        let mut from = pipe.as_slice();
        for message in &sent {
            let read = Message::read(&mut from)
                .expect("a whole frame reads")
                .expect("a frame is left")
                .expect("the frame holds a message");
            assert_eq!(
                format!("{read:?}"),
                format!("{message:?}"),
                "a {} message reads back as itself",
                variant(message)
            );
        }
        assert!(
            Message::read(&mut from).expect("the end reads").is_none(),
            "the pipe ends after the last message"
        );
        let mut names: Vec<&str> = sent.iter().map(variant).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), VARIANTS, "each variant is sent: {names:?}");
    }

    fn framed(body: &[u8]) -> Vec<u8> {
        let length = u32::try_from(body.len()).expect("a short body");
        [&length.to_be_bytes(), body].concat()
    }

    /// The bytes of a frame that holds no message, and the internal error that
    /// it reads as.
    pub fn holding_no_message() -> (Vec<u8>, Error) {
        let pipe = framed(b"?");
        let error = Message::read(&mut pipe.as_slice())
            .expect("a whole frame reads")
            .expect("a frame is left")
            .expect_err("the frame holds no message");
        (pipe, error)
    }

    #[test]
    fn a_frame_that_holds_no_message_reads_as_an_internal_error() {
        let kind = |message: Message| {
            let mut pipe = Vec::new();
            message.write(&mut pipe).expect("a Vec takes the write");
            pipe[4]
        };
        let refused = kind(Message::Refused(String::new()));
        let forked = kind(Message::Forked);
        let ready = kind(Message::Ready);
        let replay = kind(Message::Replay {
            function: String::new(),
            case: None,
            index: 0,
            reads: Reads::Alone,
            met: false,
            directory: OsString::new(),
            limit: 60,
            seat: None,
        });
        let frames: [(&[u8], &str); 8] = [
            (&[], "no byte"),
            (b"?", "a kind of no message"),
            (
                &[refused, 9, b'c', b'u', b't'],
                "a text longer than the frame",
            ),
            (&[refused, 1, 0xff], "a text that is not UTF-8"),
            (&[forked, 0xff, 0xff, 0xff, 0xff, 0xff], "a pid too large"),
            (&[replay, 1, b'a'], "a replay with one of its five fields"),
            (
                &[replay, 1, b'a', 0, 0, 0, 2],
                "a flag that is neither 0 nor 1",
            ),
            (&[ready, 0], "a byte left over"),
        ];
        let pipe: Vec<u8> = frames.iter().flat_map(|(body, _)| framed(body)).collect();
        let mut from = pipe.as_slice();
        for (_, what) in frames {
            let error = Message::read(&mut from)
                .expect("a whole frame reads")
                .expect("a frame is left")
                .expect_err(what);
            assert!(
                error
                    .line()
                    .starts_with("internal error: execution: a frame holds no message: "),
                "{what}: {}",
                error.line()
            );
        }
        assert!(
            Message::read(&mut from).expect("the end reads").is_none(),
            "each frame is read whole, so the next one starts where it ends"
        );
    }
}
