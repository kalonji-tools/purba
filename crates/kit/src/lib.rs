//! The kit: each piece that a test imports from purba, its name, its fit with
//! each other piece, and the object that a test calls.

use pyo3::types::{PyAny, PyCFunction, PyString};
use pyo3::{Bound, PyResult, pyfunction, wrap_pyfunction};

/// The name of the piece that gives a test a tag. It sits on the `def`, as
/// `@purba.tag("slow")`.
pub const TAG: &str = "tag";

/// Whether two tags of one test fit: they fit when their words differ.
#[must_use]
pub fn tags_fit(first: &str, second: &str) -> bool {
    first != second
}

/// `purba.tag(word)`: the decorator that returns the test it takes. Selection
/// reads the word from the source, so the object reads no table. A word that is
/// no `str` raises `TypeError`.
///
/// # Errors
///
/// `word` is no `str`.
#[pyfunction]
#[pyo3(signature = (word, /))]
pub fn tag<'py>(word: &Bound<'py, PyString>) -> PyResult<Bound<'py, PyCFunction>> {
    wrap_pyfunction!(tagged, word.py())
}

/// The test that `@purba.tag(…)` takes, unchanged.
#[pyfunction]
#[pyo3(signature = (test, /))]
const fn tagged(test: Bound<'_, PyAny>) -> Bound<'_, PyAny> {
    test
}
