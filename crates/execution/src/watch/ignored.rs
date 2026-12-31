//! PROTOTYPE of #1885, throwaway: keeps each exception that `CPython` ignores, until
//! the watch takes it. `PURBA_PROTO_WORDS` picks the words of its line.

use std::sync::{Mutex, PoisonError};

use pyo3::types::PyAnyMethods;
use pyo3::{Bound, PyAny, PyErr, PyResult};

use super::warning::{self, At};
use crate::whence;

pub const CHECK: &str = "ignored-exception";

struct Ignored {
    at: Option<At>,
    raiser: String,
    raised: String,
    file: Option<(String, usize)>,
}

static KEPT: Mutex<Vec<Ignored>> = Mutex::new(Vec::new());

/// Keeps the exception of `args`, which `sys.unraisablehook` takes.
pub fn keep(args: &Bound<'_, PyAny>) -> PyResult<()> {
    let py = args.py();
    let object = args.getattr("object")?;
    // CPython 3.14 gives no object, so the function that CPython called comes first.
    let first = args.getattr("exc_traceback")?;
    let called = first
        .getattr("tb_frame")
        .and_then(|frame| frame.getattr("f_code")?.getattr("co_qualname"));
    let raiser = match called.or_else(|_| object.getattr("__qualname__")) {
        Ok(name) => name.str()?.to_string(),
        Err(_) => object
            .get_type()
            .getattr("__qualname__")?
            .str()?
            .to_string(),
    };
    let value = args.getattr("exc_value")?;
    let raised = if value.is_none() {
        args.getattr("exc_type")?
            .getattr("__qualname__")?
            .str()?
            .to_string()
    } else {
        purba_kit::told(&PyErr::from_value(value)).text
    };
    let mut file = None;
    let mut trace = args.getattr("exc_traceback")?;
    while !trace.is_none() {
        let code = trace.getattr("tb_frame")?.getattr("f_code")?;
        file = Some((
            code.getattr("co_filename")?.str()?.to_string(),
            trace.getattr("tb_lineno")?.extract()?,
        ));
        trace = trace.getattr("tb_next")?;
    }
    let at = warning::recorder(py).at(py)?;
    KEPT.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(Ignored {
            at,
            raiser,
            raised,
            file,
        });
    Ok(())
}

/// The words of the line for each exception kept since the last take, if any was.
pub fn take(folders: &whence::Folders) -> Option<String> {
    let kept = std::mem::take(&mut *KEPT.lock().unwrap_or_else(PoisonError::into_inner));
    let form = std::env::var("PURBA_PROTO_WORDS").unwrap_or_default();
    let mut said: Vec<String> = Vec::new();
    for one in &kept {
        let raised = one.file.as_ref().map_or_else(
            || one.raised.clone(),
            |(file, line)| {
                format!(
                    "{} ({}:{line})",
                    one.raised,
                    whence::from_root(folders, file)
                )
            },
        );
        let raiser = &one.raiser;
        let words = if form == "names-the-line" {
            let led = match &one.at {
                Some(At::Load) => "importing the file".to_owned(),
                Some(At::Build) => "the build of its inputs".to_owned(),
                Some(At::Fixture { name, line, .. }) => {
                    line.map_or_else(|| name.clone(), |line| format!("line {line} of {name}"))
                }
                Some(At::Line(line)) => format!("line {line}"),
                Some(At::Call) => "the end of the test".to_owned(),
                Some(At::Undo) => "the undo of its stocks".to_owned(),
                None => "the end of its process".to_owned(),
            };
            format!("{led} gave {raised}, and Python ignored it in {raiser}")
        } else {
            let when = match &one.at {
                Some(At::Load) => "as the file loaded".to_owned(),
                Some(At::Build) => "as its inputs were built".to_owned(),
                Some(At::Fixture { name, line, .. }) => line.map_or_else(
                    || format!("in {name}"),
                    |line| format!("at line {line} of {name}"),
                ),
                Some(At::Line(line)) => format!("at line {line}"),
                Some(At::Call) => "as the test ended".to_owned(),
                Some(At::Undo) => "as its stocks were undone".to_owned(),
                None => "as its process ended".to_owned(),
            };
            format!("{raiser} raised {raised} {when}")
        };
        if !said.contains(&words) {
            said.push(words);
        }
    }
    let tail = match form.as_str() {
        "names-the-line" => "",
        "says-way-out" => {
            ", where no code can catch it: fix that raise, or call that cleanup in the test"
        }
        _ => ", and Python ignored it",
    };
    (!said.is_empty()).then(|| format!("{}{tail}", said.join("; ")))
}
