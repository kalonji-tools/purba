//! The task of an async case. Its Python half, `task.py`, holds the loop.
//!
//! `docs/decisions/purba-runs-an-async-case-on-a-loop-of-its-own-in-one-task-from-its-first-input-to-its-last-undo.md`

use std::sync::{Mutex, PoisonError};

use pyo3::sync::PyOnceLock;
use pyo3::types::{PyAnyMethods, PyBytes, PyBytesMethods, PyDict, PyTuple};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python};

use crate::process;

/// What the task calls.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Calls {
    /// A fixture, or a method of a stock that builds an input.
    Input,
    Test,
    /// A method of a stock that undoes one, which each stop leaves the next of.
    Undo,
}

static CLASS: PyOnceLock<Py<PyAny>> = PyOnceLock::new();

/// The case that runs, once its first call opened its loop, and the pid of its process.
static CASE: Mutex<Option<(libc::pid_t, Py<PyAny>)>> = Mutex::new(None);

/// Imports `asyncio` and compiles `task.py`, which a zygote does once for each case that it
/// forks.
///
/// # Errors
///
/// Python could not import `asyncio`.
pub fn prepare(py: Python<'_>) -> PyResult<&Bound<'_, PyAny>> {
    let class = CLASS.get_or_try_init(py, || -> PyResult<_> {
        let builtins = py.import("builtins")?;
        let text = include_str!("task.py");
        // A file in angle brackets, which no row and no frame of a line names.
        let code = builtins.call_method1("compile", (text, "<purba>", "exec"))?;
        let names = PyDict::new(py);
        names.set_item("__name__", "<purba>")?;
        builtins.call_method1("exec", (code, &names))?;
        Ok(names.as_any().get_item("Case")?.unbind())
    })?;
    Ok(class.bind(py))
}

/// The case that runs now, if its loop is open.
fn case(py: Python<'_>) -> Option<Bound<'_, PyAny>> {
    let case = CASE.lock().unwrap_or_else(PoisonError::into_inner);
    case.as_ref().map(|(_, case)| case.bind(py).clone())
}

/// Calls `function` in the task of the case, which awaits what an async one gives. The first
/// call opens the loop.
///
/// # Errors
///
/// What `function` raised, or `KeyboardInterrupt` when a stop cancelled it.
pub fn run<'py>(
    function: &Bound<'py, PyAny>,
    args: &Bound<'py, PyTuple>,
    kwargs: Option<&Bound<'py, PyDict>>,
    calls: Calls,
) -> PyResult<Bound<'py, PyAny>> {
    let py = function.py();
    let open = if let Some(open) = case(py) {
        open
    } else {
        let opened = prepare(py)?.call0()?;
        *CASE.lock().unwrap_or_else(PoisonError::into_inner) =
            Some((process::pid(), opened.clone().unbind()));
        opened
    };
    let none = PyDict::new(py);
    let kwargs = kwargs.unwrap_or(&none);
    let call = (
        function,
        args,
        kwargs,
        calls == Calls::Test,
        calls == Calls::Undo,
    );
    let gave = purba_kit::tester(py, || open.call_method1("run", call))?;
    let (held, value): (bool, Bound<'py, PyAny>) = gave.extract()?;
    if held {
        return Ok(value);
    }
    // A panic goes on from here, as it does from a call of Rust.
    PyErr::from_value(value).restore(py);
    Err(PyErr::fetch(py))
}

/// Stops the call of the task that runs now, for a signal handler. `raises` says that the
/// handler can raise in a task that holds the loop. `None` when no loop is open, and else
/// whether the handler must raise.
///
/// # Errors
///
/// The loop refused the cancel.
pub fn stop(py: Python<'_>, raises: bool) -> PyResult<Option<bool>> {
    case(py)
        .map(|case| case.call_method1("stop", (raises,))?.extract())
        .transpose()
}

/// Adds the stack of the task to the one that `faulthandler` wrote, when the task waits.
///
/// # Errors
///
/// Python could not read the stack.
pub fn show(py: Python<'_>) -> PyResult<()> {
    let Some(case) = case(py) else {
        return Ok(());
    };
    let stack = case.call_method0("waits")?;
    if let Ok(stack) = stack.cast::<PyBytes>() {
        let stack = stack.as_bytes();
        // SAFETY: `write` reads `stack.len()` bytes of `stack`, and may refuse them.
        unsafe { libc::write(process::stacks(), stack.as_ptr().cast(), stack.len()) };
    }
    Ok(())
}

/// Closes the loop of the case, if its first call opened one in this process. A process
/// that the test forks shares the poll of the loop, and a close there would take the
/// descriptors of the case from it.
///
/// # Errors
///
/// A raise of the tester's code as the loop closed.
pub fn close(py: Python<'_>) -> PyResult<()> {
    let open = CASE.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some((_, open)) = open.filter(|(owner, _)| *owner == process::pid()) {
        purba_kit::tester(py, || open.call_method0(py, "close"))?;
    }
    Ok(())
}
