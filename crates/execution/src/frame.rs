//! The frame that crosses a pipe between purba, a zygote, a test's process and a
//! reader: a tag of one byte, the length of the text in 4 bytes, and the text in
//! UTF-8. Each frame holds one message.

use std::fmt::Display;
use std::io::{self, ErrorKind, Read, Write};
use std::str::FromStr;

use purba_assertion::{Swallowed, Try, Verdict};
use purba_errors::Shown;
use purba_fixtures::Changed;

use crate::facts::{Called, Expectation, Facts, How, PathFault};
use crate::{Error, internal, panic};

/// Writes one frame of `tag` and `text`.
///
/// # Errors
///
/// The pipe refused the write, or `text` is longer than 4 bytes can say.
fn write(to: &mut impl Write, tag: u8, text: &str) -> io::Result<()> {
    let length = u32::try_from(text.len()).map_err(io::Error::other)?;
    let mut frame = Vec::with_capacity(5 + text.len());
    frame.push(tag);
    frame.extend(length.to_be_bytes());
    frame.extend(text.as_bytes());
    to.write_all(&frame)
}

/// Reads one frame: its tag and its text. Gives `None` when the pipe ends before
/// a frame starts.
///
/// # Errors
///
/// `UnexpectedEof` when the pipe ends inside a frame, `InvalidData` when the
/// text is not UTF-8, or the error of the read.
fn read(from: &mut impl Read) -> io::Result<Option<(u8, String)>> {
    let mut tag = [0; 1];
    loop {
        match from.read(&mut tag) {
            Ok(0) => return Ok(None),
            Ok(_) => break,
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    let mut length = [0; 4];
    from.read_exact(&mut length)?;
    let length = usize::try_from(u32::from_be_bytes(length)).map_err(io::Error::other)?;
    let mut text = vec![0; length];
    from.read_exact(&mut text)?;
    String::from_utf8(text)
        .map(|text| Some((tag[0], text)))
        .map_err(|error| io::Error::new(ErrorKind::InvalidData, error))
}

/// Each message that crosses a pipe between purba, a zygote, a test's process
/// and a reader. Each one is one frame: the tag of its kind, then each of its
/// fields, as `Puts` writes it. A field holds any text, a NUL too.
#[derive(Debug)]
pub enum Message {
    /// purba names the test to run: the name of its function, the name of its
    /// case, if it has one, and each stock that an earlier case left changed
    /// or unchecked. It also names each check that fixtures sees and that a
    /// suppression of the test reaches.
    Test {
        function: String,
        case: Option<String>,
        blocked: Vec<Changed>,
        suppressed: Vec<String>,
    },
    /// purba asks for a replay of the test `function`, of its `case`, that
    /// reads the expectation at `index` alone. `met` says whether the first
    /// interrupt came before the replays of that case.
    Replay {
        function: String,
        case: Option<String>,
        index: usize,
        met: bool,
    },
    /// The load ended, and the zygote forks each test from now on.
    Ready,
    /// A thread is alive after the load, or the load left a file descriptor or
    /// a shared mapping, so each test's process loads the module again, and the
    /// zygote ends.
    Reloads,
    /// The load returned, and kept its module or met an interrupt.
    Loaded,
    /// The test's process started: its pid.
    Forked(libc::pid_t),
    /// A process that reads one expectation alone started: its pid. Or it
    /// ended: 0.
    Reader(libc::pid_t),
    /// The facts of the case, from which purba decides its outcome.
    Facts(Box<Facts>),
    /// The first interrupt landed in the test's step. It comes after the
    /// facts, when the call ran, and after each error of the step.
    Interrupted,
    /// The error in place of the result of a load, or an error that a case
    /// met: the step's own error, or a panic that the hook noted. A case can
    /// send both.
    Error(Error),
    /// The error of a thread that the test left, as text.
    TestThread(String),
    /// The error of a thread that the load left, as text.
    LoadThread(String),
    /// A project error beside the outcome of the test, from the undo of its
    /// stocks: its words, and the lines under it: the line of the frame that
    /// raised it, if one did, or the two fingerprints of a stock left changed.
    Beside {
        words: String,
        frame: Option<String>,
    },
    /// The undo of the test's process or of a replay gave a project error.
    /// purba asks for no replay of the case, or no later replay.
    UndoRaised,
    /// A stock that the undo of the test's process or of a replay left changed
    /// or unchecked.
    Changed(Changed),
    /// The first interrupt that the process kept: the number of its signal.
    Kept(i32),
    /// What a replay read of its expectation.
    Verdict(Verdict),
    /// The zygote could not fork a replay: its words.
    Refused(String),
    /// A wait of the module took the test's process or the replay, so purba
    /// keeps the facts or the verdict that the child sent before it.
    Taken,
    /// The test's process or the replay ended: its wait status.
    Ended(libc::c_int),
}

/// The tag of each kind of message.
mod tag {
    pub const TEST: u8 = b'n';
    pub const REPLAY: u8 = b'y';
    pub const READY: u8 = b'g';
    pub const RELOADS: u8 = b't';
    pub const LOADED: u8 = b'l';
    pub const FORKED: u8 = b'c';
    pub const READER: u8 = b'o';
    pub const FACTS: u8 = b'a';
    pub const INTERRUPTED: u8 = b'i';
    pub const PROJECT: u8 = b'e';
    pub const INTERNAL: u8 = b'x';
    pub const TEST_THREAD: u8 = b'h';
    pub const LOAD_THREAD: u8 = b'H';
    pub const BESIDE: u8 = b'b';
    pub const UNDO_RAISED: u8 = b'z';
    pub const CHANGED: u8 = b'd';
    pub const KEPT: u8 = b'k';
    pub const VERDICT: u8 = b'v';
    pub const REFUSED: u8 = b'r';
    pub const TAKEN: u8 = b'u';
    pub const ENDED: u8 = b'w';
}

/// The code of each value of a field that holds one of a few, by the type of
/// the field.
mod code {
    pub mod verdict {
        pub const HOLDS: &str = "h";
        pub const FAILS: &str = "f";
        pub const RAISES: &str = "r";
        pub const REFUSED: &str = "x";
    }

    pub mod how {
        pub const DID_NOT_RUN: &str = "n";
        pub const ONE_WAY: &str = "o";
    }

    pub mod called {
        pub const RETURNED: &str = "0";
        pub const RAISED: &str = "1";
        pub const SKIPPED: &str = "2";
        pub const BLOCKED: &str = "3";
    }

    pub mod shown {
        pub const VALUES: &str = "1";
        pub const ITEMS: &str = "2";
        pub const NOTES: &str = "3";
    }
}

impl Message {
    /// Writes the message as one frame.
    pub fn write(&self, to: &mut impl Write) -> io::Result<()> {
        let mut puts = Puts(String::new());
        let tag = match self {
            Self::Test {
                function,
                case,
                blocked,
                suppressed,
            } => {
                puts.text(function);
                puts.optional(case.as_deref());
                puts.list(blocked, Puts::changed);
                puts.list(suppressed, |puts, check| puts.text(check));
                tag::TEST
            }
            Self::Replay {
                function,
                case,
                index,
                met,
            } => {
                puts.text(function);
                puts.optional(case.as_deref());
                puts.number(index);
                puts.flag(*met);
                tag::REPLAY
            }
            Self::Ready => tag::READY,
            Self::Reloads => tag::RELOADS,
            Self::Loaded => tag::LOADED,
            Self::Forked(pid) => {
                puts.number(pid);
                tag::FORKED
            }
            Self::Reader(pid) => {
                puts.number(pid);
                tag::READER
            }
            Self::Facts(facts) => {
                puts.facts(facts);
                tag::FACTS
            }
            Self::Interrupted => tag::INTERRUPTED,
            // An error's `Display` is the text of a project error, and the
            // message of an internal error.
            Self::Error(error) => match error.kind() {
                purba_errors::ErrorKind::Project => {
                    puts.text(&error.to_string());
                    puts.optional(error.frame());
                    tag::PROJECT
                }
                purba_errors::ErrorKind::Internal { part } => {
                    puts.text(part);
                    puts.text(&error.to_string());
                    tag::INTERNAL
                }
            },
            Self::TestThread(error) => {
                puts.text(error);
                tag::TEST_THREAD
            }
            Self::LoadThread(error) => {
                puts.text(error);
                tag::LOAD_THREAD
            }
            Self::Beside { words, frame } => {
                puts.text(words);
                puts.optional(frame.as_deref());
                tag::BESIDE
            }
            Self::UndoRaised => tag::UNDO_RAISED,
            Self::Changed(changed) => {
                puts.changed(changed);
                tag::CHANGED
            }
            Self::Kept(signum) => {
                puts.number(signum);
                tag::KEPT
            }
            Self::Verdict(verdict) => {
                puts.verdict(*verdict);
                tag::VERDICT
            }
            Self::Refused(words) => {
                puts.text(words);
                tag::REFUSED
            }
            Self::Taken => tag::TAKEN,
            Self::Ended(status) => {
                puts.number(status);
                tag::ENDED
            }
        };
        write(to, tag, &puts.0)
    }

    /// Reads one message. Gives `None` when the pipe ends before a frame
    /// starts. A frame that holds no message gives an internal error of
    /// execution in its place.
    pub fn read(from: &mut impl Read) -> io::Result<Option<Result<Self, Error>>> {
        Ok(read(from)?.map(|(tag, text)| {
            Self::of(tag, &text).ok_or_else(|| {
                internal(panic::Caught {
                    part: "execution".to_owned(),
                    message: format!("the frame {:?} holds no message", char::from(tag)),
                })
            })
        }))
    }

    /// The message that the frame of `tag` and `text` holds, or `None` when it
    /// holds none.
    fn of(tag: u8, text: &str) -> Option<Self> {
        let mut fields = Fields(text);
        let message = match tag {
            tag::TEST => Self::Test {
                function: fields.text()?,
                case: fields.optional()?.pop(),
                blocked: fields.list(Fields::changed)?,
                suppressed: fields.list(Fields::text)?,
            },
            tag::REPLAY => Self::Replay {
                function: fields.text()?,
                case: fields.optional()?.pop(),
                index: fields.number()?,
                met: fields.flag()?,
            },
            tag::READY => Self::Ready,
            tag::RELOADS => Self::Reloads,
            tag::LOADED => Self::Loaded,
            tag::FORKED => Self::Forked(fields.number()?),
            tag::READER => Self::Reader(fields.number()?),
            tag::FACTS => Self::Facts(Box::new(fields.facts()?)),
            tag::INTERRUPTED => Self::Interrupted,
            tag::PROJECT => {
                Self::Error(Error::project(fields.text()?).raised_in(fields.optional()?.pop()))
            }
            tag::INTERNAL => Self::Error(internal(panic::Caught {
                part: fields.text()?,
                message: fields.text()?,
            })),
            tag::TEST_THREAD => Self::TestThread(fields.text()?),
            tag::LOAD_THREAD => Self::LoadThread(fields.text()?),
            tag::BESIDE => Self::Beside {
                words: fields.text()?,
                frame: fields.optional()?.pop(),
            },
            tag::UNDO_RAISED => Self::UndoRaised,
            tag::CHANGED => Self::Changed(fields.changed()?),
            tag::KEPT => Self::Kept(fields.number()?),
            tag::VERDICT => Self::Verdict(fields.verdict()?),
            tag::REFUSED => Self::Refused(fields.text()?),
            tag::TAKEN => Self::Taken,
            tag::ENDED => Self::Ended(fields.number()?),
            _ => return None,
        };
        fields.0.is_empty().then_some(message)
    }
}

/// The fields of a frame that are left to read.
struct Fields<'a>(&'a str);

impl Fields<'_> {
    /// Takes the next field, which `Puts::text` wrote.
    fn text(&mut self) -> Option<String> {
        let (length, rest) = self.0.split_once('\0')?;
        let length: usize = length.parse().ok()?;
        let field = rest.get(..length)?;
        self.0 = &rest[length..];
        Some(field.to_owned())
    }

    /// Takes the next field as a number.
    fn number<N: FromStr>(&mut self) -> Option<N> {
        self.text()?.parse().ok()
    }

    /// Takes the next field as a verdict, which `Puts::verdict` wrote.
    fn verdict(&mut self) -> Option<Verdict> {
        Some(match self.text()?.as_str() {
            code::verdict::HOLDS => Verdict::Holds,
            code::verdict::FAILS => Verdict::Fails,
            code::verdict::RAISES => Verdict::Raises,
            code::verdict::REFUSED => Verdict::Refused,
            _ => return None,
        })
    }

    /// Takes the next field as a flag, which `Puts::flag` wrote as `1` or `0`.
    fn flag(&mut self) -> Option<bool> {
        match self.text()?.as_str() {
            "1" => Some(true),
            "0" => Some(false),
            _ => None,
        }
    }

    /// Takes a count, then that many items, each of which `item` takes.
    fn list<I>(&mut self, mut item: impl FnMut(&mut Self) -> Option<I>) -> Option<Vec<I>> {
        let count: usize = self.number()?;
        (0..count).map(|_| item(self)).collect()
    }

    /// Takes an option, which `Puts::optional` wrote as a list of no field or
    /// one.
    /// Gives the list, which `pop` turns into the option.
    fn optional(&mut self) -> Option<Vec<String>> {
        let list = self.list(Self::text)?;
        (list.len() <= 1).then_some(list)
    }

    /// Takes a stock that a case left changed or unchecked, which
    /// `Puts::changed` wrote.
    fn changed(&mut self) -> Option<Changed> {
        Some(Changed {
            key: self.text()?,
            name: self.text()?,
            unchecked: self.flag()?,
            case: self.text()?,
        })
    }

    /// Takes the facts of a case, which `Puts::facts` wrote.
    fn facts(&mut self) -> Option<Facts> {
        let pair = |fields: &mut Self| Some((fields.text()?, fields.text()?));
        Some(Facts {
            form: self.list(pair)?,
            called: match self.text()?.as_str() {
                code::called::RETURNED => Called::Returned,
                code::called::RAISED => Called::Raised {
                    exception: self.text()?,
                    notes: self.list(Self::text)?,
                    whence: self.optional()?.pop(),
                    assertion: self.flag()?,
                },
                code::called::SKIPPED => Called::Skipped(self.text()?),
                code::called::BLOCKED => Called::Blocked(self.text()?),
                _ => return None,
            },
            with: self.optional()?.pop(),
            mark: if self.flag()? {
                Some((self.text()?, self.flag()?))
            } else {
                None
            },
            path: self.list(Self::path_fault)?,
            swallowed: self.list(|fields| {
                Some(Swallowed {
                    with: fields.number()?,
                    skipped: fields.number()?,
                    last: fields.number()?,
                    piece: fields.flag()?,
                })
            })?,
            tries: self.list(|fields| {
                Some(Try {
                    lines: fields.number()?..=fields.number()?,
                    except: if fields.flag()? {
                        Some(fields.number()?..=fields.number()?)
                    } else {
                        None
                    },
                })
            })?,
            refused: self.optional()?.pop(),
            expectations: self.list(|fields| {
                Some(Expectation {
                    index: fields.number()?,
                    text: fields.text()?,
                    in_order: fields.list(Self::flag)?.pop(),
                    shown: fields.list(Self::shown)?.pop(),
                    alone: fields.list(Self::verdict)?.pop(),
                    replay: fields.flag()?,
                })
            })?,
            missed: self.list(Self::text)?,
            stated: self.flag()?,
            pieces: self.number()?,
            loaded: self.list(Self::text)?,
            warned: self.list(|fields| Some((fields.number()?, fields.text()?)))?,
        })
    }

    /// Takes a fault of a path, which `Puts::path_fault` wrote.
    fn path_fault(&mut self) -> Option<PathFault> {
        Some(PathFault {
            line: self.number()?,
            reached: if self.flag()? {
                Some((self.number()?, self.text()?))
            } else {
                None
            },
            how: match self.text()?.as_str() {
                code::how::DID_NOT_RUN => How::DidNotRun,
                code::how::ONE_WAY => How::OneWay,
                _ => return None,
            },
        })
    }

    /// Takes what an expectation that did not hold shows.
    fn shown(&mut self) -> Option<Shown> {
        Some(match self.text()?.as_str() {
            code::shown::VALUES => Shown::Values {
                expected: self.text()?,
                reading: self.text()?,
                why: self.optional()?.pop(),
            },
            code::shown::ITEMS => Shown::Items {
                heading: self.text()?,
                items: self.list(Self::text)?,
            },
            code::shown::NOTES => Shown::Notes(self.list(Self::text)?),
            _ => return None,
        })
    }
}

