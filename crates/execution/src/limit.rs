//! The time limit of a process, as the process itself sees it: its clock, the ask of the
//! guard, and the rows of its stack. The guard turns the clock, as `process/clock.rs` says.
//!
//! `docs/decisions/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md`

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::SeqCst};
use std::sync::{Mutex, PoisonError};

use purba_config::Seconds;
use pyo3::exceptions::PyKeyboardInterrupt;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyAnyMethods, PyCFunction, PyDict, PyDictMethods, PyModule, PyStringMethods};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, pyclass, pymethods};
use serde::{Deserialize, Serialize};

use crate::process::{self, ASK, Clock, Timed, pid};
use crate::worker::task;
use crate::{Error, interrupt, whence};

/// What the time limit did to a process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Past {
    /// The limit, in seconds.
    pub limit: u32,
    /// The process went on when the guard asked it to stop, so the guard killed it.
    pub killed: bool,
    /// An interrupt reached the run before the limit.
    pub interrupted: bool,
    /// Each call of the project's own code that ran at the ask, the innermost first.
    pub rows: Option<String>,
}

impl Past {
    /// The words of a load or an end that ran past the limit: `what`, and the limit.
    pub fn words(&self, what: &str) -> String {
        let killed = if self.killed {
            "; it went on when asked to stop, so purba killed it"
        } else {
            ""
        };
        format!("{what} ran past {} s{killed}", self.limit)
    }

    /// The project error of a load or an end that ran past the limit.
    pub fn error(self, what: &str) -> Error {
        Error::project(self.words(what)).raised_in(self.rows)
    }

    /// This, with `row` above its rows.
    pub fn under(self, row: &str) -> Self {
        let rows = self
            .rows
            .map_or_else(|| row.to_owned(), |rows| format!("{row}\n{rows}"));
        Self {
            rows: Some(rows),
            ..self
        }
    }
}

/// Whether the guard asked this process to stop, or the reader that this process forked.
static ASKED: AtomicBool = AtomicBool::new(false);

/// Whether an undo runs, which the ask never cuts.
static UNDOES: AtomicBool = AtomicBool::new(false);

/// Whether the `atexit` functions run, which the ask stops and no interrupt does.
static EXITS: AtomicBool = AtomicBool::new(false);

/// Whether this process has no limit, because a debugger runs in it.
static LIFTED: AtomicBool = AtomicBool::new(false);

/// The clock of this process, as the number of its [`Timed`].
static MINE: AtomicU8 = AtomicU8::new(0);

/// The limit of this process, in seconds, which a reader that it forks takes too.
static LIMIT: AtomicU32 = AtomicU32::new(0);

/// The folders of the run, which the path of each row starts from.
static FOLDERS: Mutex<Option<whence::Folders>> = Mutex::new(None);

/// Keeps the `folders` of the run for the rows.
pub fn shows(folders: &whence::Folders) {
    *FOLDERS.lock().unwrap_or_else(PoisonError::into_inner) = Some(folders.clone());
}

const EACH: [Timed; 4] = [Timed::Load, Timed::End, Timed::Test, Timed::Reader];

fn mine() -> &'static Clock {
    process::clock(EACH[usize::from(MINE.load(SeqCst))])
}

/// Starts the limit of what is `timed`, which this process runs from now on.
pub fn start(py: Python<'_>, timed: Timed, limit: Seconds) {
    MINE.store(timed as u8, SeqCst);
    LIMIT.store(limit.get(), SeqCst);
    if holds(py) {
        process::clock(timed).start(pid(), limit);
    }
}

/// Whether a limit holds here, since no debugger runs.
fn holds(py: Python<'_>) -> bool {
    !LIFTED.load(SeqCst) && !process::followed(py) && !purba_kit::debugged(py)
}

/// Starts the limit of what is `timed` in the process `child`, which this one just forked.
/// So a fork hook that hangs has a limit too.
pub fn start_forked(py: Python<'_>, timed: Timed, child: libc::pid_t, limit: Seconds) {
    if holds(py) {
        process::clock(timed).start_forked(child, limit);
    }
}

