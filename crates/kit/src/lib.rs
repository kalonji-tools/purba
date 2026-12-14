//! The kit: each piece that a test imports from purba, its name, and the
//! object that a test calls.

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::types::{
    PyAnyMethods, PyBool, PyBoolMethods, PyDict, PyDictMethods, PyString, PyTuple, PyTypeMethods,
};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, pyclass, pyfunction, pymethods};

/// The name of the module that a test imports the kit from.
pub const MODULE: &str = "purba";

/// The name of the piece that switches a test off. It sits on the `def`, as
/// `@purba.skip_if(condition, "reason")`.
pub const SKIP_IF: &str = "skip_if";

/// The attribute that `skip_if` sets on a test whose condition holds. It holds
/// the reason.
const SKIPPED: &str = "__purba_skip__";

/// The reason that `skip_if` set on `test` when its condition held. `None`
/// when `test` carries no reason, or carries a value that is no `str`.
#[must_use]
pub fn skipped(test: &Bound<'_, PyAny>) -> Option<String> {
    test.getattr(SKIPPED).ok()?.extract().ok()
}

/// `purba.skip_if(condition, reason)`: the decorator that switches a test off
/// when `condition` holds, and returns the test it takes.
///
/// # Errors
///
/// `TypeError` when `condition` is no `bool` or `reason` is no `str`, and
/// `ValueError` when `reason` holds only white space or nothing.
#[pyfunction]
#[pyo3(signature = (condition, reason, /))]
pub fn skip_if(condition: &Bound<'_, PyAny>, reason: &Bound<'_, PyAny>) -> PyResult<Skip> {
    let holds = condition
        .cast::<PyBool>()
        .map_err(|_| refused("condition", condition, "bool"))?
        .is_true();
    let reason = reason
        .cast::<PyString>()
        .map_err(|_| refused("reason", reason, "str"))?;
    // Python's own white space, which holds more than Rust's `trim`.
    if reason.is_empty()? || reason.call_method0("isspace")?.is_truthy()? {
        return Err(PyValueError::new_err("the reason of skip_if is empty"));
    }
    Ok(Skip {
        reason: holds.then(|| reason.clone().unbind()),
    })
}

/// The `TypeError` of a `value` of `skip_if` as its `what`, which is no `wanted`.
fn refused(what: &str, value: &Bound<'_, PyAny>, wanted: &str) -> PyErr {
    let name = value
        .get_type()
        .name()
        .map_or_else(|_| "object".to_owned(), |name| name.to_string());
    let article = if name.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']) {
        "an"
    } else {
        "a"
    };
    PyTypeError::new_err(format!(
        "the {what} of skip_if is {article} {name}, not a {wanted}"
    ))
}

/// What `skip_if` gives: the reason when its condition held. It holds no state
/// that changes.
#[pyclass(frozen, module = "purba")]
pub struct Skip {
    reason: Option<Py<PyString>>,
}

#[pymethods]
impl Skip {
    /// Sets the reason on `test` when the condition held, and returns `test`.
    /// The top decorator runs last, so its reason wins.
    ///
    /// # Errors
    ///
    /// `test` takes no attribute.
    #[pyo3(signature = (test, /))]
    fn __call__<'py>(&self, test: Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
        if let Some(reason) = &self.reason {
            test.setattr(SKIPPED, reason.bind(test.py()))?;
        }
        Ok(test)
    }
}

/// The name of the piece that makes a case of a test. It sits at the module's
/// level, as `name = purba.case(test, key=value)`.
pub const CASE: &str = "case";

/// `purba.use(fixture, /, *args, **kwargs)`: the object that names `fixture`
/// as the fixture of an input.
///
/// It sits in a typed default, or in a value of a `case(…)` or of another
/// `use(…)`. It calls nothing. It keeps each key with its value, and the file
/// and line of its call, but no value by position.
///
/// # Errors
///
/// Python holds no frame that calls `use`.
#[pyfunction]
#[pyo3(name = "use", signature = (fixture, /, *_args, **kwargs))]
pub fn use_(
    fixture: Bound<'_, PyAny>,
    _args: &Bound<'_, PyTuple>,
    kwargs: Option<&Bound<'_, PyDict>>,
) -> PyResult<Use> {
    let py = fixture.py();
    let frame = py.import("sys")?.call_method1("_getframe", (0,))?;
    Ok(Use {
        keys: kwargs
            .map(PyDictMethods::copy)
            .transpose()?
            .map(Bound::unbind),
        file: frame.getattr("f_code")?.getattr("co_filename")?.extract()?,
        line: frame.getattr("f_lineno")?.extract()?,
        fixture: fixture.unbind(),
    })
}

/// What `use` gives: the fixture that it names, each key with its value, and
/// where Python called `use`. It holds no state that changes.
#[pyclass(frozen, module = "purba")]
pub struct Use {
    fixture: Py<PyAny>,
    keys: Option<Py<PyDict>>,
    file: String,
    line: usize,
}

/// What fixtures reads of a `use(…)`.
pub struct Used<'py> {
    /// The fixture that it names.
    pub fixture: Bound<'py, PyAny>,
    /// Each key with its value, or `None` when it has no key.
    pub keys: Option<Bound<'py, PyDict>>,
    /// The file of the code that called `use`, as Python names it.
    pub file: String,
    /// The line of the code that called `use`.
    pub line: usize,
}

/// What fixtures reads of `value`, when `use` gave `value`.
#[must_use]
pub fn used<'py>(value: &Bound<'py, PyAny>) -> Option<Used<'py>> {
    let py = value.py();
    let used = value.cast::<Use>().ok()?.get();
    Some(Used {
        fixture: used.fixture.bind(py).clone(),
        keys: used.keys.as_ref().map(|keys| keys.bind(py).clone()),
        file: used.file.clone(),
        line: used.line,
    })
}

/// `purba.case(test, /, *args, **kwargs)`: a case of `test`, which gives the
/// input of each key its value. It runs nothing, and keeps no value by
/// position.
///
/// # Errors
///
/// The copy of the keys raised.
#[pyfunction]
#[pyo3(name = "case", signature = (test, /, *_args, **kwargs))]
pub fn case(
    test: Bound<'_, PyAny>,
    _args: &Bound<'_, PyTuple>,
    kwargs: Option<&Bound<'_, PyDict>>,
) -> PyResult<Case> {
    let keys = match kwargs {
        Some(keys) => keys.copy()?,
        None => PyDict::new(test.py()),
    };
    Ok(Case {
        test: test.unbind(),
        keys: keys.unbind(),
    })
}

/// What `case` gives: its test, and each key with its value. It holds no
/// state that changes.
#[pyclass(frozen, module = "purba")]
pub struct Case {
    test: Py<PyAny>,
    keys: Py<PyDict>,
}

/// The test of `value`, and each key with its value, when `case` gave `value`.
#[must_use]
pub fn cased<'py>(value: &Bound<'py, PyAny>) -> Option<(Bound<'py, PyAny>, Bound<'py, PyDict>)> {
    let py = value.py();
    let case = value.cast::<Case>().ok()?.get();
    Some((case.test.bind(py).clone(), case.keys.bind(py).clone()))
}
