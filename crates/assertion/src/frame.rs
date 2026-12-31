//! Where an assert runs, read from the frames of Python.

use pyo3::types::PyAnyMethods;
use pyo3::{Bound, PyAny, PyResult, Python};

use crate::rewrite::Mark;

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
    Ok(ran_in_the_act(line, reach(py, file)?))
}

/// The rule that an assert in the act breaks.
const ACT: &str = "one test checks one state; check this state in a test of its own";

/// The words of an assert at `line` that ran in the act: of the test's own
/// body, or of the function that `helper` names after the line of the test.
pub fn ran_in_the_act(line: usize, helper: Option<(usize, String)>) -> String {
    match helper {
        None => format!("line {line}: an assert ran in the act; {ACT}"),
        Some((reaches, name)) => format!(
            "line {reaches} reaches line {line} of {name}, which ran an assert in the act; {ACT}"
        ),
    }
}

/// The words of the assert of `marks` that a raise ended in the act, or `None`
/// when it ended none, or one in the cleanup of a `with`. `traceback` is that
/// of the raise, from the frame of the test in, and `file` is the module's
/// file. It finds the assert by its line, so a statement that raised on the
/// line of an assert counts as that assert.
pub fn raised_in_the_act(
    traceback: &Bound<'_, PyAny>,
    marks: &[Mark],
    file: &Bound<'_, PyAny>,
) -> PyResult<Option<String>> {
    let mut reaches = None;
    let mut at = traceback.clone();
    while !at.is_none() {
        // CPython gives `None` where the code of a frame has no line.
        let line: Option<usize> = at.getattr("tb_lineno")?.extract()?;
        let code = at.getattr("tb_frame")?.getattr("f_code")?;
        let name: String = code.getattr("co_name")?.extract()?;
        if CLEANUPS.contains(&name.as_str()) {
            break;
        }
        if code.getattr("co_filename")?.eq(file)?
            && let Some(line) = line
            && let Some(mark) = marks
                .iter()
                .find(|mark| (mark.line..=mark.last).contains(&line))
        {
            let helper = reaches.map(|reaches| (reaches, name));
            return Ok(Some(ran_in_the_act(mark.line, helper)));
        }
        reaches = reaches.or(line);
        at = at.getattr("tb_next")?;
    }
    Ok(None)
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

/// The names of the methods that clean up a `with` and an `async with`.
const CLEANUPS: [&str; 2] = ["__exit__", "__aexit__"];

/// Whether a frame of the call that runs now, from the innermost out, runs the
/// cleanup of a `with` or of an `async with`.
pub fn in_cleanup(py: Python<'_>) -> PyResult<bool> {
    for frame in frames(&frame(py)?)? {
        let name: String = frame.getattr("f_code")?.getattr("co_name")?.extract()?;
        if CLEANUPS.contains(&name.as_str()) {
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
