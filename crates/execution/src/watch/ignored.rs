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
    /// What `CPython` did as its own code raised, where no function in Python raised.
    doing: Option<String>,
}

static KEPT: Mutex<Vec<Ignored>> = Mutex::new(Vec::new());

/// Keeps the exception of `args`, which `sys.unraisablehook` takes.
pub fn keep(args: &Bound<'_, PyAny>) -> PyResult<()> {
    let py = args.py();
    crate::held::spoke();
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
    let doing = if first.is_none() || runs(&first.getattr("tb_frame")?)? {
        let said = args.getattr("err_msg")?;
        Some(if said.is_none() {
            format!("in {}", object.repr()?)
        } else {
            let said = said.str()?.to_string();
            said.strip_prefix("Exception ignored ")
                .unwrap_or(&said)
                .to_owned()
        })
    } else {
        None
    };
    KEPT.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(Ignored {
            at,
            raiser,
            raised,
            file,
            doing,
        });
    Ok(())
}

/// Whether `frame` still runs, so that `CPython` took it for want of a frame that raised.
fn runs(frame: &Bound<'_, PyAny>) -> PyResult<bool> {
    let Some(mut one) = warning::running(frame.py()) else {
        return Ok(false);
    };
    while !one.is_none() {
        if one.is(frame) {
            return Ok(true);
        }
        one = one.getattr("f_back")?;
    }
    Ok(false)
}

/// The words of the line for each exception kept since the last take, if any was,
/// beside the line of the test that the first sorts at.
/// `unled` says when it came, for each one that no stage names. With no `unled`, such a
/// one does not count.
pub fn take(folders: &whence::Folders, unled: Option<&str>) -> Option<(usize, String)> {
    let mut kept = std::mem::take(&mut *KEPT.lock().unwrap_or_else(PoisonError::into_inner));
    kept.retain(|one| one.at.is_some() || unled.is_some());
    let sorts = kept.first().map_or(0, |one| match &one.at {
        Some(At::Load | At::Build | At::Fixture { .. }) => 0,
        Some(At::Line(line)) => *line,
        Some(At::Call) => usize::MAX - 1,
        Some(At::Undo) | None => usize::MAX,
    });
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
                Some(At::Call) => "in the call of the test".to_owned(),
                Some(At::Undo) => "as its stocks were undone".to_owned(),
                None => unled.unwrap_or_default().to_owned(),
            };
            // Not rated: `names-raiser-or-step` mends what the raters found in `names-the-raiser`.
            if form == "names-raiser-or-step" {
                let when = match &one.at {
                    Some(At::Line(_)) => format!("{when} of the test"),
                    _ => when,
                };
                match &one.doing {
                    Some(doing) => format!("{} came {when}, {doing}", one.raised),
                    None => format!("{raiser} raised {raised} {when}"),
                }
            } else {
                format!("{raiser} raised {raised} {when}")
            }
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
    (!said.is_empty()).then(|| (sorts, format!("{}{tail}", said.join("; "))))
}
