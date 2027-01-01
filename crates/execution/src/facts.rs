//! Each fact of a case that the order reads, and each line beside an outcome,
//! with no Python in them.

use purba_assertion::{Swallowed, Try, Verdict};
use purba_errors::{Error, Shown};
use serde::{Deserialize, Serialize};

/// The step that a line or a thread charges: the load, for its module, or the
/// test that a test's process ran, for its case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    Load,
    Test,
}

/// A line beside the outcome of a case, or beside a load, as the code that
/// finds its fault gives it. The decision:
/// `docs/decisions/a-line-beside-an-outcome-travels-whole.md`
#[derive(Debug, Serialize, Deserialize)]
pub struct Line {
    /// The check that names the fault, if one does.
    pub check: Option<String>,
    pub words: String,
    /// The rows under the line, if it has any.
    pub rows: Option<String>,
    pub charges: Step,
    /// Whether purba asks for no replay of the case after this line.
    pub ends_replays: bool,
}

impl Line {
    /// The project error that a tester reads as this line: its check in
    /// brackets, then its words, with its rows under them.
    #[must_use]
    pub fn error(self) -> Error {
        let words = match self.check {
            Some(check) => format!("[{check}] {}", self.words),
            None => self.words,
        };
        Error::project(words).raised_in(self.rows)
    }
}

/// How a line of a path failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum How {
    /// The line did not run.
    DidNotRun,
    /// The branch on the line went one way only.
    OneWay,
}

/// A fault of a path of a case. `line` is the line of the test. `reached` is
/// the line and the name of the code that the test reached from it, when that
/// code is not the test's own. `how` says how the line of the fault failed: the
/// reached line when there is one, or else the line of the test.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathFault {
    pub line: usize,
    pub reached: Option<(usize, String)>,
    pub how: How,
}

/// What the call of a test gave.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Called {
    /// The call returned.
    #[default]
    Returned,
    /// The call raised. `exception` is the type and the message of the
    /// exception, `notes` each line of its notes, `whence` names the frame that
    /// it came from when that is not the test's own, and `assertion` says
    /// whether it is an `AssertionError`.
    Raised {
        exception: String,
        notes: Vec<String>,
        whence: Option<String>,
        assertion: bool,
    },
    /// `skip_if` switched the test off, so the call never ran: the reason.
    Skipped(String),
    /// The test takes a stock that an earlier case left changed or unchecked,
    /// so nothing was built and the call never ran: the words that block it.
    /// The zygote hands it on before any step of the order reads the facts.
    Blocked(String),
}

/// Each fact of a case that the order reads, with no Python in it.
///
/// It holds the first fault of each check of the form, each beside the name of
/// its check, and what the call gave. It holds the text of a `with` whose
/// entry or cleanup raised what the call raised, and the last marked assert
/// beside whether it held. It holds each fault of the paths, each `with` that
/// swallowed a raise, and each `try` of the test. It holds why no reader read
/// an expectation alone, when the test's process could not fork one or a wait
/// took one.
/// It holds one record of each expectation that the case read, in order or
/// alone, or that a replay must read alone. It holds the words of each missed
/// `try` and of a piece that failed, whether the test states an expectation,
/// and how many pieces held. It holds the words of each warning of the load
/// that a suppression of the module let through, and the words of each
/// distinct warning of the case in turn, each beside the line that it sorts
/// at. It holds in the same way the words of what `CPython` ignored in the load,
/// when a suppression of the module let it through, and then in the case.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Facts {
    pub form: Vec<(String, String)>,
    pub called: Called,
    pub with: Option<String>,
    pub mark: Option<(String, bool)>,
    pub path: Vec<PathFault>,
    pub swallowed: Vec<Swallowed>,
    pub tries: Vec<Try>,
    pub refused: Option<String>,
    pub expectations: Vec<Expectation>,
    pub missed: Vec<String>,
    pub stated: bool,
    pub pieces: usize,
    pub loaded: Vec<String>,
    pub warned: Vec<(usize, String)>,
    pub ignored: Vec<(usize, String)>,
}

impl Facts {
    /// Whether an expectation or a piece of the test failed, or a `try` of one path missed.
    pub fn failed(&self) -> bool {
        let mut read = self.expectations.iter();
        // A raise that a `with` swallowed shows, and gives no reading in order.
        !self.missed.is_empty()
            || read.any(|read| read.in_order == Some(false) || read.shown.is_some())
    }
}

