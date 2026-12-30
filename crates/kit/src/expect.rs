//! The pieces that expect a raise or a warning: `with raises(E, match=…) as
//! caught:` and `with warns(W, match=…) as caught:`. Each holds the one
//! statement that raises or warns, and fails with the line of its `with`.

use std::sync::{Mutex, OnceLock, PoisonError};

use pyo3::exceptions::{PyAssertionError, PyLookupError, PyWarning};
use pyo3::types::{
    PyAnyMethods, PyDict, PyDictMethods, PyList, PyListMethods, PyString, PyType, PyTypeMethods,
};
use pyo3::{Bound, Py, PyAny, PyResult, PyTypeInfo, Python, pyclass, pyfunction, pymethods};

use crate::refused;
use crate::{DebuggerOff, own, plain, tester};

/// The name of the piece that expects a raise.
pub const RAISES: &str = "raises";

/// The name of the piece that expects a warning.
pub const WARNS: &str = "warns";

/// The name of the piece whose class is `class`, or none.
#[must_use]
pub fn piece(class: &Bound<'_, PyType>) -> Option<&'static str> {
    let py = class.py();
    if class.is(Raises::type_object(py)) {
        Some(RAISES)
    } else if class.is(Warns::type_object(py)) {
        Some(WARNS)
    } else {
        None
    }
}

/// The warning filters that each open `warns` set, the innermost last.
static OWNED: Mutex<Vec<Py<PyList>>> = Mutex::new(Vec::new());

/// The warning filters that apply now.
///
/// From `CPython` 3.14, `catch_warnings` keeps
/// them in a context variable when `sys.flags.context_aware_warnings` is set,
/// which a free-threaded build sets by default, and `warnings.filters` then stays
/// as it was. `warnings._get_filters` gives the filters of the context:
/// <https://github.com/python/cpython/blob/v3.14.0/Lib/_py_warnings.py>
/// <https://docs.python.org/3.14/library/warnings.html#concurrent-safety-of-context-managers>
/// Before 3.14 no such function exists, and `warnings.filters` is the list. This
/// asks the version, since 3.13 runs Python to word the error of a name that a
/// module lacks, and a signal handler can raise there.
///
/// # Errors
///
/// Python holds no module `warnings`, or the module lacks the name of this version,
/// or a signal handler raised.
pub fn filters(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
    let warnings = py.import("warnings")?;
    if py.version_info() >= (3, 14) {
        warnings.call_method0("_get_filters")
    } else {
        warnings.getattr("filters")
    }
}

/// The filters that the innermost open `warns` set inside its block, or `None`
/// when no `warns` is open.
#[must_use]
pub fn owned(py: Python<'_>) -> Option<Py<PyList>> {
    OWNED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .last()
        .map(|owned| owned.clone_ref(py))
}

/// Makes the filters that apply now equal to `to`. It writes into their list, so
/// each `catch_warnings` that is open still puts back its own.
///
/// # Errors
///
/// The error of [`filters`], or a signal handler raised.
pub fn set_filters(py: Python<'_>, to: &Bound<'_, PyList>) -> PyResult<()> {
    match filters(py)?.cast_into::<PyList>() {
        // Another thread can change the length between a call for it and the write.
        Ok(held) => held.set_slice(0, usize::MAX, to)?,
        // An edit by hand can leave what is no list.
        Err(_) => py
            .import("warnings")?
            .setattr("filters", to.get_slice(0, to.len()))?,
    }
    mutated(py)
}

/// Puts the filter `always` first, as `simplefilter("always")` does. It calls no
/// function that adds a filter, since execution watches who calls those.
///
/// # Errors
///
/// The error of [`filters`], or a signal handler raised.
fn show_every_warning(py: Python<'_>) -> PyResult<()> {
    let always = (
        "always",
        py.None(),
        py.get_type::<PyWarning>(),
        py.None(),
        0,
    );
    filters(py)?.call_method1("insert", (0, always))?;
    mutated(py)
}

/// Tells Python that a list of filters changed, so that it asks the filters again
/// about each warning that it showed.
fn mutated(py: Python<'_>) -> PyResult<()> {
    py.import("warnings")?
        .call_method0("_filters_mutated")
        .map(drop)
}

/// What a piece caught, for the checks after its `with`.
#[pyclass(frozen, generic, module = "purba")]
pub struct Caught {
    value: OnceLock<Py<PyAny>>,
}

#[pymethods]
impl Caught {
    /// The raise or the warning that the piece caught.
    ///
    /// # Errors
    ///
    /// `LookupError` while the piece holds nothing.
    #[getter]
    fn value(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        self.value
            .get()
            .map(|value| value.clone_ref(py))
            .ok_or_else(|| PyLookupError::new_err("nothing was caught"))
    }
}

/// What both pieces keep from their call: the type they expect, the pattern of
/// `match=`, the words that name the piece and what it expects, and what it
/// caught.
struct Expects {
    kind: Py<PyType>,
    pattern: Option<Py<PyString>>,
    words: String,
    caught: Py<Caught>,
}

impl Expects {
    /// The call of `piece` with `kind` and `pattern`, at the line of the frame
    /// that calls it, which is the line of its `with`.
    fn new(
        piece: &str,
        kind: &Bound<'_, PyAny>,
        pattern: Option<Bound<'_, PyString>>,
    ) -> PyResult<Self> {
        let py = kind.py();
        let kind = kind
            .cast::<PyType>()
            .map_err(|_| refused(piece, "type", kind, "type"))?;
        let line: usize = py
            .import("sys")?
            .call_method1("_getframe", (0,))?
            .getattr("f_lineno")?
            .extract()?;
        let words = match &pattern {
            Some(pattern) => format!(
                "the {piece} at line {line} expects {} matching {}",
                plain(&kind.name()?),
                plain(&pattern.repr()?)
            ),
            None => format!(
                "the {piece} at line {line} expects {}",
                plain(&kind.name()?)
            ),
        };
        Ok(Self {
            kind: kind.clone().unbind(),
            pattern: pattern.map(Bound::unbind),
            words,
            caught: Py::new(
                py,
                Caught {
                    value: OnceLock::new(),
                },
            )?,
        })
    }

    /// Whether `match=` finds `text`, as `re.search` finds it. No `match=`
    /// finds any text.
    fn meets(&self, text: &Bound<'_, PyString>) -> PyResult<bool> {
        let Some(pattern) = &self.pattern else {
            return Ok(true);
        };
        let py = text.py();
        Ok(!py
            .import("re")?
            .call_method1("search", (pattern, text))?
            .is_none())
    }

    /// The `AssertionError` of the piece, whose statement gave what `what` says.
    fn failed(&self, what: &str) -> pyo3::PyErr {
        PyAssertionError::new_err(format!("{}, and {what}", self.words))
    }

    /// Keeps `value` as what the piece caught.
    fn keep(&self, value: Bound<'_, PyAny>) {
        // A piece catches once: its block runs once.
        let _ = self.caught.get().value.set(value.unbind());
    }
}

/// `purba.raises(kind, /, *, match=None)`: the piece that expects the one
/// statement inside its `with` to raise `kind`, with a message that `match=`
/// finds.
///
/// # Errors
///
/// `TypeError` when `kind` is no type.
#[pyfunction]
#[pyo3(signature = (kind, /, *, r#match = None))]
pub fn raises(kind: &Bound<'_, PyAny>, r#match: Option<Bound<'_, PyString>>) -> PyResult<Raises> {
    Ok(Raises(Expects::new(RAISES, kind, r#match)?))
}

/// What `raises` gives: the manager of its `with`.
#[pyclass(frozen, module = "purba")]
pub struct Raises(Expects);

#[pymethods]
impl Raises {
    fn __enter__(&self, py: Python<'_>) -> Py<Caught> {
        self.0.caught.clone_ref(py)
    }

    /// Swallows a raise of its type whose message `match=` finds, and keeps it.
    /// A raise of another type goes on.
    ///
    /// # Errors
    ///
    /// `AssertionError` with the line of the `with`, when the statement raised
    /// nothing, or a message that `match=` does not find.
    fn __exit__(
        &self,
        _kind: &Bound<'_, PyAny>,
        value: &Bound<'_, PyAny>,
        _traceback: &Bound<'_, PyAny>,
    ) -> PyResult<bool> {
        let _off = DebuggerOff::new(value.py());
        let expects = &self.0;
        if value.is_none() {
            return Err(expects.failed("the statement did not raise it"));
        }
        if !value.is_instance(expects.kind.bind(value.py()))? {
            return Ok(false);
        }
        let text = tester(value.py(), || value.str())?;
        if !expects.meets(&text)? {
            return Err(expects.failed(&format!("it raised {}", plain(&text.repr()?))));
        }
        expects.keep(value.clone());
        Ok(true)
    }
}

/// `purba.warns(kind, /, *, match=None)`: the piece that expects the one
/// statement inside its `with` to warn `kind`, with a message that `match=`
/// finds. Inside it, every category shows.
///
/// # Errors
///
/// `TypeError` when `kind` is no type.
#[pyfunction]
#[pyo3(signature = (kind, /, *, r#match = None))]
pub fn warns(kind: &Bound<'_, PyAny>, r#match: Option<Bound<'_, PyString>>) -> PyResult<Warns> {
    Ok(Warns {
        expects: Expects::new(WARNS, kind, r#match)?,
        catcher: Mutex::new(None),
    })
}

/// What `warns` gives: the manager of its `with`. While its block runs, it
/// holds the `catch_warnings` that records each warning, and that record.
#[pyclass(frozen, module = "purba")]
pub struct Warns {
    expects: Expects,
    catcher: Mutex<Option<(Py<PyAny>, Py<PyAny>)>>,
}

#[pymethods]
impl Warns {
    /// Records each warning of the block, of every category.
    fn __enter__(&self, py: Python<'_>) -> PyResult<Py<Caught>> {
        let _off = DebuggerOff::new(py);
        let warnings = py.import("warnings")?;
        let record = PyDict::new(py);
        record.set_item("record", true)?;
        let catcher = warnings.call_method("catch_warnings", (), Some(&record))?;
        let seen = catcher.call_method0("__enter__")?;
        show_every_warning(py)?;
        let owned = filters(py)?.cast_into::<PyList>()?;
        let owned = owned.get_slice(0, owned.len()).unbind();
        OWNED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(owned);
        *self.catcher.lock().unwrap_or_else(PoisonError::into_inner) =
            Some((catcher.unbind(), seen.unbind()));
        Ok(self.expects.caught.clone_ref(py))
    }

    /// Puts the filters back, keeps the first warning of its category that
    /// `match=` finds, and warns again each warning that it does not find with
    /// its module, its registry and its `source`. A statement that raised keeps
    /// nothing, and its raise goes on.
    ///
    /// # Errors
    ///
    /// `AssertionError` with the line of the `with`, when the statement warned
    /// nothing of its category that `match=` finds.
    fn __exit__(
        &self,
        _kind: &Bound<'_, PyAny>,
        value: &Bound<'_, PyAny>,
        _traceback: &Bound<'_, PyAny>,
    ) -> PyResult<bool> {
        let py = value.py();
        let _off = DebuggerOff::new(py);
        let Some((catcher, seen)) = self
            .catcher
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        else {
            return Ok(false);
        };
        OWNED.lock().unwrap_or_else(PoisonError::into_inner).pop();
        catcher.call_method1(py, "__exit__", (py.None(), py.None(), py.None()))?;
        let expects = &self.expects;
        let warnings = py.import("warnings")?;
        let mut said = Vec::new();
        let mut first = None;
        for warned in seen.bind(py).try_iter()? {
            let warned = warned?;
            let category = warned.getattr("category")?;
            let message = warned.getattr("message")?;
            if category
                .cast::<PyType>()?
                .is_subclass(expects.kind.bind(py))?
            {
                let text = tester(py, || message.str())?;
                if value.is_none() {
                    said.push(plain(&text.repr()?));
                }
                if expects.meets(&text)? {
                    if value.is_none() {
                        first.get_or_insert(message);
                    }
                    continue;
                }
            }
            let filename = warned.getattr("filename")?;
            let sent = PyDict::new(py);
            sent.set_item("source", warned.getattr("source")?)?;
            if let Some(namespace) = namespace_of(&filename)? {
                if let Some(name) = namespace.get_item("__name__")? {
                    sent.set_item("module", name)?;
                }
                sent.set_item(
                    "registry",
                    namespace
                        .call_method1("setdefault", ("__warningregistry__", PyDict::new(py)))?,
                )?;
            }
            warnings.call_method(
                "warn_explicit",
                (message, category, filename, warned.getattr("lineno")?),
                Some(&sent),
            )?;
        }
        if !value.is_none() {
            return Ok(false);
        }
        let Some(first) = first else {
            return Err(expects.failed(&if said.is_empty() {
                "the statement did not warn it".to_owned()
            } else {
                format!("it warned {}", said.join(", "))
            }));
        };
        expects.keep(first);
        Ok(false)
    }
}

/// The namespace of the module in `sys.modules` whose `__file__` is
/// `filename`. `warnings.warn` passes the name and the registry of the module
/// that warned, and no namespace:
/// <https://github.com/python/cpython/blob/v3.14.0/Python/_warnings.c#L1166-L1172>
/// A namespace makes `warn_explicit` ask the module's loader for the line, and
/// purba loads a test module with no loader:
/// <https://github.com/python/cpython/blob/v3.14.0/Python/_warnings.c#L1316>
fn namespace_of<'py>(filename: &Bound<'py, PyAny>) -> PyResult<Option<Bound<'py, PyDict>>> {
    let modules = filename.py().import("sys")?.getattr("modules")?;
    for module in modules.cast::<PyDict>()?.values() {
        let Some(namespace) = own(module.py(), module.getattr("__dict__"))?
            .ok()
            .and_then(|namespace| namespace.cast_into::<PyDict>().ok())
        else {
            continue;
        };
        if let Some(file) = namespace.get_item("__file__")?
            && file.eq(filename)?
        {
            return Ok(Some(namespace));
        }
    }
    Ok(None)
}
