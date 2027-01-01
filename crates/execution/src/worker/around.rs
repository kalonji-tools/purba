//! The fingerprints around a reading. The process that reads an expectation is the
//! test's process, a reader or a replay. It takes the fingerprint of each stock
//! before and after the reading. It sends the first fault to purba as the error that
//! takes the place of the outcome. purba then takes no more fingerprints around a
//! reading of the case.

use std::fs::File;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use pyo3::types::PyAnyMethods;
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python};

use purba_fixtures::{Stocks, Undoing, Watched};
use purba_kit::{DebuggerOff, Next};

use super::send;
use crate::frame::Message;
use crate::process::pid;
use crate::{Error, interrupt, watch, whence};

/// What a process of a case holds for the readings of its test.
struct Held {
    /// The process that takes the fingerprints. A process that the test forks
    /// takes none.
    pid: libc::pid_t,
    frames: File,
    /// The stocks from their build to their undo, beside the folders that the
    /// line of a raise reads.
    stocks: Option<Arc<(Watched, whence::Folders)>>,
    /// The fingerprints before the reading that runs now.
    before: Option<Vec<Py<PyAny>>>,
    /// The name of the test, unless it is `async`.
    sync: Option<String>,
    /// When an async test takes its next fingerprints, and the text of the reading.
    next: Option<(When, String)>,
    /// Whether purba has the fault of the case.
    sent: bool,
}

static HELD: Mutex<Option<Held>> = Mutex::new(None);

/// The code of a fingerprint can fork, so no caller holds the lock across a call
/// of one.
fn held() -> MutexGuard<'static, Option<Held>> {
    HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Holds a copy of the pipe of frames of the process `pid`. Without one, the
/// process takes no fingerprint.
pub fn hold(pid: libc::pid_t, frames: &File) {
    if let Ok(frames) = frames.try_clone() {
        *held() = Some(Held {
            pid,
            frames,
            stocks: None,
            before: None,
            sync: None,
            next: None,
            sent: false,
        });
    }
}

/// Keeps the `stocks` that the case built, and the `folders` that the line of a
/// raise reads. `sync` names the test, unless it is `async`.
pub fn keep(py: Python<'_>, stocks: &Stocks, sync: Option<&str>, folders: &whence::Folders) {
    if let Some(held) = held().as_mut() {
        held.stocks = Some(Arc::new((stocks.watched(py), folders.clone())));
        held.sync = sync.map(str::to_owned);
    }
}

/// Lets go of the stocks, so that their undo is the last to hold them.
pub fn let_go() {
    let kept = held()
        .as_mut()
        .map(|held| (held.stocks.take(), held.before.take()));
    drop(kept);
}

/// Says that this process is a reader, which the process of the case forked.
pub fn reads() {
    if let Some(held) = held().as_mut() {
        held.pid = pid();
    }
}

/// Whether purba has the fault of the case.
pub fn sent() -> bool {
    held().as_ref().is_some_and(|held| held.sent)
}

/// Says that a reader sent the fault of the case.
pub fn reader_sent() {
    if let Some(held) = held().as_mut() {
        held.sent = true;
    }
}

/// Whether purba takes a fingerprint before a reading, or after it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum When {
    Before,
    After,
}

/// Takes the fingerprint of each stock before the reading of `text`. An async test takes
/// them as it awaits [`awaits`].
///
/// # Errors
///
/// A raise that belongs to the test: the first interrupt, or a raise of a signal
/// handler.
pub fn before(py: Python<'_>, text: &str) -> PyResult<()> {
    start(py, When::Before, text)
}

/// Takes the fingerprint of each stock after the reading of `text`, and refuses
/// the case when one changed. An async test does so as it awaits [`awaits`].
///
/// # Errors
///
/// As for [`before`], also as purba compares and shows two fingerprints.
pub fn after(py: Python<'_>, text: &str) -> PyResult<()> {
    start(py, When::After, text)
}

fn start(py: Python<'_>, when: When, text: &str) -> PyResult<()> {
    let is_async = held().as_mut().is_some_and(|held| {
        let is_async = held.stocks.is_some() && held.sync.is_none();
        held.next = is_async.then(|| (when, text.to_owned()));
        is_async
    });
    if is_async {
        return Ok(());
    }
    let Some(take) = Take::new(when, text) else {
        return Ok(());
    };
    match take.on(py)? {
        // A sync test has no stock whose fingerprint is a coroutine function.
        Next::Gives(_) | Next::Awaits(..) => Ok(()),
    }
}

