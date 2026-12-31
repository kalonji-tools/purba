//! Each exception that `CPython` ignores, since no code can catch it, until the watch takes it.

use std::sync::{Mutex, PoisonError};

use pyo3::types::PyAnyMethods;
use pyo3::{Bound, PyAny, PyResult, Python};

use super::thread::told;
use super::warning::{self, At};
use crate::facts::Step;
use crate::{process, whence};

/// The check that refuses such an exception.
pub const CHECK: &str = "ignored-exception";

struct Ignored {
    /// What led to it, or `None` when no step of a load or of a case ran.
    at: Option<At>,
    /// The type of the exception and its message.
    raised: String,
    by: By,
}

/// The code that raised.
enum By {
    /// The function that `CPython` called, beside the file and the line of each frame of the
    /// traceback, the innermost last.
    Function(String, Vec<(String, usize)>),
    /// `CPython`'s own code: what it did, as it says it.
    CPython(String),
}

static KEPT: Mutex<Vec<Ignored>> = Mutex::new(Vec::new());

/// Keeps the exception of `args`, which `sys.unraisablehook` takes.
pub fn keep(args: &Bound<'_, PyAny>) -> PyResult<()> {
    process::cpython_writes();
    let kept = Ignored {
        at: warning::recorder(args.py()).at(args.py())?,
        raised: told(&args.getattr("exc_type")?, &args.getattr("exc_value")?)?,
        by: by(args)?,
    };
    KEPT.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(kept);
    Ok(())
}

fn by(args: &Bound<'_, PyAny>) -> PyResult<By> {
    let mut trace = args.getattr("exc_traceback")?;
    // Where a function in C raised, the traceback starts at the frame that called it.
    if trace.is_none() || runs(&trace.getattr("tb_frame")?)? {
        let message = args.getattr("err_msg")?;
        return Ok(By::CPython(if message.is_none() {
            let object = args.getattr("object")?;
            format!(
                "in {}",
                object.repr().or_else(|_| object.get_type().repr())?
            )
        } else {
            let message = message.str()?.to_string();
            message
                .strip_prefix("Exception ignored ")
                .unwrap_or(&message)
                .to_owned()
        }));
    }
    let code = trace.getattr("tb_frame")?.getattr("f_code")?;
    let function = code.getattr("co_qualname")?.str()?.to_string();
    let mut frames = Vec::new();
    while !trace.is_none() {
        let code = trace.getattr("tb_frame")?.getattr("f_code")?;
        let file = code.getattr("co_filename")?.str()?.to_string();
        frames.push((file, trace.getattr("tb_lineno")?.extract()?));
        trace = trace.getattr("tb_next")?;
    }
    Ok(By::Function(function, frames))
}

/// Whether `frame` runs in this thread.
fn runs(frame: &Bound<'_, PyAny>) -> PyResult<bool> {
    let mut one = whence::running(frame.py());
    while let Some(running) = one.filter(|one| !one.is_none()) {
        if running.is(frame) {
            return Ok(true);
        }
        one = Some(running.getattr("f_back")?);
    }
    Ok(false)
}

/// Forgets what a load or a build that stopped left kept. After a case, one that no step led
/// to came as purba let go of the inputs, and [`super::Watch::ignored`] takes it.
pub fn forget(step: Step) {
    KEPT.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .retain(|kept| step == Step::Test && kept.at.is_none());
}

/// The words of each distinct exception kept since the last take, or `None` when none was,
/// beside the line that the first sorts at, as [`warning::said`] sorts a warning. `else_when`
/// says when one came that no step led to. With none, such a one does not count.
pub fn take(
    py: Python<'_>,
    folders: &whence::Folders,
    else_when: Option<&str>,
) -> Option<(usize, String)> {
    let kept = std::mem::take(&mut *KEPT.lock().unwrap_or_else(PoisonError::into_inner));
    let mut first = None;
    let mut said: Vec<String> = Vec::new();
    for Ignored { at, raised, by } in kept {
        let (line, when) = match (at, else_when) {
            (Some(at), _) => (at.sorts_at(), when(&at)),
            (None, Some(when)) => (usize::MAX, when.to_owned()),
            (None, None) => continue,
        };
        first.get_or_insert(line);
        let words = match by {
            By::Function(function, frames) => {
                let place = whence::outside_library(py, folders, &frames)
                    .map_or_else(String::new, |(file, line)| {
                        format!(" ({}:{line})", whence::from_root(folders, file))
                    });
                format!("{function} raised {raised}{place} {when}")
            }
            By::CPython(did) => format!("{raised} came {when}, {did}"),
        };
        if !said.contains(&words) {
            said.push(words);
        }
    }
    first.map(|line| (line, format!("{}, and Python ignored it", said.join("; "))))
}

fn when(at: &At) -> String {
    match at {
        At::Load => "as the file loaded".to_owned(),
        At::Build => "as its inputs were built".to_owned(),
        At::Fixture { name, line, .. } => line.map_or_else(
            || format!("in {name}"),
            |line| format!("at line {line} of {name}"),
        ),
        At::Line(line) => format!("at line {line} of the test"),
        At::Call => "in the call of the test".to_owned(),
        At::Undo => "as its stocks were undone".to_owned(),
    }
}
