//! The kit: each piece that a test imports from purba, its name, and the
//! object that a test calls.

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::types::{PyAnyMethods, PyBool, PyBoolMethods, PyDict, PyString, PyTuple, PyTypeMethods};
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

/// `purba.use(fixture, /, *args, **kwargs)`: the object that names `fixture`
/// as the fixture of an input, in a typed default. It calls nothing, and keeps
/// neither a value by position nor a key.
#[pyfunction]
#[pyo3(name = "use", signature = (fixture, /, *_args, **_kwargs))]
#[must_use]
pub fn use_(
    fixture: Bound<'_, PyAny>,
    _args: &Bound<'_, PyTuple>,
    _kwargs: Option<&Bound<'_, PyDict>>,
) -> Use {
    Use {
        fixture: fixture.unbind(),
    }
}

/// What `use` gives: the fixture that it names. It holds no state that
/// changes.
#[pyclass(frozen, module = "purba")]
pub struct Use {
    fixture: Py<PyAny>,
}

/// The fixture that `value` names, when `use` gave `value`.
#[must_use]
pub fn used<'py>(value: &Bound<'py, PyAny>) -> Option<Bound<'py, PyAny>> {
    let used = value.cast::<Use>().ok()?;
    Some(used.get().fixture.bind(value.py()).clone())
}
