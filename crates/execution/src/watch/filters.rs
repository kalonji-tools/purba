//! PROTOTYPE of #1963, throwaway. The watch of the warning filters: it puts
//! back each filter that a library adds, and keeps the line of the first that
//! the test module's own code adds.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use pyo3::sync::PyOnceLock;
use pyo3::types::{PyAnyMethods, PyDict, PyTuple};
use pyo3::{Bound, Py, PyAny, PyResult, Python, pyclass, pymethods};

/// The rule that a refused filter breaks.
pub const RULE: &str = "a test keeps the filters that the run began with";

struct Now {
    /// The filters that each boundary puts back.
    held: Option<Py<PyAny>>,
    /// Each list that a function of `warnings` left since the case began. A list
    /// that is none of them was edited by hand.
    known: Vec<Py<PyAny>>,
    /// The filters as the outermost import began.
    before_import: Option<Py<PyAny>>,
    imports: usize,
    /// The file of the test module, and the code of the test that runs.
    file: String,
    test: Option<Py<PyAny>>,
    /// The words of the first refused filter.
    refused: Option<String>,
}

static NOW: Mutex<Now> = Mutex::new(Now {
    held: None,
    known: Vec::new(),
    before_import: None,
    imports: 0,
    file: String::new(),
    test: None,
    refused: None,
});

/// How many functions of `warnings` and imports run now, on any thread. While
/// one runs, a list that nobody knows is no edit by hand.
static BUSY: AtomicUsize = AtomicUsize::new(0);
/// How many of them began.
static BEGAN: AtomicUsize = AtomicUsize::new(0);

fn now() -> MutexGuard<'static, Now> {
    NOW.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Busy;

impl Busy {
    fn new() -> Self {
        BUSY.fetch_add(1, Ordering::SeqCst);
        BEGAN.fetch_add(1, Ordering::SeqCst);
        Self
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        BUSY.fetch_sub(1, Ordering::SeqCst);
    }
}

fn copy(py: Python<'_>) -> PyResult<Py<PyAny>> {
    Ok(purba_kit::filters(py)?.call_method0("copy")?.unbind())
}

