//! The recorder of each warning that `CPython` shows, until the watch takes it.

use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Mutex, PoisonError};

use purba_kit::plain;
use pyo3::exceptions::PySyntaxWarning;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyAnyMethods, PyType, PyTypeMethods};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, pyclass, pymethods};

use crate::process::cpython_writes;
use crate::whence;

/// Where a process stands, for each warning that `CPython` shows.
pub enum Stage {
    /// No warning counts, and `CPython` shows each one.
    Off,
    /// The module loads, and Python names its file, or the `__init__.py` of a
    /// package around it, by one of these texts. A warning counts when a frame of
    /// such a file runs, so a warning as the module compiles does not.
    Load(Vec<String>),
    /// The code of the module ended, and purba collects what it left in a cycle. So each
    /// warning is the load's. It holds the line that runs meanwhile, which is none of the
    /// tester's.
    Collect(Option<Place>),
    /// The inputs of the test build.
    Build,
    /// The test runs, with the code of its function when it has one.
    Call(Option<Py<PyAny>>),
    /// The stocks of the test undo.
    Undo,
}

/// A file and a line of it.
type Place = (String, usize);

/// What led to a warning that counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum At {
    /// The load of the module.
    Load,
    /// The build of the inputs, while fixtures called nothing yet.
    Build,
    /// The fixture, or the method of a stock, that fixtures called last, and its
    /// line that was running, if one was. `undo` says whether the stocks undo.
    Fixture {
        name: String,
        line: Option<usize>,
        undo: bool,
    },
    /// The line of the test that was running.
    Line(usize),
    /// The call of the test, while no line of the test was running.
    Call,
    /// The undo of the stocks, while fixtures called nothing yet.
    Undo,
}

impl At {
    /// The line that it sorts at: the load and the build first, the call with no line of the
    /// test after each line, and the undo last.
    pub const fn sorts_at(&self) -> usize {
        match self {
            Self::Load | Self::Build | Self::Fixture { undo: false, .. } => 0,
            Self::Line(line) => *line,
            Self::Call => usize::MAX - 1,
            Self::Undo | Self::Fixture { undo: true, .. } => usize::MAX,
        }
    }
}

/// A warning that counts: what led to it, and what `CPython` would show of it.
pub struct Warned {
    pub at: At,
    pub category: String,
    pub message: String,
    /// The line that warned. `CPython` names the line that runs as it closes a file, so there is
    /// none where only purba runs.
    pub place: Option<Place>,
}

/// The words of each distinct warning of `warned` in turn, beside the line it
/// sorts at: what led to it, then what `CPython` shows of it, its file named
/// from the root of `folders`. The build sorts first, the call with no line of
/// the test after each line, and the undo last.
pub fn said(folders: &whence::Folders, warned: &[Warned]) -> Vec<(usize, String)> {
    let mut said: Vec<(usize, String)> = Vec::new();
    for warning in warned {
        let line = warning.at.sorts_at();
        let led = match &warning.at {
            At::Load => "importing the file gave".to_owned(),
            At::Build => "the build of its inputs gave".to_owned(),
            At::Fixture { name, line, .. } => line.map_or_else(
                || format!("{name} gave"),
                |line| format!("line {line} of {name} gave"),
            ),
            At::Line(line) => format!("line {line} gave"),
            At::Call => "the call of the test gave".to_owned(),
            At::Undo => "the undo of its stocks gave".to_owned(),
        };
        let place = warning
            .place
            .as_ref()
            .map_or_else(String::new, |(file, line)| {
                format!(" ({}:{line})", whence::from_root(folders, file))
            });
        let words = format!("{led} {}: {}{place}", warning.category, warning.message);
        if !said.iter().any(|(_, held)| *held == words) {
            said.push((line, words));
        }
    }
    said
}

/// What fixtures called: its name, its code when it has one, and each thread of the
/// test that ran before a fingerprint around a reading.
// shortcut: a thread that a stock keeps from one fingerprint to the next counts as the
// test's; ask what started a thread once a tester meets such a warning.
type Called = (String, Option<Py<PyAny>>, Vec<Py<PyAny>>);

