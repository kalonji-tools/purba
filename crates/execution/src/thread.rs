//! The hook on `threading.excepthook` and `sys.unraisablehook`. It keeps each
//! exception that a thread raises until a worker takes it. The recorder of the
//! warnings that `CPython` shows keeps each warning of a case until a worker
//! takes it.

use std::sync::{Mutex, PoisonError};

use purba_assertion::Replaced;
use pyo3::exceptions::{PySyntaxWarning, PySystemExit};
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyAnyMethods, PyType, PyTypeMethods};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, pyclass, pymethods};

/// An exception that a thread raised: the thread, when Python gives one, and
/// `thread <name> raised <type>: <message>`.
pub struct Raised {
    pub thread: Option<Py<PyAny>>,
    pub text: String,
}

/// Takes the place of `threading.excepthook`. It keeps each exception but
/// `SystemExit` itself, then calls `threading.__excepthook__`, which prints the
/// traceback. It also holds the real `threading.enumerate` and
/// `threading.main_thread`, so a test that replaces either changes no owner.
///
/// It also takes the place of `sys.unraisablehook`, where `CPython` sends the
/// exception of a thread that `_thread` starts. It keeps that entry alone, and
/// then calls `sys.__unraisablehook__`, which prints each entry.
#[pyclass(frozen)]
pub struct Hook {
    default: Py<PyAny>,
    unraisable_default: Py<PyAny>,
    enumerate: Py<PyAny>,
    main_thread: Py<PyAny>,
    raised: Mutex<Vec<Raised>>,
}

#[pymethods]
impl Hook {
    fn __call__(&self, args: &Bound<'_, PyAny>) -> PyResult<()> {
        let kept = (|| {
            self.keep(
                &args.getattr("exc_type")?,
                &args.getattr("exc_value")?,
                args.getattr("thread")?,
            )
        })();
        self.default.call1(args.py(), (args,))?;
        kept
    }

    /// `CPython` names the entry of a thread that `_thread` starts by this
    /// message, followed by the function in 3.13 and later:
    /// <https://github.com/python/cpython/blob/v3.12.0/Modules/_threadmodule.c#L1088>
    /// <https://github.com/python/cpython/blob/v3.12.0/Python/errors.c#L1646>
    /// <https://github.com/python/cpython/blob/v3.13.0/Modules/_threadmodule.c#L343-L344>
    /// <https://github.com/python/cpython/blob/v3.14.0/Modules/_threadmodule.c#L365-L366>
    fn unraisable(&self, args: &Bound<'_, PyAny>) -> PyResult<()> {
        let py = args.py();
        let kept = (|| {
            let message = args.getattr("err_msg")?;
            if message.is_none()
                || !message
                    .str()?
                    .to_string()
                    .starts_with("Exception ignored in thread started by")
            {
                return Ok(());
            }
            self.keep(
                &args.getattr("exc_type")?,
                &args.getattr("exc_value")?,
                py.None().into_bound(py),
            )
        })();
        self.unraisable_default.call1(py, (args,))?;
        kept
    }
}

impl Hook {
    /// Python's own hook prints nothing for `SystemExit` alone, and prints a
    /// subclass of it:
    /// <https://github.com/python/cpython/blob/v3.14.0/Modules/_threadmodule.c#L2283-L2287>
    fn keep(
        &self,
        kind: &Bound<'_, PyAny>,
        value: &Bound<'_, PyAny>,
        thread: Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let py = kind.py();
        if kind.is(py.get_type::<PySystemExit>()) {
            return Ok(());
        }
        let name = if thread.is_none() {
            py.import("threading")?
                .getattr("get_ident")?
                .call0()?
                .str()?
                .to_string()
        } else {
            thread.getattr("name")?.str()?.to_string()
        };
        let exception = if value.is_none() {
            kind.getattr("__qualname__")?.str()?.to_string()
        } else {
            purba_kit::told(&PyErr::from_value(value.clone())).text
        };
        self.raised
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(Raised {
                thread: (!thread.is_none()).then(|| thread.unbind()),
                text: format!("thread {name} raised {exception}"),
            });
        Ok(())
    }