/// Whether nobody but an edit by hand can have left the filters that apply now.
fn unknown(py: Python<'_>) -> PyResult<bool> {
    let began = BEGAN.load(Ordering::SeqCst);
    if BUSY.load(Ordering::SeqCst) > 0 {
        return Ok(false);
    }
    let filters = copy(py)?.into_bound(py);
    if BEGAN.load(Ordering::SeqCst) != began {
        return Ok(false);
    }
    let known: Vec<_> = {
        let now = now();
        now.held
            .iter()
            .chain(&now.known)
            .map(|known| known.clone_ref(py))
            .chain(purba_kit::owned(py))
            .collect()
    };
    for known in known {
        if filters.eq(known.bind(py))? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn know(py: Python<'_>) -> PyResult<()> {
    let left = copy(py)?;
    let known: Vec<_> = now().known.iter().map(|known| known.clone_ref(py)).collect();
    for known in known {
        if left.bind(py).eq(known.bind(py))? {
            return Ok(());
        }
    }
    now().known.push(left);
    Ok(())
}

fn refuse(words: String) {
    now().refused.get_or_insert(words);
}

/// Takes the place of a function of `warnings` that changes the filters.
#[pyclass(frozen)]
struct Changes {
    real: Py<PyAny>,
}

#[pymethods]
impl Changes {
    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(
        &self,
        py: Python<'_>,
        args: &Bound<'_, PyTuple>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<Py<PyAny>> {
        if let Some(words) = own(py)? {
            refuse(words);
        } else if unknown(py)? {
            refuse(edited(py)?);
        }
        let busy = Busy::new();
        let gave = self.real.call(py, args, kwargs);
        know(py)?;
        drop(busy);
        gave
    }
}

/// The words of a refused edit by hand that a later call finds: the line of the
/// test that runs, or none known.
fn edited(py: Python<'_>) -> PyResult<String> {
    let test = now().test.as_ref().map(|test| test.clone_ref(py));
    let mut frame = py.import("sys")?.call_method1("_getframe", (0,))?;
    while !frame.is_none() {
        if let Some(test) = &test
            && frame.getattr("f_code")?.is(test)
        {
            let line: usize = frame.getattr("f_lineno")?.extract()?;
            return Ok(format!("line {line} replaced the warning filters, and {RULE}"));
        }
        frame = frame.getattr("f_back")?;
    }
    Ok(format!("line ? replaced the warning filters, and {RULE}"))
}

/// The words of the line of the test module that calls `warnings` now, if its
/// own code does. The caller is the first frame outside `warnings` and
/// `contextlib`.
fn own(py: Python<'_>) -> PyResult<Option<String>> {
    let (file, test) = {
        let now = now();
        (
            now.file.clone(),
            now.test.as_ref().map(|test| test.clone_ref(py)),
        )
    };
    let mut frame = py.import("sys")?.call_method1("_getframe", (0,))?;
    while !frame.is_none() {
        let name = frame.getattr("f_globals")?.get_item("__name__");
        let inside = name.is_ok_and(|name| {
            ["warnings", "_py_warnings", "contextlib"]
                .iter()
                .any(|inside| name.eq(inside).unwrap_or(false))
        });
        if !inside {
            break;
        }
        frame = frame.getattr("f_back")?;
    }
    if frame.is_none() || !frame.getattr("f_code")?.getattr("co_filename")?.eq(&file)? {
        return Ok(None);
    }
    let at: usize = frame.getattr("f_lineno")?.extract()?;
    let name: String = frame.getattr("f_code")?.getattr("co_name")?.extract()?;
    let mut line = None;
    if let Some(test) = &test
        && !frame.getattr("f_code")?.is(test)
    {
        let mut up = frame.getattr("f_back")?;
        while !up.is_none() {
            if up.getattr("f_code")?.is(test) {
                line = Some(up.getattr("f_lineno")?.extract::<usize>()?);
                break;
            }
            up = up.getattr("f_back")?;
        }
    }
    Ok(Some(match line {
        Some(line) => format!(
            "line {line} reaches line {at} of {name}, which replaced the warning filters, and {RULE}"
        ),
        None => format!("line {at} replaced the warning filters, and {RULE}"),
    }))
}

/// Takes the place of `_find_and_load` of importlib.
#[pyclass(frozen)]
struct Loads {
    real: Py<PyAny>,
}

#[pymethods]
impl Loads {
    #[pyo3(signature = (*args))]
    fn __call__(&self, py: Python<'_>, args: &Bound<'_, PyTuple>) -> PyResult<Py<PyAny>> {
        if now().imports == 0 {
            if unknown(py)? {
                refuse(edited(py)?);
            }
            let before = copy(py)?;
            now().before_import = Some(before);
        }
        let busy = Busy::new();
        now().imports += 1;
        let loaded = self.real.call1(py, args);
        let before = {
            let mut now = now();
            now.imports = now.imports.saturating_sub(1);
            if now.imports == 0 {
                now.before_import.take()
            } else {
                None
            }
        };
        if let Some(before) = before {
            purba_kit::set_filters(py, before.bind(py))?;
        }
        drop(busy);
        loaded
    }
}

/// Puts the two in their places once per process, and holds the filters that
/// apply now, before the module of `file` loads.
pub fn begin(py: Python<'_>, file: &str) -> PyResult<()> {
    static DONE: PyOnceLock<()> = PyOnceLock::new();
    DONE.get_or_try_init(py, || {
        let warnings = py.import("warnings")?;
        for name in ["_add_filter", "resetwarnings"] {
            let real = warnings.getattr(name)?.unbind();
            warnings.setattr(name, Py::new(py, Changes { real })?)?;
        }
        let importlib = py.import("_frozen_importlib")?;
        let real = importlib.getattr("_find_and_load")?.unbind();
        importlib.setattr("_find_and_load", Py::new(py, Loads { real })?)
    })?;
    let held = copy(py)?;
    let mut now = now();
    now.held = Some(held);
    now.known.clear();
    now.file = file.to_owned();
    Ok(())
}

/// Says that the test of `code` runs now, or that no test does.
pub fn runs(code: Option<Py<PyAny>>) {
    now().test = code;
}

/// Refuses an edit by hand since the last look, at `line`.
pub fn look(py: Python<'_>, line: usize) -> PyResult<()> {
    if unknown(py)? {
        refuse(format!("line {line} replaced the warning filters, and {RULE}"));
    }
    Ok(())
}

/// Puts back the filters held, or those that the innermost open `warns` set.
pub fn put_back(py: Python<'_>, line: usize) -> PyResult<()> {
    look(py, line)?;
    let held = purba_kit::owned(py).or_else(|| now().held.as_ref().map(|held| held.clone_ref(py)));
    if let Some(held) = held
        && !purba_kit::filters(py)?.eq(held.bind(py))?
    {
        purba_kit::set_filters(py, held.bind(py))?;
    }
    Ok(())
}

/// The words of the first refused filter, once.
pub fn take() -> Option<String> {
    now().refused.take()
}

/// The `def` line of what fixtures called last.
static CALLED: AtomicUsize = AtomicUsize::new(0);

/// Says that fixtures calls the function at `line` next.
pub fn calls(py: Python<'_>, line: usize) {
    drop(look(py, CALLED.load(Ordering::SeqCst)));
    CALLED.store(line, Ordering::SeqCst);
}

/// The `def` line of what fixtures called last.
pub fn called() -> usize {
    CALLED.load(Ordering::SeqCst)
}

/// Puts the filters held back after a step of a case, which no raise can stop. At
/// `line`, it refuses an edit by hand, and a list that Python cannot compare is one.
/// At the line 0 it looks at no edit.
pub fn end_step(py: Python<'_>, line: usize) {
    if line > 0 && unknown(py).unwrap_or(true) {
        refuse(format!("line {line} replaced the warning filters, and {RULE}"));
    }
    let held = now().held.as_ref().map(|held| held.clone_ref(py));
    if let Some(held) = held {
        drop(purba_kit::set_filters(py, held.bind(py)));
    }
}