/// Takes the place of `warnings._showwarnmsg_impl`, which `CPython` calls for
/// each warning that its filters show, unless the test replaced
/// `warnings.showwarning`:
/// <https://github.com/python/cpython/blob/v3.12.0/Lib/warnings.py#L96-L112>
/// It keeps each warning that the stage counts, and hands each other to the
/// function it replaced. A `SyntaxWarning` counts in no stage: `CPython` warns
/// it as it compiles a source, and an import that finds the module in
/// `__pycache__` returns before it compiles:
/// <https://github.com/python/cpython/blob/v3.12.14/Lib/importlib/_bootstrap_external.py#L1128>
/// From 3.14, a `catch_warnings(record=True)` keeps its record in a context
/// when `sys.flags.context_aware_warnings` is set, and leaves this place as it
/// was. So a warning while such a record is open goes
/// to the function it replaced, which records it there:
/// <https://github.com/python/cpython/blob/v3.14.0/Lib/_py_warnings.py#L133-L137>
#[pyclass(frozen)]
pub struct Recorder {
    shown: Py<PyAny>,
    context: Option<Py<PyAny>>,
    stage: Mutex<Stage>,
    /// What fixtures called last in this stage.
    called: Mutex<Option<Called>>,
    kept: Mutex<Vec<Warned>>,
    /// Whether [`Recorder::lets_go`] runs.
    lets_go: AtomicBool,
}

#[pymethods]
impl Recorder {
    fn __call__(&self, warning: &Bound<'_, PyAny>) -> PyResult<()> {
        let py = warning.py();
        if self.lets_go.load(SeqCst) {
            let message = warning.getattr("message")?.str()?;
            if message.contains("was never awaited")? {
                return Ok(());
            }
        }
        let compiled = warning
            .getattr("category")?
            .cast::<PyType>()?
            .is_subclass_of::<PySyntaxWarning>()?;
        let recorded = match &self.context {
            Some(context) => !context.call0(py)?.getattr(py, "log")?.is_none(py),
            None => false,
        };
        let at = if compiled || recorded {
            None
        } else {
            self.at(py)?
        };
        let Some(at) = at else {
            if !recorded {
                cpython_writes();
            }
            return self.shown.call1(py, (warning,)).map(drop);
        };
        let text = |of: &Bound<'_, PyAny>| of.str().map(|text| plain(&text));
        let place = (
            text(&warning.getattr("filename")?)?,
            warning.getattr("lineno")?.extract()?,
        );
        let place = Some(place).filter(|place| !self.collects_at(place));
        let kept = Warned {
            at,
            category: text(&warning.getattr("category")?.getattr("__name__")?)?,
            message: text(&warning.getattr("message")?)?,
            place,
        };
        self.kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(kept);
        Ok(())
    }
}

impl Recorder {
    fn collects_at(&self, place: &Place) -> bool {
        let stage = self.stage.lock().unwrap_or_else(PoisonError::into_inner);
        matches!(&*stage, Stage::Collect(Some(line)) if line == place)
    }

    /// What led to a warning or an ignored exception now, or `None` when it does not count.
    pub fn at(&self, py: Python<'_>) -> PyResult<Option<At>> {
        let calling = self.calling(py)?;
        let (files, code) = match &*self.stage.lock().unwrap_or_else(PoisonError::into_inner) {
            Stage::Off => return Ok(None),
            Stage::Collect(_) => return Ok(Some(At::Load)),
            Stage::Build => return self.fixture(py, false).map(Some),
            Stage::Undo => return self.fixture(py, true).map(Some),
            Stage::Load(files) => (Some(files.clone()), None),
            Stage::Call(_) if calling => return self.fixture(py, false).map(Some),
            Stage::Call(code) => (None, code.as_ref().map(|code| code.clone_ref(py))),
        };
        // At the load, a warning counts only when a frame of the module or of its
        // packages led to it. In the call, a warning that no line of the test led
        // to belongs to the call.
        let unled = files.is_none().then_some(At::Call);
        let Some(mut frame) = whence::running(py) else {
            return Ok(unled);
        };
        while !frame.is_none() {
            let held = frame.getattr("f_code")?;
            for file in files.iter().flatten() {
                if held.getattr("co_filename")?.eq(file.as_str())? {
                    return Ok(Some(At::Load));
                }
            }
            if let Some(code) = &code
                && held.is(code)
            {
                return Ok(Some(
                    frame
                        .getattr("f_lineno")?
                        .extract()
                        .map_or(At::Call, At::Line),
                ));
            }
            frame = frame.getattr("f_back")?;
        }
        Ok(unled)
    }

