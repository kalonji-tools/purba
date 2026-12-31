//! The fingerprints around a reading. The process that reads an expectation is the
//! test's process, a reader or a replay. It takes the fingerprint of each stock
//! before and after the reading. It sends the first fault to purba as the error that
//! takes the place of the outcome. purba then takes no more fingerprints around a
//! reading of the case.

use std::fs::File;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use pyo3::{Py, PyAny, PyErr, PyResult, Python};

use purba_fixtures::{Stocks, Undoing, Watched};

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
            sent: false,
        });
    }
}

/// Keeps the `stocks` that the case built, and the `folders` that the line of a
/// raise reads.
pub fn keep(py: Python<'_>, stocks: &Stocks, folders: &whence::Folders) {
    if let Some(held) = held().as_mut() {
        held.stocks = Some(Arc::new((stocks.watched(py), folders.clone())));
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

/// Takes the fingerprint of each stock before the reading of `text`.
///
/// # Errors
///
/// As for [`take`].
pub fn before(py: Python<'_>, text: &str) -> PyResult<()> {
    if let Some((prints, _)) = take(py, "before", text)?
        && let Some(held) = held().as_mut()
    {
        held.before = Some(prints);
    }
    Ok(())
}

/// Takes the fingerprint of each stock after the reading of `text`, and refuses
/// the case when one changed.
///
/// # Errors
///
/// As for [`take`], also as purba compares and shows two fingerprints.
pub fn after(py: Python<'_>, text: &str) -> PyResult<()> {
    let before = held().as_mut().and_then(|held| held.before.take());
    if let Some(before) = before
        && let Some((after, kept)) = take(py, "after", text)?
    {
        let (stocks, folders) = &*kept;
        let changed = stocks.changed(py, &before, &after, &undoing(py, folders));
        watch::printed(py);
        if let Some((stock, first, second)) = changed? {
            let words = format!(
                "[stock-changed-in-reading] the stock {stock} changed while purba read {text}; \
                 change it in the act, and assert the result"
            );
            let rows = format!("before  {first}\nafter   {second}");
            refuse(Error::project(words).raised_in(Some(rows)));
        }
    }
    Ok(())
}

/// How fixtures runs the code of a fingerprint around a reading.
fn undoing<'a>(py: Python<'a>, folders: &'a whence::Folders) -> Undoing<'a> {
    Undoing {
        shown: Box::new(|file: &str| whence::from_root(folders, file)),
        frame: Box::new(move |err: &PyErr| whence::of(py, folders, err, None)),
        kept: Box::new(interrupt::kept_now),
        calls: Box::new(move |name, function| watch::prints(py, name, function)),
        holds: Box::new(|_| ()),
    }
}

/// The fingerprints now, and the stocks that gave them. `None` when this process
/// takes none, or when one raised, which refuses the case.
type Taken = Option<(Vec<Py<PyAny>>, Arc<(Watched, whence::Folders)>)>;

/// Takes the fingerprint of each stock `when` purba read `text`.
///
/// # Errors
///
/// A raise that belongs to the test: the first interrupt, or a raise of a signal
/// handler.
fn take(py: Python<'_>, when: &str, text: &str) -> PyResult<Taken> {
    let kept = held()
        .as_ref()
        .filter(|held| held.pid == pid() && !held.sent)
        .and_then(|held| held.stocks.clone());
    let Some(kept) = kept else {
        return Ok(None);
    };
    let (stocks, folders) = &*kept;
    let taken = stocks.prints(py, &undoing(py, folders));
    watch::printed(py);
    match taken? {
        Ok(prints) => Ok(Some((prints, kept))),
        Err((words, under)) => {
            let row = format!("{when} purba read {text}");
            let rows = under.map_or_else(|| row.clone(), |under| format!("{row}\n{under}"));
            refuse(Error::project(words).raised_in(Some(rows)));
            Ok(None)
        }
    }
}

/// Sends `error` to purba, in place of the outcome of the case.
fn refuse(error: Error) {
    if let Some(held) = held().as_mut() {
        held.sent = true;
        send(&mut held.frames, &Message::Error(error));
    }
}
