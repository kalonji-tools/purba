//! The piece that compares a float that the code computed, within the
//! tolerance that the test names: `approx(number, abs=…)` or
//! `approx(number, rel=…)`.

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::types::{
    PyAnyMethods, PyBool, PyComplex, PyFloat, PyInt, PyModule, PyModuleMethods, PyStringMethods,
    PyTypeMethods,
};
use pyo3::{Bound, Py, PyAny, PyResult, PyTypeInfo, Python, pyclass, pymethods};

use crate::{MODULE, article, own, plain};

/// How far a reading may be from the number.
#[derive(Clone, Copy)]
enum Tolerance {
    /// This far.
    Abs(f64),
    /// This share of the number.
    Rel(f64),
}

/// What lies between a number and a reading that is not near it.
enum Gap<'py> {
    /// This far.
    Of(Bound<'py, PyAny>),
    /// The two have no gap, for the reason that the words give.
    Unlike(String),
}

/// `purba.approx(number, /, *, abs=…)`, or `rel=…`: an expected number, and how
/// far from it a reading may be.
#[pyclass(frozen, module = "purba", name = "approx")]
pub struct Approx {
    number: Py<PyAny>,
    tolerance: Tolerance,
}

#[pymethods]
impl Approx {
    /// # Errors
    ///
    /// `TypeError` when it takes no tolerance or two, or when the value or the
    /// tolerance is no number, and `ValueError` when the tolerance is below 0 or
    /// is nan.
    #[new]
    #[pyo3(signature = (number, /, *, abs = None, rel = None))]
    fn new(number: Bound<'_, PyAny>, abs: Option<f64>, rel: Option<f64>) -> PyResult<Self> {
        let (size, tolerance) = match (abs, rel) {
            (Some(size), None) => (size, Tolerance::Abs(size)),
            (None, Some(size)) => (size, Tolerance::Rel(size)),
            _ => {
                return Err(PyTypeError::new_err(
                    "an approx takes one tolerance, abs= or rel=",
                ));
            }
        };
        let is_number = number.is_instance_of::<PyInt>()
            || number.is_instance_of::<PyFloat>()
            || number.is_instance_of::<PyComplex>();
        if !is_number || number.is_instance_of::<PyBool>() {
            return Err(PyTypeError::new_err(format!(
                "an approx takes one number, and got {}",
                class(&number)?
            )));
        }
        // `nan >= 0.0` is false.
        if size >= 0.0 {
            Ok(Self {
                number: number.unbind(),
                tolerance,
            })
        } else {
            Err(PyValueError::new_err(
                "the tolerance of an approx is 0 or more",
            ))
        }
    }

    /// It takes no words of the gap, since a signal handler can raise there, and
    /// this raise must not hide that the two differ.
    fn __eq__(&self, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        Ok(self.gap(other)?.is_none())
    }

    /// # Errors
    ///
    /// Always, since a case may give an `approx` to a test that compares by
    /// another operator.
    #[expect(clippy::unused_self, reason = "Python calls it with self")]
    fn __ne__(&self, _other: &Bound<'_, PyAny>) -> PyResult<bool> {
        Err(PyTypeError::new_err("only == takes an approx"))
    }

    #[classattr]
    const __hash__: Option<Py<PyAny>> = None;

    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let reach = PyFloat::new(py, self.reach(py)?);
        let reach: String = reach.call_method1("__format__", (".1e",))?.extract()?;
        Ok(format!("{} ± {reach}", self.number(py).repr()?.to_str()?))
    }
}

impl Approx {
    /// The number that a reading is near.
    #[must_use]
    pub fn number<'py>(&self, py: Python<'py>) -> &Bound<'py, PyAny> {
        self.number.bind(py)
    }

    /// How far a reading may be from the number.
    fn reach(&self, py: Python<'_>) -> PyResult<f64> {
        match self.tolerance {
            Tolerance::Abs(size) => Ok(size),
            Tolerance::Rel(share) => Ok(share * self.number(py).abs()?.extract::<f64>()?),
        }
    }

    /// The gap between the number and a `reading` that is too far from it, or
    /// `None` when it lies within the tolerance.
    ///
    /// # Errors
    ///
    /// A signal handler raised, or Python raised as it compared the two, such as
    /// an `OverflowError` for an int too large for a float.
    fn gap<'py>(&self, reading: &Bound<'py, PyAny>) -> PyResult<Option<Gap<'py>>> {
        let py = reading.py();
        let number = self.number(py);
        if reading.is_instance_of::<PyBool>() {
            return Ok(Some(Gap::Unlike(format!(
                "a bool is not {}",
                class(number)?
            ))));
        }
        let gap = match own(py, reading.sub(number))? {
            Ok(gap) => gap.abs()?,
            Err(err) if err.is_instance_of::<PyTypeError>(py) => {
                let (reading, number) = (class(reading)?, class(number)?);
                return Ok(Some(Gap::Unlike(format!(
                    "{reading} and {number} do not subtract"
                ))));
            }
            Err(err) => return Err(err),
        };
        // The gap of two equal infinities is nan. A `Decimal` that is nan raises
        // when Python orders it, and only nan differs from itself.
        let near = reading.eq(number)?
            || gap.eq(&gap)? && gap.lt(f64::INFINITY)? && gap.le(self.reach(py)?)?;
        Ok((!near).then_some(Gap::Of(gap)))
    }

    /// The words of a `reading` that is too far from the number, or `None` when
    /// it lies within the tolerance.
    ///
    /// # Errors
    ///
    /// A signal handler raised, or Python raised as it compared the two, such as
    /// an `OverflowError` for an int too large for a float.
    pub fn apart(&self, reading: &Bound<'_, PyAny>) -> PyResult<Option<String>> {
        let py = reading.py();
        let gap = match self.gap(reading)? {
            Some(Gap::Of(gap)) => gap,
            Some(Gap::Unlike(words)) => return Ok(Some(words)),
            None => return Ok(None),
        };
        // Python formats no int that is too large for a float as `.3g`.
        let shown = gap.call_method1("__format__", (".3g",));
        let shown = own(py, shown.and_then(|gap| gap.extract::<String>()))?;
        Ok(Some(shown.map_or_else(
            |_| "too far apart to show".to_owned(),
            |gap| format!("{gap} apart"),
        )))
    }
}

/// Whether `value` is the piece `approx`, or the module `purba` that holds it. An
/// `import` here would run a `builtins.__import__` of the test, so this asks a
/// module for its name.
#[must_use]
pub fn holds_approx(value: &Bound<'_, PyAny>) -> bool {
    value.is(Approx::type_object(value.py()))
        || value
            .cast::<PyModule>()
            .is_ok_and(|module| module.name().is_ok_and(|name| plain(&name) == MODULE))
}

/// The name of the class of `value`, after its article: `an int`.
fn class(value: &Bound<'_, PyAny>) -> PyResult<String> {
    Ok(article(&plain(&value.get_type().name()?)))
}