/// Starts the limit of the process `reader`, which reads one expectation alone: this one, or
/// one that it just forked. It has the limit of the case.
pub fn start_reader(py: Python<'_>, reader: libc::pid_t) {
    let limit = Seconds::new(LIMIT.load(SeqCst));
    if reader == pid() {
        start(py, Timed::Reader, limit);
    } else {
        start_forked(py, Timed::Reader, reader, limit);
    }
}

/// Ends the limit of this process. What passed stays for [`taken`].
pub fn end() {
    mine().end(pid());
}

/// Runs `work` while the clock of this process stands still.
pub fn still<R>(work: impl FnOnce() -> R) -> R {
    let (clock, own) = (mine(), pid());
    clock.hold(own, true);
    let done = work();
    clock.hold(own, false);
    done
}

/// Whether the guard asked this process to stop.
pub fn asked() -> bool {
    ASKED.load(SeqCst)
}

/// The raise that stops a case.
pub fn raise() -> PyErr {
    ASKED.store(true, SeqCst);
    PyKeyboardInterrupt::new_err("purba stopped this at its time limit")
}

/// Runs `undo`, which the ask does not cut.
pub fn undoing<R>(undo: impl FnOnce() -> R) -> R {
    let outer = UNDOES.swap(true, SeqCst);
    let done = undo();
    UNDOES.store(outer, SeqCst);
    done
}

/// Runs `functions`, the `atexit` functions of this process, which the ask stops.
pub fn exiting<R>(functions: impl FnOnce() -> R) -> R {
    EXITS.store(true, SeqCst);
    let done = functions();
    EXITS.store(false, SeqCst);
    done
}

/// Whether an `atexit` function or a fork hook of purba's own fork runs now. The ask stops
/// it, and no interrupt does.
fn hooks() -> bool {
    EXITS.load(SeqCst) || process::own()
}

/// Whether the ask stopped an `atexit` function or a fork hook that runs now.
pub fn stopped_hook() -> bool {
    hooks() && asked()
}

/// Takes what the limit did to the process of what is `timed`, once that ended.
pub fn taken(timed: Timed) -> Option<Past> {
    // A process that the tester's own SIGUSR1 ended wrote its stack too, and no later line
    // may show it.
    let stacks = process::take_stacks();
    let stopped = process::clock(timed).take()?;
    let folders = FOLDERS.lock().unwrap_or_else(PoisonError::into_inner);
    Some(Past {
        limit: stopped.limit,
        killed: stopped.killed,
        interrupted: stopped.interrupted,
        rows: folders
            .as_ref()
            .and_then(|folders| rows(folders, &String::from_utf8_lossy(&stacks))),
    })
}

/// A row for each call of the project's own code in the last stack of `stacks`, as
/// `faulthandler` writes it:
/// <https://github.com/python/cpython/blob/v3.14.4/Python/traceback.c#L1033-L1090>
fn rows(folders: &whence::Folders, stacks: &str) -> Option<String> {
    let (_, last) = stacks.rsplit_once("(most recent call first):\n")?;
    let rows: Vec<String> = last
        .lines()
        .filter_map(|line| {
            let (file, at) = line
                .trim_start()
                .strip_prefix("File \"")?
                .split_once("\", line ")?;
            let (line, name) = at.split_once(" in ")?;
            let shown = whence::from_root(folders, &unescaped(file));
            // A path under the root starts at the root.
            let own = !shown.starts_with(['/', '<']) && !shown.contains("-packages/");
            own.then(|| format!("in {}() at {shown}:{line}", unescaped(name)))
        })
        .collect();
    (!rows.is_empty()).then(|| rows.join("\n"))
}

/// `text`, where `faulthandler` wrote each character beyond ASCII as `\xe9`, `\u20ac` or
/// `\U0001f600`.
fn unescaped(text: &str) -> String {
    let mut whole = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('\\') {
        whole.push_str(&rest[..at]);
        rest = &rest[at..];
        let length = match rest.as_bytes().get(1) {
            Some(b'x') => 4,
            Some(b'u') => 6,
            Some(b'U') => 10,
            _ => 0,
        };
        let read = rest
            .get(2..length)
            .and_then(|digits| u32::from_str_radix(digits, 16).ok())
            .and_then(char::from_u32);
        let taken = if let Some(character) = read {
            whole.push(character);
            length
        } else {
            whole.push('\\');
            1
        };
        rest = &rest[taken..];
    }
    whole + rest
}