/// What a replay read of its expectation. A value that did not hold is the
/// `repr` that its failure shows, for a check that shows one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Found {
    Holds,
    Fails(Option<String>),
    /// The reading raised, or the replay gave no verdict.
    Raises(Option<Raise>),
    Refused,
}

/// A raise of a replay: the type and the message of the exception, and the rows
/// under them, as a case that raised shows them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Raise {
    pub exception: String,
    pub rows: Option<String>,
}

impl Found {
    /// What the `facts` of a replay say of the expectation at `index`, its own. A
    /// `with` that swallowed the raise of the reading leaves none to name.
    pub fn of(facts: Facts, index: usize) -> Self {
        if facts
            .form
            .iter()
            .any(|(check, _)| check == "assert-in-reading")
        {
            return Self::Refused;
        }
        let read = facts
            .expectations
            .into_iter()
            .find(|expectation| expectation.index == index);
        match (read.map(|read| (read.in_order, read.shown)), facts.called) {
            (Some((Some(true), _)), _) => Self::Holds,
            (Some((Some(false), Some(Shown::Notes(_)))), _) => Self::Raises(None),
            (Some((Some(false), Some(Shown::Values { reading, .. }))), _) => {
                Self::Fails(Some(reading))
            }
            (Some((Some(false), _)), _) => Self::Fails(None),
            (
                _,
                Called::Raised {
                    exception,
                    notes,
                    whence,
                    ..
                },
            ) => Self::Raises(Some(Raise {
                exception,
                rows: purba_kit::under(&notes, whence),
            })),
            _ => Self::Raises(None),
        }
    }

    /// The verdict of the reading.
    #[must_use]
    pub const fn verdict(&self) -> Verdict {
        match self {
            Self::Holds => Verdict::Holds,
            Self::Fails(_) => Verdict::Fails,
            Self::Raises(_) => Verdict::Raises,
            Self::Refused => Verdict::Refused,
        }
    }
}

/// One expectation of a case: its index in the module and its text, whether
/// it held when the case read it in order, what it shows when it did not hold
/// or a `with` swallowed its raise or the raise of a cleanup in its place, its
/// verdict when read alone, and whether a replay must read it alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Expectation {
    pub index: usize,
    pub text: String,
    pub in_order: Option<bool>,
    pub shown: Option<Shown>,
    pub alone: Option<Verdict>,
    pub replay: bool,
}

#[cfg(test)]
impl Expectation {
    /// The record of the expectation at `index` with `text`, which no process
    /// read.
    pub(crate) fn unread(index: usize, text: &str) -> Self {
        Self {
            index,
            text: text.to_owned(),
            in_order: None,
            shown: None,
            alone: None,
            replay: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_replay_gives_what_its_facts_say_of_its_own_expectation() {
        let read = |index, in_order, shown| Expectation {
            in_order,
            shown,
            ..Expectation::unread(index, "assert x == 1")
        };
        let value = Shown::Values {
            expected: "1".to_owned(),
            reading: "2".to_owned(),
            why: None,
        };
        let raised = Called::Raised {
            exception: "OSError: down".to_owned(),
            notes: Vec::new(),
            whence: None,
            assertion: false,
        };
        let found_down = Found::Raises(Some(Raise {
            exception: "OSError: down".to_owned(),
            rows: None,
        }));
        let returned = Called::Returned;
        let own = |in_order, shown| vec![read(0, Some(false), None), read(1, in_order, shown)];
        for (row, called, expectations, found) in [
            (
                "it held",
                returned.clone(),
                own(Some(true), None),
                Found::Holds,
            ),
            (
                "it held, and a later step raised",
                raised.clone(),
                own(Some(true), None),
                Found::Holds,
            ),
            (
                "it did not hold",
                returned.clone(),
                own(Some(false), Some(value)),
                Found::Fails(Some("2".to_owned())),
            ),
            (
                "it did not hold, and shows no value",
                returned.clone(),
                own(Some(false), None),
                Found::Fails(None),
            ),
            (
                "a `with` swallowed its raise",
                returned.clone(),
                own(Some(false), Some(Shown::Notes(Vec::new()))),
                Found::Raises(None),
            ),
            ("it raised", raised, own(None, None), found_down),
            (
                "the test did not reach it",
                returned,
                own(None, None),
                Found::Raises(None),
            ),
        ] {
            let facts = Facts {
                called,
                expectations,
                ..Facts::default()
            };
            assert_eq!(Found::of(facts, 1), found, "{row}");
        }
    }
}