/// The fields of a frame that are written so far. Each method writes what the
/// method of [`Fields`] of the same name takes.
struct Puts(String);

impl Puts {
    /// Puts `field` after its length in bytes and a NUL, so that a field holds
    /// any text, a NUL too.
    fn text(&mut self, field: &str) {
        self.0.push_str(&field.len().to_string());
        self.0.push('\0');
        self.0.push_str(field);
    }

    /// Puts `number` as a field.
    fn number(&mut self, number: impl Display) {
        self.text(&number.to_string());
    }

    /// Puts `verdict` as a field.
    fn verdict(&mut self, verdict: Verdict) {
        self.text(match verdict {
            Verdict::Holds => code::verdict::HOLDS,
            Verdict::Fails => code::verdict::FAILS,
            Verdict::Raises => code::verdict::RAISES,
            Verdict::Refused => code::verdict::REFUSED,
        });
    }

    /// Puts `set` as `1` or `0`.
    fn flag(&mut self, set: bool) {
        self.text(if set { "1" } else { "0" });
    }

    /// Puts the count of `items`, then each item, which `item` puts.
    fn list<I>(&mut self, items: &[I], mut item: impl FnMut(&mut Self, &I)) {
        self.number(items.len());
        for each in items {
            item(self, each);
        }
    }

