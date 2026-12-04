use pyo3::types::{PyAnyMethods, PyBool, PyString};
use pyo3::{Bound, PyAny, Python};

/// A test that `skip_if(condition, reason)` decorated.
fn decorated<'py>(py: Python<'py>, condition: bool, reason: &str) -> Bound<'py, PyAny> {
    let test = py
        .eval(c"lambda: None", None, None)
        .expect("a lambda is an expression");
    let skip = purba_kit::skip_if(
        PyBool::new(py, condition).as_any(),
        PyString::new(py, reason).as_any(),
    )
    .expect("a bool and a str are what skip_if takes");
    Bound::new(py, skip)
        .expect("Python holds the Skip")
        .call1((test,))
        .expect("the Skip takes the test")
}

#[test]
fn the_kit_reads_the_reason_that_skip_if_set_when_its_condition_held() {
    Python::initialize();
    Python::attach(|py| {
        assert_eq!(
            purba_kit::skipped(&decorated(py, true, "needs a POSIX pipe")).as_deref(),
            Some("needs a POSIX pipe"),
            "the reason that skip_if set reads back"
        );
        assert_eq!(
            purba_kit::skipped(&decorated(py, false, "needs a POSIX pipe")),
            None,
            "a condition that did not hold sets no reason"
        );
    });
}