/// What an async test awaits to take the fingerprints that the last [`before`] or [`after`]
/// left to it, if any.
///
/// # Errors
///
/// As for [`after`].
pub fn awaits(py: Python<'_>) -> PyResult<Option<Bound<'_, PyAny>>> {
    let _off = DebuggerOff::new(py);
    let next = held().as_mut().and_then(|held| held.next.take());
    let take = next.and_then(|(when, text)| Take::new(when, &text));
    take.map(|take| purba_kit::awaits(py, take.on(py)?))
        .transpose()
}

/// The fingerprints of each stock, which purba takes one after the other.
struct Take {
    when: When,
    text: String,
    kept: Arc<(Watched, whence::Folders)>,
    prints: Vec<Py<PyAny>>,
}

impl Take {
    /// `None` when this process takes none.
    fn new(when: When, text: &str) -> Option<Self> {
        let kept = held()
            .as_ref()
            .filter(|held| held.pid == pid() && !held.sent)
            .filter(|held| when == When::Before || held.before.is_some())
            .and_then(|held| held.stocks.clone())?;
        Some(Self {
            when,
            text: text.to_owned(),
            kept,
            prints: Vec::new(),
        })
    }

    /// Takes each fingerprint left, up to the first that a coroutine gives.
    fn on(mut self, py: Python<'_>) -> PyResult<Next> {
        while self.prints.len() < self.kept.0.len() {
            let index = self.prints.len();
            let kept = interrupt::kept_now();
            let gave = {
                let (stocks, folders) = &*self.kept;
                stocks.starts(py, index, &undoing(py, folders))
            };
            if let Ok(gave) = &gave
                && self.kept.0.is_async(py, index)
            {
                let gave = gave.clone().unbind();
                let then = move |py: Python<'_>, gave: PyResult<Py<PyAny>>| {
                    let _off = DebuggerOff::new(py);
                    let gave = gave.map(|gave| gave.into_bound(py));
                    if self.took(py, index, gave, kept)? {
                        self.on(py)
                    } else {
                        Ok(Next::Gives(py.None()))
                    }
                };
                return Ok(Next::Awaits(gave, Box::new(then)));
            }
            if !self.took(py, index, gave, kept)? {
                return Ok(Next::Gives(py.None()));
            }
        }
        self.end(py)?;
        Ok(Next::Gives(py.None()))
    }

    /// Keeps the fingerprint at `index` from what its call `gave`. When that raised, it
    /// refuses the case, and says that no other fingerprint counts.
    fn took(
        &mut self,
        py: Python<'_>,
        index: usize,
        gave: PyResult<Bound<'_, PyAny>>,
        kept: bool,
    ) -> PyResult<bool> {
        let taken = {
            let (stocks, folders) = &*self.kept;
            stocks.ends(py, index, gave, kept, &undoing(py, folders))
        };
        watch::printed(py);
        match taken? {
            Ok(print) => {
                self.prints.push(print);
                Ok(true)
            }
            Err((words, under)) => {
                let when = match self.when {
                    When::Before => "before",
                    When::After => "after",
                };
                let row = format!("{when} purba read {}", self.text);
                let rows = under.map_or_else(|| row.clone(), |under| format!("{row}\n{under}"));
                refuse(Error::project(words).raised_in(Some(rows)));
                Ok(false)
            }
        }
    }

    /// Keeps the fingerprints before the reading, or compares those after it with them.
    fn end(self, py: Python<'_>) -> PyResult<()> {
        if self.when == When::Before {
            if let Some(held) = held().as_mut() {
                held.before = Some(self.prints);
            }
            return Ok(());
        }
        let Some(before) = held().as_mut().and_then(|held| held.before.take()) else {
            return Ok(());
        };
        let (stocks, folders) = &*self.kept;
        let changed = stocks.changed(py, &before, &self.prints, &undoing(py, folders));
        watch::printed(py);
        if let Some((stock, first, second)) = changed? {
            let text = &self.text;
            let words = format!(
                "[stock-changed-in-reading] the stock {stock} changed while purba read {text}; \
                 change it in the act, and assert the result"
            );
            let rows = format!("before  {first}\nafter   {second}");
            refuse(Error::project(words).raised_in(Some(rows)));
        }
        Ok(())
    }
}

/// How fixtures runs the code of a fingerprint around a reading.
fn undoing<'a>(py: Python<'a>, folders: &'a whence::Folders) -> Undoing<'a> {
    Undoing {
        sync: held().as_ref().and_then(|held| held.sync.clone()),
        runs: Box::new(|function, args, kwargs| {
            purba_kit::tester(function.py(), || function.call(args, kwargs))
        }),
        shown: Box::new(|file: &str| whence::from_root(folders, file)),
        frame: Box::new(move |err: &PyErr| whence::of(py, folders, err, None)),
        kept: Box::new(interrupt::kept_now),
        calls: Box::new(move |name, function| watch::prints(py, name, function)),
        holds: Box::new(|_| ()),
        shares: Box::new(|_| Ok(Vec::new())),
    }
}

/// Sends `error` to purba, in place of the outcome of the case.
fn refuse(error: Error) {
    if let Some(held) = held().as_mut() {
        held.sent = true;
        send(&mut held.frames, &Message::Error(error));
    }
}