    /// What led to a warning of the build, or of the undo when `undo` says so:
    /// what fixtures called last, at its line that runs now. A warning as the
    /// call lets go of its locals finds no line, since the frame is gone then.
    fn fixture(&self, py: Python<'_>, undo: bool) -> PyResult<At> {
        let called = self
            .called
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map(|(name, code, _)| (name.clone(), code.as_ref().map(|code| code.clone_ref(py))));
        let Some((name, code)) = called else {
            return Ok(if undo { At::Undo } else { At::Build });
        };
        let mut line = None;
        let mut frame = whence::running(py);
        while let Some(held) = frame.filter(|frame| !frame.is_none()) {
            if let Some(code) = &code
                && held.getattr("f_code")?.is(code)
            {
                line = held.getattr("f_lineno")?.extract().ok();
            }
            frame = Some(held.getattr("f_back")?);
        }
        Ok(At::Fixture { name, line, undo })
    }

    /// Keeps what fixtures calls next, beside the threads that run already.
    pub fn calls(&self, name: String, code: Option<Py<PyAny>>, beside: Vec<Py<PyAny>>) {
        let called = Some((name, code, beside));
        *self.called.lock().unwrap_or_else(PoisonError::into_inner) = called;
    }

    /// Whether what fixtures called since the stage began, or since
    /// [`Recorder::returned`], runs in this thread. It can start threads of its own, and
    /// each thread that ran before it is the test's.
    fn calling(&self, py: Python<'_>) -> PyResult<bool> {
        let beside: Vec<_> = match &*self.called.lock().unwrap_or_else(PoisonError::into_inner) {
            Some((_, _, beside)) if beside.is_empty() => return Ok(true),
            Some((_, _, beside)) => beside.iter().map(|thread| thread.clone_ref(py)).collect(),
            None => return Ok(false),
        };
        let thread = py.import("threading")?.call_method0("current_thread")?;
        Ok(!beside.iter().any(|one| one.is(&thread)))
    }

    /// Lets go of `held`, which purba kept from a task that it cancelled, with no warning that
    /// nothing awaited it. What other code still holds goes on to warn.
    pub fn lets_go(&self, held: Vec<Py<PyAny>>) {
        self.lets_go.store(true, SeqCst);
        drop(held);
        self.lets_go.store(false, SeqCst);
    }

    /// Forgets what fixtures called last.
    pub fn returned(&self) {
        *self.called.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// Sets the stage that each later warning meets, in which fixtures called
    /// nothing yet.
    pub fn set(&self, stage: Stage) {
        self.returned();
        *self.stage.lock().unwrap_or_else(PoisonError::into_inner) = stage;
    }

    /// Sets the stage in which purba collects what the load left in a cycle.
    ///
    /// # Errors
    ///
    /// Python could not name the line that runs.
    pub fn collects(&self, py: Python<'_>) -> PyResult<()> {
        let line = whence::running(py).map(|frame| -> PyResult<_> {
            let file = frame.getattr("f_code")?.getattr("co_filename")?;
            Ok((plain(&file.str()?), frame.getattr("f_lineno")?.extract()?))
        });
        self.set(Stage::Collect(line.transpose()?));
        Ok(())
    }

    /// Each warning kept since the last take, in the order they came. Each
    /// later warning counts in no stage until [`Recorder::set`] sets one.
    pub fn take(&self) -> Vec<Warned> {
        self.set(Stage::Off);
        std::mem::take(&mut *self.kept.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

static RECORDER: PyOnceLock<Py<Recorder>> = PyOnceLock::new();

/// The recorder, which takes the place of `warnings._showwarnmsg_impl` once
/// per process, or in a process that this process forked from.
///
/// # Panics
///
/// Python holds no module `warnings`, or the module refused the recorder.
pub fn recorder(py: Python<'_>) -> &'static Recorder {
    RECORDER
        .get_or_try_init(py, || {
            let warnings = py.import("warnings")?;
            let recorder = Py::new(
                py,
                Recorder {
                    shown: warnings.getattr("_showwarnmsg_impl")?.unbind(),
                    context: warnings.getattr("_get_context").ok().map(Bound::unbind),
                    stage: Mutex::new(Stage::Off),
                    called: Mutex::new(None),
                    kept: Mutex::new(Vec::new()),
                    lets_go: AtomicBool::new(false),
                },
            )?;
            warnings.setattr("_showwarnmsg_impl", &recorder)?;
            Ok::<_, PyErr>(recorder)
        })
        .expect("the recorder takes the place of warnings._showwarnmsg_impl")
        .get()
}
