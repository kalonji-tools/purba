//! PROTOTYPE of #1864, throwaway: which warning filters block a case.
//!
//! `PURBA_PROTO_FILTERS` picks the candidate:
//! - `main`, the default: `main`'s rule, a change that a statement leaves refuses.
//! - `step`: the filters go back at each boundary of the test: after the load,
//!   the build of the inputs, a statement, the entry of a `with` and a reading.
//! - `import`: `step`, and the filters also go back as the outermost import ends.
//!
//! Each candidate but `main` refuses a filter that the test module's own code
//! adds, by the file of the code that called `warnings`.
//!
//! `PURBA_PROTO_CALLS=refuse` refuses, at a boundary, a filter that a function
//! of a library added, as `main` does. By default the filters go back.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

use pyo3::sync::PyOnceLock;
use pyo3::types::{PyAnyMethods, PyDict, PyDictMethods, PySlice, PyTuple};
use pyo3::{Bound, Py, PyAny, PyResult, Python, pyclass, pymethods};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Main,
    Step,
    Import,
}

pub fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("PURBA_PROTO_FILTERS").as_deref() {
        Ok("step") => Mode::Step,
        Ok("import") => Mode::Import,
        Ok("main") | Err(_) => Mode::Main,
        Ok(other) => panic!("PURBA_PROTO_FILTERS={other}: write main, step or import"),
    })
}

/// Whether a filter that a library's function added refuses at a boundary.
pub fn calls_refuse() -> bool {
    static REFUSE: OnceLock<bool> = OnceLock::new();
    *REFUSE.get_or_init(|| std::env::var("PURBA_PROTO_CALLS").as_deref() == Ok("refuse"))
}

/// The file of the test module, as its code objects name it.
static FILE: Mutex<Option<String>> = Mutex::new(None);

/// The first line of the test module that added a filter, since the last take.
static OWN: Mutex<Option<usize>> = Mutex::new(None);

/// Whether a function of `warnings` changed the filters since the last
/// boundary, outside an import. A list that differs without one was edited.
static CALLED: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// How many imports run now, one inside the other, on this thread.
    static DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// Takes the place of one of the functions of `warnings` that change the
/// filters, and notes a call that the test module's own code makes.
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
        if !purba_kit::proto_ours() {
            CALLED.store(true, Ordering::Relaxed);
            note(py);
        }
        self.real.call(py, args, kwargs)
    }
}

/// Notes the line of the test module that calls `warnings` now, if one does.
/// The caller is the first frame outside `warnings` itself, since
/// `catch_warnings(action=…)` adds its filter from there.
fn note(py: Python<'_>) {
    let found = || -> PyResult<Option<usize>> {
        let file = FILE.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let mut frame = py.import("sys")?.call_method1("_getframe", (0,))?;
        while !frame.is_none() {
            let name = frame
                .getattr("f_globals")?
                .cast::<PyDict>()?
                .get_item("__name__")?;
            let inside = name.is_some_and(|name| {
                name.eq("warnings").unwrap_or(false) || name.eq("_py_warnings").unwrap_or(false)
            });
            if !inside {
                let held: String = frame.getattr("f_code")?.getattr("co_filename")?.extract()?;
                return Ok((Some(held) == file)
                    .then(|| frame.getattr("f_lineno")?.extract())
                    .transpose()?);
            }
            frame = frame.getattr("f_back")?;
        }
        Ok(None)
    };
    if let Ok(Some(line)) = found() {
        OWN.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get_or_insert(line);
    }
}

/// Whether a function of `warnings` ran since the last boundary, and forgets it.
pub fn called() -> bool {
    CALLED.swap(false, Ordering::Relaxed)
}

/// Notes the line of the test module that runs now, for a list that code
/// edited with no function of `warnings`.
pub fn note_edit(py: Python<'_>) {
    let line = || -> PyResult<usize> {
        py.import("sys")?
            .call_method1("_getframe", (0,))?
            .getattr("f_lineno")?
            .extract()
    };
    if let Ok(line) = line() {
        OWN.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get_or_insert(line);
    }
}

/// The first line of the test module that added a filter, and forgets it.
pub fn own() -> Option<usize> {
    OWN.lock().unwrap_or_else(PoisonError::into_inner).take()
}

/// Takes the place of `_find_and_load` of importlib, which each import of a
/// module that Python does not hold yet calls. As the outermost import ends,
/// also by a raise, the filters go back to those that applied as it began.
#[pyclass(frozen)]
struct Loads {
    real: Py<PyAny>,
}

#[pymethods]
impl Loads {
    #[pyo3(signature = (*args))]
    fn __call__(&self, py: Python<'_>, args: &Bound<'_, PyTuple>) -> PyResult<Py<PyAny>> {
        let outermost = DEPTH.get() == 0;
        let before = outermost.then(|| copy(py)).flatten();
        let called = CALLED.load(Ordering::Relaxed);
        DEPTH.set(DEPTH.get() + 1);
        let loaded = self.real.call1(py, args);
        DEPTH.set(DEPTH.get() - 1);
        // PROTOTYPE (#1906): the first argument names the module.
        if let Ok(name) = args.get_item(0).and_then(|name| name.extract::<String>()) {
            crate::seeds::loaded(py, &name);
        }
        if let Some(before) = before {
            put_back(py, before.bind(py));
            CALLED.store(called, Ordering::Relaxed);
        }
        loaded
    }
}

/// Puts the wrappers in their places, once per process, before the module of
/// the test at `file` loads.
pub fn install(py: Python<'_>, file: &str) {
    static DONE: PyOnceLock<()> = PyOnceLock::new();
    *FILE.lock().unwrap_or_else(PoisonError::into_inner) = Some(file.to_owned());
    if mode() == Mode::Main {
        return;
    }
    DONE.get_or_try_init(py, || {
        let warnings = py.import("warnings")?;
        for name in ["filterwarnings", "simplefilter", "resetwarnings"] {
            let real = warnings.getattr(name)?.unbind();
            warnings.setattr(name, Py::new(py, Changes { real })?)?;
        }
        if mode() == Mode::Import {
            let importlib = py.import("_frozen_importlib")?;
            let real = importlib.getattr("_find_and_load")?.unbind();
            importlib.setattr("_find_and_load", Py::new(py, Loads { real })?)?;
        }
        Ok::<_, pyo3::PyErr>(())
    })
    .expect("the wrappers take their places");
}

fn copy(py: Python<'_>) -> Option<Py<PyAny>> {
    purba_kit::filters(py)
        .and_then(|filters| filters.call_method0("copy"))
        .ok()
        .map(Bound::unbind)
}

/// Makes the filters that apply now equal `held`, in place, so that an open
/// `catch_warnings` still puts back its own. Gives whether they differed.
pub fn put_back(py: Python<'_>, held: &Bound<'_, PyAny>) -> bool {
    let put = || -> PyResult<bool> {
        let filters = purba_kit::filters(py)?;
        if filters.eq(held)? {
            return Ok(false);
        }
        filters.set_item(PySlice::full(py), held)?;
        // The registries of the modules hold the version of the filters, and
        // `_add_filter` moves it: it takes the first item out and puts it back.
        if let Ok(first) = held.get_item(0) {
            let append = PyDict::new(py);
            append.set_item("append", false)?;
            py.import("warnings")?
                .getattr("_add_filter")
                .or_else(|_| py.import("_py_warnings")?.getattr("_add_filter"))?
                .call(first.cast::<PyTuple>()?, Some(&append))?;
        }
        Ok(true)
    };
    put().expect("the filters go back")
}