    /// Puts `value` as a list of no field or one.
    fn optional(&mut self, value: Option<&str>) {
        self.list(value.as_slice(), |puts, value| puts.text(value));
    }

    /// Puts a stock that a case left changed or unchecked.
    fn changed(&mut self, changed: &Changed) {
        self.text(&changed.key);
        self.text(&changed.name);
        self.flag(changed.unchecked);
        self.text(&changed.case);
    }

    /// Puts the facts of a case.
    fn facts(&mut self, facts: &Facts) {
        self.list(&facts.form, |puts, (first, second)| {
            puts.text(first);
            puts.text(second);
        });
        match &facts.called {
            Called::Returned => self.text(code::called::RETURNED),
            Called::Raised {
                exception,
                notes,
                whence,
                assertion,
            } => {
                self.text(code::called::RAISED);
                self.text(exception);
                self.list(notes, |puts, note| puts.text(note));
                self.optional(whence.as_deref());
                self.flag(*assertion);
            }
            Called::Skipped(reason) => {
                self.text(code::called::SKIPPED);
                self.text(reason);
            }
            Called::Blocked(words) => {
                self.text(code::called::BLOCKED);
                self.text(words);
            }
        }
        self.optional(facts.with.as_deref());
        self.flag(facts.mark.is_some());
        if let Some((assert, held)) = &facts.mark {
            self.text(assert);
            self.flag(*held);
        }
        self.list(&facts.path, Self::path_fault);
        self.list(&facts.swallowed, |puts, swallow| {
            puts.number(swallow.with);
            puts.number(swallow.skipped);
            puts.number(swallow.last);
            puts.flag(swallow.piece);
        });
        self.list(&facts.tries, |puts, attempt| {
            puts.number(attempt.lines.start());
            puts.number(attempt.lines.end());
            puts.flag(attempt.except.is_some());
            if let Some(except) = &attempt.except {
                puts.number(except.start());
                puts.number(except.end());
            }
        });
        self.optional(facts.refused.as_deref());
        self.list(&facts.expectations, |puts, expectation| {
            puts.number(expectation.index);
            puts.text(&expectation.text);
            puts.list(expectation.in_order.as_slice(), |puts, held| {
                puts.flag(*held);
            });
            puts.list(expectation.shown.as_slice(), Self::shown);
            puts.list(expectation.alone.as_slice(), |puts, verdict| {
                puts.verdict(*verdict);
            });
            puts.flag(expectation.replay);
        });
        self.list(&facts.missed, |puts, words| puts.text(words));
        self.flag(facts.stated);
        self.number(facts.pieces);
        self.list(&facts.loaded, |puts, words| puts.text(words));
        self.list(&facts.warned, |puts, (line, words)| {
            puts.number(line);
            puts.text(words);
        });
    }

