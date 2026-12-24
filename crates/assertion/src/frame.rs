//! Where an assert runs, read from the frames of Python.

use pyo3::types::PyAnyMethods;
use pyo3::{Bound, PyAny, PyResult, Python};

/// Where the assert at `line` runs. It is `line N` when the innermost frame
/// is the test's own frame. Else it is `line T reaches line N of F, which`.
/// `T` is the line that the test runs, and `F` names the function of the
/// innermost frame. The test is the outermost frame whose code comes from
/// `file`, the module's file.
pub fn place(py: Python<'_>, line: usize, file: &Bound<'_, PyAny>) -> PyResult<String> {
    Ok(match reach(py, file)? {
        None => format!("line {line}"),
        Some((reaches, name)) => format!("line {reaches} reaches line {line} of {name}, which"),
    })
}

/// The words of an assert at `line` that ran in the act, where `file` is the
/// module's file, at the place that [`place`] names.
pub fn in_the_act(py: Python<'_>, line: usize, file: &Bound<'_, PyAny>) -> PyResult<String> {
    Ok(match reach(py, file)? {
        None => ran_in_the_act(line),
        Some((reaches, name)) => format!(
            "line {reaches} reaches line {line} of {name}, which ran an assert in the act; {ACT}"
        ),
    })
}

/// The rule that an assert in the act breaks.
const ACT: &str = "one test checks one state; check this state in a test of its own";

/// The words of an assert at `line` of the test's own body that ran in the act.
pub fn ran_in_the_act(line: usize) -> String {
    format!("line {line}: an assert ran in the act; {ACT}")
}

/// The line that the test runs and the function of the innermost frame, or
/// `None` when the innermost frame is the test's own. The test is the
/// outermost frame whose code comes from `file`, the module's file.
pub fn reach(py: Python<'_>, file: &Bound<'_, PyAny>) -> PyResult<Option<(usize, String)>> {
    let innermost = frame(py)?;
    let mut test = None;
    for frame in frames(&innermost)? {
        if frame.getattr("f_code")?.getattr("co_filename")?.eq(file)? {
            test = Some(frame);
        }
    }
    let Some(test) = test.filter(|test| !test.is(&innermost)) else {
        return Ok(None);
    };
    let reaches: usize = test.getattr("f_lineno")?.extract()?;
    let name: String = innermost.getattr("f_code")?.getattr("co_name")?.extract()?;
    Ok(Some((reaches, name)))
}

/// Whether a frame of the call that runs now, from the innermost out, runs an
/// `__exit__`: the cleanup of a `with`.
pub fn in_cleanup(py: Python<'_>) -> PyResult<bool> {
    for frame in frames(&frame(py)?)? {
        if frame
            .getattr("f_code")?
            .getattr("co_name")?
            .eq("__exit__")?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The innermost frame of Python, in the call that runs now.
pub fn frame(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
    py.import("sys")?.getattr("_getframe")?.call0()
}

/// Each frame of Python from `innermost` out.
fn frames<'py>(innermost: &Bound<'py, PyAny>) -> PyResult<Vec<Bound<'py, PyAny>>> {
    let mut frames = Vec::new();
    let mut frame = innermost.clone();
    while !frame.is_none() {
        let back = frame.getattr("f_back")?;
        frames.push(frame);
        frame = back;
    }
    Ok(frames)
}
