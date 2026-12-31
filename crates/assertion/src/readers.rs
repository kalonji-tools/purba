//! What a case's expectations need from the process that reads them.

use pyo3::{PyErr, PyResult, Python};
use serde::{Deserialize, Serialize};
use std::ops::Range;

use crate::judge::Judged;

/// What a reading of one expectation gave: it held, it did not hold, it
/// raised, or an assert ran inside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    Holds,
    Fails,
    Raises,
    Refused,
}

/// What the first expectation of a case learns from its process.
///
/// This process is the reader of the expectation at an index; or it gives the
/// verdict of each reader that it forked, and why it forked no more, when
/// something other than an interrupt stopped it; or it leaves each later
/// expectation to a replay.
#[derive(Debug, PartialEq, Eq)]
pub enum Alone {
    Reader(usize),
    Read(Vec<(usize, Verdict)>, Option<Stop>),
    Replay,
}

/// Why the case's process forked no more readers: the operating system
/// refused the fork, in the words of the refusal, or another wait of the test
/// took the reader of the expectation at an index.
#[derive(Debug, PartialEq, Eq)]
pub enum Stop {
    Refused(String),
    Reaped(usize),
}

/// Which expectations of its test a replay reads: its own alone, or its own
/// after each one before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reads {
    Alone,
    InOrder,
}

/// What a reader or a replay met at its expectation. No `repr` of a value ran
/// yet, so only a process that shows the value takes one.
pub enum Reached<'a, 'py> {
    /// The expectation held.
    Holds,
    /// The expectation did not hold.
    Fails(&'a Judged<'a, 'py>),
    /// The test raised before its verdict, or ended with no raise and no
    /// verdict.
    Raises(Option<&'a PyErr>),
    /// An assert ran inside the reading.
    Refused,
}

impl Reached<'_, '_> {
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

/// How a process that reads one expectation ends: a reader, or a replay. Also what
/// it does after each step of the test, and around each reading.
pub trait Ends: Sync {
    /// Ends the process, with what it `reached`.
    fn end(&self, reached: &Reached<'_, '_>) -> !;

    /// Says that the statement, the entry of a `with` or the reading at `line`
    /// ended. Gives the words of the first change of the warning filters that it
    /// refuses since the last such call.
    ///
    /// # Errors
    ///
    /// A signal handler raised, or Python could not compare the warning filters.
    fn passed(&self, py: Python<'_>, line: usize) -> PyResult<Option<String>>;

    /// Says that this process reads the expectation `text` next.
    ///
    /// # Errors
    ///
    /// A raise that belongs to the test landed in what the process did before the
    /// reading: the first interrupt, or a raise of a signal handler.
    fn before(&self, py: Python<'_>, text: &str) -> PyResult<()>;

    /// Says that this process read the expectation `text`, and that the reading
    /// did not raise.
    ///
    /// # Errors
    ///
    /// As for [`Self::before`].
    fn after(&self, py: Python<'_>, text: &str) -> PyResult<()>;
}

/// What the expectations and the steps of one case need from the process that
/// runs it. Each process answers `alone` itself, since no default knows what
/// the process holds.
///
/// ```compile_fail,E0046
/// struct Clean;
///
/// impl purba_assertion::Ends for Clean {
///     fn end(&self, _reached: &purba_assertion::Reached<'_, '_>) -> ! {
///         std::process::exit(0)
///     }
///
///     fn passed(&self, _: pyo3::Python<'_>, _: usize) -> pyo3::PyResult<Option<String>> {
///         Ok(None)
///     }
///
///     fn before(&self, _: pyo3::Python<'_>, _: &str) -> pyo3::PyResult<()> {
///         Ok(())
///     }
///
///     fn after(&self, _: pyo3::Python<'_>, _: &str) -> pyo3::PyResult<()> {
///         Ok(())
///     }
/// }
///
/// impl purba_assertion::Readers for Clean {}
/// ```
pub trait Readers: Ends {
    /// Reads each expectation in `later` alone, as the case reaches its first
    /// expectation: forks a reader for each, one at a time, and waits for
    /// each. Forks none, and gives [`Alone::Replay`], when a reader cannot
    /// stand for the case's process: a Python thread other than the main one
    /// is alive, and a fork keeps only the thread that called it; or the
    /// case's process holds a file descriptor or a shared mapping of memory
    /// that it did not hold as it started, and a fork shares it.
    ///
    /// # Errors
    ///
    /// Python could not list the threads, or a signal handler raised as it listed
    /// them.
    fn alone(&self, py: Python<'_>, later: Range<usize>) -> PyResult<Alone>;

    /// Names what the case replaced: a hook of the process, which it puts back,
    /// or the events of the watch of the paths. Gives `None` when the case
    /// replaced none.
    fn replaced(&self, _py: Python<'_>) -> Option<Replaced> {
        None
    }
}

/// What a case or a module replaced that a test keeps: the first hook of the
/// process that it replaced, by its name, or the events that the watch of the
/// paths set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Replaced {
    Hook(&'static str),
    Events,
}

impl Replaced {
    /// The rule that a replacement breaks.
    pub const RULE: &'static str = "a test keeps purba's hooks";

    /// The name of what was replaced.
    #[must_use]
    pub const fn what(self) -> &'static str {
        match self {
            Self::Hook(name) => name,
            Self::Events => "the events of sys.monitoring that purba watches with",
        }
    }
}