/// Takes the place of Python's own handler of [`ASK`] in the processes that purba forks.
#[pyclass(frozen)]
struct Ask {
    faulthandler: Py<PyModule>,
    signal: Py<PyAny>,
    /// The handler that the signal had before.
    before: Py<PyAny>,
}

static HANDLER: PyOnceLock<Py<Ask>> = PyOnceLock::new();

#[pymethods]
impl Ask {
    fn __call__(&self, py: Python<'_>, signum: i32, _frame: &Bound<'_, PyAny>) -> PyResult<()> {
        if !EACH.iter().any(|&timed| process::clock(timed).asked(pid())) {
            // The tester's code sent the signal, and has no handler of its own.
            self.leave(py)?;
            py.import("_signal")?
                .call_method1("raise_signal", (signum,))?;
            return Ok(());
        }
        ASKED.store(true, SeqCst);
        task::show(py)?;
        let cuts = interrupt::calls() || hooks();
        if cuts && !UNDOES.load(SeqCst) && task::stop(py, true)?.unwrap_or(true) {
            return Err(raise());
        }
        Ok(())
    }
}

impl Ask {
    /// Gives the signal back the handler that it had.
    fn leave(&self, py: Python<'_>) -> PyResult<()> {
        self.faulthandler.call_method1(py, "unregister", (ASK,))?;
        self.signal.call1(py, (ASK, &self.before)).map(drop)
    }
}

/// Lets the guard ask this process, and each process that it forks, to stop. The ask first
/// writes the stack of the main thread, also while C code runs.
///
/// # Errors
///
/// Python refused the handler or the hook.
pub fn arm(py: Python<'_>) -> PyResult<()> {
    let signal = py.import("_signal")?;
    let set = signal.getattr("signal")?;
    let mut before = signal.getattr("getsignal")?.call1((ASK,))?;
    if before.is_none() {
        before = signal.getattr("SIG_DFL")?;
    }
    let faulthandler = py.import("faulthandler")?;
    let ask = Py::new(
        py,
        Ask {
            faulthandler: faulthandler.clone().unbind(),
            signal: set.clone().unbind(),
            before: before.unbind(),
        },
    )?;
    set.call1((ASK, &ask))?;
    if process::stacks() >= 0 {
        let kwargs = PyDict::new(py);
        kwargs.set_item("file", process::stacks())?;
        kwargs.set_item("all_threads", false)?;
        kwargs.set_item("chain", true)?;
        faulthandler
            .getattr("register")?
            .call((ASK,), Some(&kwargs))?;
    }
    drop(HANDLER.set(py, ask));
    lifts(py)
}

/// Gives [`ASK`] back its handler in a process that the tester's code forks.
pub fn give_back(py: Python<'_>) -> PyResult<()> {
    let Some(ask) = HANDLER.get(py) else {
        return Ok(());
    };
    let now = py.import("_signal")?.getattr("getsignal")?.call1((ASK,))?;
    if now.is(ask) {
        ask.get().leave(py)
    } else {
        Ok(())
    }
}

/// Takes the limit away once the tester's code calls a debugger. `breakpoint()` and each
/// `pdb.Pdb` tell an audit hook:
/// <https://docs.python.org/3.14/library/audit_events.html>
fn lifts(py: Python<'_>) -> PyResult<()> {
    let hook = PyCFunction::new_closure(py, None, None, |args, _kwargs| -> PyResult<()> {
        let event = args.get_item(0)?;
        let event = event.cast::<pyo3::types::PyString>()?.to_cow()?;
        let calls = match &*event {
            "builtins.breakpoint" => {
                std::env::var_os("PYTHONBREAKPOINT").is_none_or(|named| named != "0")
            }
            "pdb.Pdb" => true,
            _ => false,
        };
        if calls {
            LIFTED.store(true, SeqCst);
            end();
        }
        Ok(())
    })?;
    py.import("sys")?
        .getattr("addaudithook")?
        .call1((hook,))
        .map(drop)
}
