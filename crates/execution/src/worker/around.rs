//! The fingerprint of each stock around each reading. The process that reads an
//! expectation takes them: the test's process, a reader or a replay. It sends the
//! first fault to purba as the error in place of the case's outcome.

use std::fs::File;
use std::sync::{Mutex, MutexGuard, PoisonError};

use pyo3::exceptions::PyKeyboardInterrupt;
use pyo3::{Py, PyAny, PyErr, PyResult, Python};

use purba_fixtures::{Undoing, Watched};

use crate::frame::Message;
use crate::process::pid;
use crate::{Error, interrupt, whence};

/// What the process holds from the call of its test on.
struct Held {
    /// The pid of the process that takes the fingerprints. A process that the test
    /// forks takes none.
    pid: libc::pid_t,
    frames: File,
    stocks: Option<(Watched, whence::Folders)>,
    before: Option<Vec<Py<PyAny>>>,
    /// Whether the case has its fault, after which no fingerprint is taken.
    refused: bool,
}

static AROUND: Mutex<Option<Held>> = Mutex::new(None);

fn held() -> MutexGuard<'static, Option<Held>> {
    AROUND.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Holds a copy of the pipe of frames of the process `pid`.
pub fn hold(pid: libc::pid_t, frames: &File) {
    if let Ok(frames) = frames.try_clone() {
        *held() = Some(Held {
            pid,
            frames,
            stocks: None,
            before: None,
            refused: false,
        });
    }
}

/// Keeps the stocks that the case built.
pub fn keep(stocks: Watched, folders: &whence::Folders) {
    if let Some(held) = held().as_mut() {
        held.stocks = Some((stocks, folders.clone()));
    }
}

/// Lets go of the stocks, before their undo.
pub fn let_go() {
    let stocks = held()
        .as_mut()
        .map(|held| (held.stocks.take(), held.before.take()));
    drop(stocks);
}

/// Says that this process is a reader, which the process of the case forked.
pub fn reader() {
    if let Some(held) = held().as_mut() {
        held.pid = pid();
    }
}

/// Whether the case has its fault.
pub fn refused() -> bool {
    held().as_ref().is_some_and(|held| held.refused)
}

/// Says that a reader sent the fault of the case.
pub fn reader_refused() {
    if let Some(held) = held().as_mut() {
        held.refused = true;
    }
}

/// Takes the fingerprint of each stock before the reading of `text`.
pub fn before(py: Python<'_>, text: &str) -> PyResult<()> {
    if let Some((prints, _)) = take(py, "before", text)?
        && let Some(held) = held().as_mut()
    {
        held.before = Some(prints);
    }
    Ok(())
}

/// Takes the fingerprint of each stock after the reading of `text`, and refuses the
/// case where one differs.
pub fn after(py: Python<'_>, text: &str) -> PyResult<()> {
    let Some(before) = held().as_mut().and_then(|held| held.before.take()) else {
        return Ok(());
    };
    let Some((after, stocks)) = take(py, "after", text)? else {
        return Ok(());
    };
    if let Some((name, first, second)) = stocks.changed(py, &before, &after) {
        refuse(changed(&name, text, &first, &second));
    }
    Ok(())
}

/// The fingerprints now, and the stocks. `None` when this process takes none, or when
/// one raised.
fn take(py: Python<'_>, when: &str, text: &str) -> PyResult<Option<(Vec<Py<PyAny>>, Watched)>> {
    // The code of a fingerprint can fork, so no lock is held across it.
    let (stocks, folders) = {
        let held = held();
        let Some(held) = held.as_ref().filter(|held| held.pid == pid() && !held.refused) else {
            return Ok(None);
        };
        let Some((stocks, folders)) = &held.stocks else {
            return Ok(None);
        };
        (stocks.clone_ref(py), folders.clone())
    };
    let undoing = Undoing {
        shown: Box::new(|file: &str| whence::from_root(&folders, file)),
        frame: Box::new(|err: &PyErr| whence::of(py, &folders, err, None)),
        kept: Box::new(interrupt::kept_now),
        calls: Box::new(|_, _| Ok(())),
    };
    match stocks.prints(py, &undoing) {
        Ok(prints) => Ok(Some((prints, stocks))),
        Err(None) => Err(PyKeyboardInterrupt::new_err(())),
        Err(Some((words, rows))) => {
            refuse(raised(&words, when, text, rows));
            Ok(None)
        }
    }
}

/// Sends `error` in place of the outcome of the case.
fn refuse(error: Error) {
    if let Some(held) = held().as_mut() {
        held.refused = true;
        drop(Message::Error(error).write(&mut held.frames));
    }
}

/// The words that `variable` names, for the blind rating.
fn form(variable: &str) -> String {
    std::env::var(variable).unwrap_or_default()
}

fn changed(name: &str, text: &str, first: &str, second: &str) -> Error {
    let check = "[stock-changed-in-reading]";
    let rows = Some(format!("before  {first}\nafter   {second}"));
    let (words, rows) = match form("PURBA_PROTO_CHANGED").as_str() {
        "states-the-rule" => (
            format!(
                "{check} reading {text} changed the stock {name}: a check reads what the act \
                 made, and changes nothing"
            ),
            None,
        ),
        "names-the-moment" => (
            format!(
                "{check} the stock {name} changed while purba read {text}; change it in the act, \
                 and assert the result"
            ),
            rows,
        ),
        _ => (
            format!(
                "{check} {text} changed the stock {name} as purba read it; make that change in \
                 the act"
            ),
            rows,
        ),
    };
    Error::project(words).raised_in(rows)
}

fn raised(words: &str, when: &str, text: &str, rows: Option<String>) -> Error {
    match form("PURBA_PROTO_RAISED").as_str() {
        "states-the-rule" => {
            Error::project(format!("{words} {when} purba read {text}")).raised_in(rows)
        }
        "names-the-moment" => {
            Error::project(format!("{when} purba read {text}, {words}")).raised_in(rows)
        }
        _ => {
            let row = format!("{when} purba read {text}");
            let rows = rows.map_or_else(|| row.clone(), |rows| format!("{row}\n{rows}"));
            Error::project(words.to_owned()).raised_in(Some(rows))
        }
    }
}