    /// Each exception kept since the last take, in the order threads raised them.
    pub fn take(&self) -> Vec<Raised> {
        std::mem::take(&mut *self.raised.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// The threads that are alive now, other than the main one.
    ///
    /// # Errors
    ///
    /// `threading.main_thread` raised.
    ///
    /// # Panics
    ///
    /// `threading.enumerate` did not give a list.
    pub fn others(&self, py: Python<'_>) -> PyResult<Vec<Py<PyAny>>> {
        let main = self.main_thread.call0(py)?;
        let alive = self
            .enumerate
            .call0(py)
            .and_then(|threads| threads.extract::<Vec<Py<PyAny>>>(py))
            .expect("threading.enumerate gives a list of threads");
        Ok(alive
            .into_iter()
            .filter(|thread| !thread.is(&main))
            .collect())
    }
}

static HOOK: PyOnceLock<Py<Hook>> = PyOnceLock::new();

/// The hook, which takes the place of `threading.excepthook` and
/// `sys.unraisablehook` once per process.
pub fn hook(py: Python<'_>) -> PyResult<&'static Py<Hook>> {
    HOOK.get_or_try_init(py, || {
        let threading = py.import("threading")?;
        let sys = py.import("sys")?;
        let hook = Py::new(
            py,
            Hook {
                default: threading.getattr("__excepthook__")?.unbind(),
                unraisable_default: sys.getattr("__unraisablehook__")?.unbind(),
                enumerate: threading.getattr("enumerate")?.unbind(),
                main_thread: threading.getattr("main_thread")?.unbind(),
                raised: Mutex::new(Vec::new()),
            },
        )?;
        threading.setattr("excepthook", &hook)?;
        sys.setattr("unraisablehook", hook.getattr(py, "unraisable")?)?;
        Ok(hook)
    })
}

/// The hook, once `hook` gave it, in this process or in a process that this
/// process forked from. Gives `None` before that.
pub fn taken(py: Python<'_>) -> Option<&'static Py<Hook>> {
    HOOK.get(py)
}

/// Names what the process replaced since the filters were last held: the first
/// place of `threading.excepthook` and `sys.unraisablehook` that holds anything
/// but the hook, which [`hooks_replaced`] puts back, or else the warning
/// filters, when they differ from those held, or hold them in another order.
/// Gives `None` when neither changed.
pub fn replaced(py: Python<'_>) -> Option<Replaced> {
    hooks_replaced(py)
        .map(Replaced::Hook)
        .or_else(|| filters_differ(py).then_some(Replaced::Filters))
}

/// The warning filters that a case or a load began with: a copy of
/// `warnings.filters`.
static FILTERS: Mutex<Option<Py<PyAny>>> = Mutex::new(None);

/// Holds a copy of `warnings.filters`, which [`replaced`] compares with the
/// filters it finds.
pub fn hold_filters(py: Python<'_>) {
    let held = purba_kit::filters(py)
        .and_then(|filters| filters.call_method0("copy"))
        .ok()
        .map(Bound::unbind);
    *FILTERS.lock().unwrap_or_else(PoisonError::into_inner) = held;
}

/// Whether `warnings.filters` differs from the filters held, by a filter or by
/// their order. No filters held is no difference, and neither are the filters
/// that an open `warns` set.
fn filters_differ(py: Python<'_>) -> bool {
    let held = FILTERS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map(|held| held.clone_ref(py));
    let Some(held) = held else {
        return false;
    };
    purba_kit::filters(py)
        .and_then(|filters| Ok(!filters.eq(held.bind(py))? && !purba_kit::set_by_warns(&filters)?))
        .is_ok_and(|differ| differ)
}

/// Puts the hook back in each place of `threading.excepthook` and
/// `sys.unraisablehook` that holds anything else, and names the first such
/// place. Gives `None` when both hold the hook, or before the hook takes them.
fn hooks_replaced(py: Python<'_>) -> Option<&'static str> {
    let hook = HOOK.get(py)?;
    let threading = py.import("threading").ok()?;
    let sys = py.import("sys").ok()?;
    let unraisable = hook.getattr(py, "unraisable").ok()?;
    let mut first = if threading
        .getattr("excepthook")
        .is_ok_and(|held| held.is(hook))
    {
        None
    } else {
        drop(threading.setattr("excepthook", hook));
        Some("threading.excepthook")
    };
    if !sys
        .getattr("unraisablehook")
        .and_then(|held| held.eq(&unraisable))
        .unwrap_or(false)
    {
        drop(sys.setattr("unraisablehook", &unraisable));
        first.get_or_insert("sys.unraisablehook");
    }
    first
}

/// Where a process stands, for each warning that `CPython` shows.
pub enum Stage {
    /// No warning counts, and `CPython` shows each one.
    Off,
    /// The module loads from the file that `Python` names by these words. A
    /// warning counts when a frame of that file runs, so a warning as the
    /// module compiles does not.
    Load(String),
    /// The inputs of the test build.
    Build,
    /// The test runs, with the code of its function when it has one.
    Call(Option<Py<PyAny>>),
    /// The stocks of the test undo.
    Undo,
}

/// What led to a warning that counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    /// The load of the module.
    Load,
    /// The build of the inputs.
    Build,
    /// The line of the test that was running.
    Line(usize),
    /// The call of the test, while no line of the test was running.
    Call,
    /// The undo of the stocks.
    Undo,
}

/// A warning that counts: what led to it, and what `CPython` would show of it.
pub struct Warned {
    pub at: At,
    pub category: String,
    pub message: String,
    pub file: String,
    pub line: usize,
}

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
    kept: Mutex<Vec<Warned>>,
}

#[pymethods]
impl Recorder {
    fn __call__(&self, warning: &Bound<'_, PyAny>) -> PyResult<()> {
        let py = warning.py();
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
            return self.shown.call1(py, (warning,)).map(drop);
        };
        let kept = Warned {
            at,
            category: warning
                .getattr("category")?
                .getattr("__name__")?
                .str()?
                .to_string(),
            message: warning.getattr("message")?.str()?.to_string(),
            file: warning.getattr("filename")?.str()?.to_string(),
            line: warning.getattr("lineno")?.extract()?,
        };
        self.kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(kept);
        Ok(())
    }
}

impl Recorder {
    /// What led to a warning now, or `None` when it does not count.
    fn at(&self, py: Python<'_>) -> PyResult<Option<At>> {
        let (file, code) = match &*self.stage.lock().unwrap_or_else(PoisonError::into_inner) {
            Stage::Off => return Ok(None),
            Stage::Build => return Ok(Some(At::Build)),
            Stage::Undo => return Ok(Some(At::Undo)),
            Stage::Load(file) => (Some(file.clone()), None),
            Stage::Call(code) => (None, code.as_ref().map(|code| code.clone_ref(py))),
        };
        // A warning at the load that no frame of the module led to does not
        // count, and one in the call that no line of the test led to is the
        // call's.
        let unled = file.is_none().then_some(At::Call);
        let Ok(mut frame) = py.import("sys")?.call_method1("_getframe", (0,)) else {
            return Ok(unled);
        };
        while !frame.is_none() {
            let held = frame.getattr("f_code")?;
            if let Some(file) = &file
                && held.getattr("co_filename")?.eq(file.as_str())?
            {
                return Ok(Some(At::Load));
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

    /// Sets the stage that each later warning meets.
    pub fn set(&self, stage: Stage) {
        *self.stage.lock().unwrap_or_else(PoisonError::into_inner) = stage;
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
                    kept: Mutex::new(Vec::new()),
                },
            )?;
            warnings.setattr("_showwarnmsg_impl", &recorder)?;
            Ok::<_, PyErr>(recorder)
        })
        .expect("the recorder takes the place of warnings._showwarnmsg_impl")
        .get()
}

/// Puts the filter `always` first, so that each warning shows whatever
/// filters `PYTHONWARNINGS` or `-W` set.
///
/// # Panics
///
/// Python holds no module `warnings`, or its `simplefilter` raised.
pub fn show_every_warning(py: Python<'_>) {
    py.import("warnings")
        .and_then(|warnings| warnings.call_method1("simplefilter", ("always",)))
        .expect("warnings.simplefilter puts the filter always first");
}
