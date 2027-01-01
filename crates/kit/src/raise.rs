//! Whose a raise is: the code's that purba called, or the test's.

use pyo3::exceptions::PyException;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyAnyMethods, PyInt, PyString, PyStringMethods, PyTuple, PyTupleMethods};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python};

/// The flag of a code object that takes `*args`, `CO_VARARGS`.
/// <https://docs.python.org/3.12/library/inspect.html#code-objects-bit-flags>
const VARARGS: u32 = 0x04;

/// What a call into the tester's code gave, or the `Exception` that this code
/// raised itself.
///
/// # Errors
///
/// A raise that belongs to the test: one of a signal handler, or one that is no
/// `Exception`, such as an interrupt.
pub fn own<T>(py: Python<'_>, gave: PyResult<T>) -> PyResult<PyResult<T>> {
    match gave {
        Err(err) if !err.is_instance_of::<PyException>(py) || of_a_handler(py, &err) => Err(err),
        gave => Ok(gave),
    }
}

/// Whether `err` is the cancel of a task. It does not import `asyncio`, since no task runs
/// without it.
#[must_use]
pub fn is_cancel(py: Python<'_>, err: &PyErr) -> bool {
    py.import("sys")
        .and_then(|sys| sys.getattr("modules")?.get_item("asyncio"))
        .and_then(|asyncio| asyncio.getattr("CancelledError"))
        .is_ok_and(|cancel| err.is_instance(py, &cancel))
}

/// Whether a signal handler raised `err`, which a frame of the traceback shows.
///
/// shortcut: this misses the signal handlers that the Downside of
/// `docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md`
/// names; look into the object of the signal handler once a tester meets one.
pub fn of_a_handler(py: Python<'_>, err: &PyErr) -> bool {
    let look = || -> PyResult<bool> {
        let handlers = handlers(py).unwrap_or_default();
        let mut at = err.traceback(py).map(Bound::into_any);
        while let Some(entry) = at {
            if runs_a_handler(&entry.getattr("tb_frame")?, &handlers)? {
                return Ok(true);
            }
            at = Some(entry.getattr("tb_next")?).filter(|next| !next.is_none());
        }
        Ok(false)
    };
    look().unwrap_or(false)
}

/// The code of each function, or method, that handles a signal now. It asks no
/// other object for its `__code__`, which can run the tester's code.
fn handlers(py: Python<'_>) -> PyResult<Vec<Bound<'_, PyAny>>> {
    static VALID: PyOnceLock<Py<PyAny>> = PyOnceLock::new();
    static HANDLER: PyOnceLock<Py<PyAny>> = PyOnceLock::new();
    static FUNCTION: PyOnceLock<Py<PyAny>> = PyOnceLock::new();
    static METHOD: PyOnceLock<Py<PyAny>> = PyOnceLock::new();
    let handler_of = HANDLER.import(py, "_signal", "getsignal")?;
    let function = FUNCTION.import(py, "types", "FunctionType")?;
    let method = METHOD.import(py, "types", "MethodType")?;
    let mut codes = Vec::new();
    for signal in VALID
        .import(py, "_signal", "valid_signals")?
        .call0()?
        .try_iter()?
    {
        let mut handler = handler_of.call1((signal?,))?;
        if handler.get_type().is(method) {
            handler = handler.getattr("__func__")?;
        }
        if handler.get_type().is(function) {
            codes.push(handler.getattr("__code__")?);
        }
    }
    Ok(codes)
}

/// Whether `frame` runs a signal handler. Python hands one the number of the
/// signal, and next the frame that it interrupted, which called `frame`:
/// <https://docs.python.org/3.12/library/signal.html#signal.signal>
/// A function whose code is one of `handlers` can also have deleted what it took,
/// or hold another value in the place of the number. Its code alone does not
/// tell, since the functions under one decorator share the code of its wrapper.
fn runs_a_handler(frame: &Bound<'_, PyAny>, handlers: &[Bound<'_, PyAny>]) -> PyResult<bool> {
    let caller = frame.getattr("f_back")?;
    if caller.is_none() {
        return Ok(false);
    }
    let code = frame.getattr("f_code")?;
    let count: usize = code.getattr("co_argcount")?.extract()?;
    let keywords: usize = code.getattr("co_kwonlyargcount")?.extract()?;
    let names = code.getattr("co_varnames")?.cast_into::<PyTuple>()?;
    let locals = frame.getattr("f_locals")?;
    // An argument that the code deleted is `None` here.
    let mut took: Vec<Option<Bound<'_, PyAny>>> = names
        .iter()
        .take(count)
        .map(|name| locals.get_item(name).ok())
        .collect();
    if code.getattr("co_flags")?.extract::<u32>()? & VARARGS != 0 {
        match locals.get_item(names.get_item(count + keywords)?) {
            // Code that put another value in the place of `*args` hides what it took.
            Ok(rest) => took.extend(rest.cast::<PyTuple>().into_iter().flatten().map(Some)),
            Err(_) => took.push(None),
        }
    }
    let known = handlers.iter().any(|handler| handler.is(&code));
    let handed = took.windows(2).any(|pair| {
        let number = |held: &Bound<'_, PyAny>| held.is_instance_of::<PyInt>();
        (known || pair[0].as_ref().is_some_and(number))
            && pair[1].as_ref().is_some_and(|held| held.is(&caller))
    });
    Ok(handed || known && took.iter().any(Option::is_none))
}

/// `text` as Rust holds it.
///
/// `Display` of an object of Python calls `str()`, which runs a waiting signal
/// handler, and drops its raise:
/// <https://github.com/PyO3/pyo3/blob/v0.29.2/src/instance.rs#L768-L783>
/// So the text of a test's value comes from here.
#[must_use]
pub fn plain(text: &Bound<'_, PyString>) -> String {
    text.to_string_lossy().into_owned()
}

/// `<type>: <message>` of `err`, which the tester's code raised.
///
/// # Errors
///
/// A raise that belongs to the test, as [`own`] says, as Python took the message.
pub fn said(py: Python<'_>, err: &PyErr) -> PyResult<String> {
    let value = err.value(py);
    let message = own(py, value.str())?.map_or_else(
        |_| "<exception str() failed>".to_owned(),
        |message| plain(&message),
    );
    Ok(format!(
        "{}: {message}",
        crate::qualname(value.get_type().as_any())
    ))
}
