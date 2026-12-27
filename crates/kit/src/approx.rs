//! The piece that compares a float that the code computed, within the
//! tolerance that the test names: `approx(number, abs=…)` or
//! `approx(number, rel=…)`.

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::types::{
    PyAnyMethods, PyBool, PyComplex, PyFloat, PyInt, PyStringMethods, PyTypeMethods,
};
use pyo3::{Bound, Py, PyAny, PyResult, PyTypeInfo, Python, pyclass, pymethods};

use crate::{MODULE, article};

/// How far a reading may be from the number.
#[derive(Clone, Copy)]
enum Tolerance {
    /// This far.
    Abs(f64),
    /// This share of the number.
    Rel(f64),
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

    fn __eq__(&self, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        Ok(self.apart(other)?.is_none())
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
        Ok(format!(
            "{} ± {}",
            self.number(py).repr()?.to_str()?,
            reach.call_method1("__format__", (".1e",))?
        ))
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

    /// The words of a `reading` that is too far from the number, or `None` when
    /// it lies within the tolerance.
    ///
    /// # Errors
    ///
    /// Python raised as it compared the two, such as an `OverflowError` for an
    /// int too large for a float.
    pub fn apart(&self, reading: &Bound<'_, PyAny>) -> PyResult<Option<String>> {
        let py = reading.py();
        let number = self.number(py);
        if reading.is_instance_of::<PyBool>() {
            return Ok(Some(format!("a bool is not {}", class(number)?)));
        }
        let gap = match reading.sub(number) {
            Ok(gap) => gap.abs()?,
            Err(err) if err.is_instance_of::<PyTypeError>(py) => {
                let (reading, number) = (class(reading)?, class(number)?);
                return Ok(Some(format!("{reading} and {number} do not subtract")));
            }
            Err(err) => return Err(err),
        };
        // The gap of two equal infinities is nan. A `Decimal` that is nan raises
        // when Python orders it, and only nan differs from itself.
        let near = reading.eq(number)?
            || gap.eq(&gap)? && gap.lt(f64::INFINITY)? && gap.le(self.reach(py)?)?;
        if near {
            return Ok(None);
        }
        // Python formats no int that is too large for a float as `.3g`.
        Ok(Some(gap.call_method1("__format__", (".3g",)).map_or_else(
            |_| "too far apart to show".to_owned(),
            |gap| format!("{gap} apart"),
        )))
    }
}

/// Whether `value` is the piece `approx`, or the module `purba` that holds it.
#[must_use]
pub fn holds_approx(value: &Bound<'_, PyAny>) -> bool {
    let py = value.py();
    value.is(Approx::type_object(py)) || py.import(MODULE).is_ok_and(|purba| value.is(&purba))
}

/// The name of the class of `value`, after its article: `an int`.
fn class(value: &Bound<'_, PyAny>) -> PyResult<String> {
    Ok(article(&value.get_type().name()?.to_string()))
}