    /// Puts a fault of a path.
    fn path_fault(&mut self, fault: &PathFault) {
        self.number(fault.line);
        self.flag(fault.reached.is_some());
        if let Some((at, name)) = &fault.reached {
            self.number(at);
            self.text(name);
        }
        self.text(match fault.how {
            How::DidNotRun => code::how::DID_NOT_RUN,
            How::OneWay => code::how::ONE_WAY,
        });
    }

    /// Puts what an expectation that did not hold shows.
    fn shown(&mut self, shown: &Shown) {
        match shown {
            Shown::Values {
                expected,
                reading,
                why,
            } => {
                self.text(code::shown::VALUES);
                self.text(expected);
                self.text(reading);
                self.optional(why.as_deref());
            }
            Shown::Items { heading, items } => {
                self.text(code::shown::ITEMS);
                self.text(heading);
                self.list(items, |puts, item| puts.text(item));
            }
            Shown::Notes(notes) => {
                self.text(code::shown::NOTES);
                self.list(notes, |puts, note| puts.text(note));
            }
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn a_frame_reads_back_as_its_tag_and_its_text() {
        let mut pipe = Vec::new();
        write(&mut pipe, b'r', "ValueError: é").expect("a Vec takes the write");
        write(&mut pipe, b'p', "").expect("a Vec takes the write");
        let mut from = pipe.as_slice();
        assert_eq!(
            read(&mut from).expect("a whole frame reads"),
            Some((b'r', "ValueError: é".to_owned())),
            "the first frame, with text that is not ASCII"
        );
        assert_eq!(
            read(&mut from).expect("a whole frame reads"),
            Some((b'p', String::new())),
            "the second frame, with no text"
        );
        assert_eq!(
            read(&mut from).expect("the end reads"),
            None,
            "the pipe ends between frames"
        );
    }

    #[test]
    fn a_frame_shorter_than_its_length_is_an_unexpected_end() {
        let mut pipe = Vec::new();
        write(&mut pipe, b'r', "ValueError: boom").expect("a Vec takes the write");
        for cut in 1..pipe.len() {
            let error = read(&mut &pipe[..cut]).expect_err("a cut frame does not read");
            assert_eq!(
                error.kind(),
                ErrorKind::UnexpectedEof,
                "a frame cut after {cut} bytes"
            );
        }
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
        each.extend([
            Message::Replay {
                function: text("test_one"),
                case: Some(text("few")),
                index: 2,
                met: true,
            },
            Message::Replay {
                function: text("test_one"),
                case: None,
                index: 2,
                met: false,
            },
            Message::Ready,
            Message::Reloads,
            Message::Loaded,
            Message::Forked(4321),
            Message::Reader(4322),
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
            Message::TestThread(text("thread A raised ValueError")),
            Message::LoadThread(text("thread L raised ValueError")),
            Message::Beside {
                words: text("Users.restore raised OSError"),
                frame: Some(text("raised in restore() at stocks.py:31")),
            },
            Message::UndoRaised,
            Message::Changed(Changed {
                key: text("stocks:Users"),
                name: text("Users"),
                unchecked: true,
                case: String::new(),
            }),
            Message::Kept(libc::SIGTERM),
            Message::Verdict(Verdict::Holds),
            Message::Verdict(Verdict::Fails),
            Message::Verdict(Verdict::Raises),
            Message::Verdict(Verdict::Refused),
            Message::Refused(text("purba cannot fork to read an expectation alone")),
            Message::Taken,
            Message::Ended(256),
        ]);
        each.extend(facts_of_each_call(text));
        each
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

    /// The message of a test with no case and no name of a check, with a case,
    /// a blocked stock and two names, and with one name.
    fn tests_of_each_shape(text: impl Fn(&str) -> String) -> Vec<Message> {
        vec![
            Message::Test {
                function: text("test_one"),
                case: None,
                blocked: Vec::new(),
                suppressed: Vec::new(),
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
            },
            Message::Test {
                function: text("test_one"),
                case: None,
                blocked: Vec::new(),
                suppressed: vec![text("stock-parameter-set")],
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
    const VARIANTS: usize = 20;

    /// The name of the variant of `message`. A variant that this match lacks
    /// fails to compile. The count above it must then grow, and
    /// `each_variant` must send the new one.
    const fn variant(message: &Message) -> &'static str {
        match message {
            Message::Test { .. } => "Test",
            Message::Replay { .. } => "Replay",
            Message::Ready => "Ready",
            Message::Reloads => "Reloads",
            Message::Loaded => "Loaded",
            Message::Forked(_) => "Forked",
            Message::Reader(_) => "Reader",
            Message::Facts(_) => "Facts",
            Message::Interrupted => "Interrupted",
            Message::Error(_) => "Error",
            Message::TestThread(_) => "TestThread",
            Message::LoadThread(_) => "LoadThread",
            Message::Beside { .. } => "Beside",
            Message::UndoRaised => "UndoRaised",
            Message::Changed(_) => "Changed",
            Message::Kept(_) => "Kept",
            Message::Verdict(_) => "Verdict",
            Message::Refused(_) => "Refused",
            Message::Taken => "Taken",
            Message::Ended(_) => "Ended",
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

    /// The internal error of a frame of `tag` that holds no message.
    fn no_message(tag: char) -> Error {
        internal(panic::Caught {
            part: "execution".to_owned(),
            message: format!("the frame {tag:?} holds no message"),
        })
    }

    /// The bytes of a frame that holds no message, and the internal error that
    /// it reads as.
    pub fn holding_no_message() -> (Vec<u8>, Error) {
        let mut pipe = Vec::new();
        write(&mut pipe, tag::ENDED, "1\0x").expect("a Vec takes the write");
        (pipe, no_message(char::from(tag::ENDED)))
    }

    #[test]
    fn a_frame_that_holds_no_message_reads_as_an_internal_error() {
        let frames: [(u8, &str, &str); 8] = [
            (tag::FACTS, "9\0cut", "a field longer than the frame"),
            (b'?', "", "a tag of no message"),
            (tag::FORKED, "1\0x", "a pid that is no number"),
            (tag::REPLAY, "1\0a", "a replay with one of its two fields"),
            (tag::ENDED, "1\0x", "a wait status that is no number"),
            (tag::KEPT, "1\0x", "a signal that is no number"),
            (tag::READY, "1\0x", "a field left over"),
            (
                tag::FACTS,
                "1\x0001\x002",
                "a flag of the facts that is neither 0 nor 1",
            ),
        ];
        let mut pipe = Vec::new();
        for (tag, text, _) in frames {
            write(&mut pipe, tag, text).expect("a Vec takes the write");
        }
        let mut from = pipe.as_slice();
        for (tag, _, what) in frames {
            let read = Message::read(&mut from)
                .expect("a whole frame reads")
                .expect("a frame is left");
            assert_eq!(
                read.map_err(|error| format!("{error:?}"))
                    .map(|message| format!("{message:?}")),
                Err(format!("{:?}", no_message(char::from(tag)))),
                "{what}"
            );
        }
    }
}
