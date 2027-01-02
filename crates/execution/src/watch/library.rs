//! The watch of the import of a library in a holder: whether each module can share it.

use std::sync::atomic::{AtomicBool, Ordering};

use pyo3::types::{
    PyAnyMethods, PyCFunction, PyDict, PyDictMethods, PyList, PyListMethods, PyModule,
};
use pyo3::{Bound, Py, PyAny, PyResult, Python};

use super::{children, shares, start};
use crate::{interrupt, whence};

/// Whether the library registered a function that must not run in a holder, or at the end of
/// each zygote.
static REGISTERED: AtomicBool = AtomicBool::new(false);

/// Runs `import`, which imports a library in a holder. Says whether a module that imports that
/// library finds all that the import did, and nothing else changed. `names` are the modules of
/// the run, which load in their own zygotes alone.
///
/// # Errors
///
/// Python could not say what the process holds.
pub fn import<'n>(
    py: Python<'_>,
    names: impl Iterator<Item = &'n str> + Clone,
    import: impl FnOnce() -> PyResult<()>,
) -> PyResult<bool> {
    start();
    // purba puts a trace of the tester's code aside while none of that code runs.
    let look = |names| purba_kit::tester(py, || look(py, names));
    let before = look(names.clone())?;
    let at_exit = noted(py, "atexit", "register", |_| true)?;
    // The hooks for the child alone run in each process that a holder forks, as they should.
    let at_fork = noted(py, "os", "register_at_fork", |hooks| {
        ["before", "after_in_parent"]
            .iter()
            .any(|when| hooks.contains(when).unwrap_or(true))
    })?;
    let (imported, landed) = interrupt::starting(py, || {
        purba_kit::tester(py, import)?;
        // Else what the import left in a cycle goes away in the zygote, and charges the module.
        py.import("gc")?.call_method0("collect").map(drop)
    });
    for (module, name, real) in [at_exit, at_fork] {
        module.setattr(name, real)?;
    }
    Ok(matches!(imported, Some(Ok(())))
        && !landed
        && !REGISTERED.load(Ordering::SeqCst)
        && look(names)?.eq(before)?
        && !shares(py)?
        && children::alive().is_empty())
}

/// What a library must leave as it was, and each of `names` that is loaded.
fn look<'py, 'n>(
    py: Python<'py>,
    names: impl Iterator<Item = &'n str>,
) -> PyResult<Bound<'py, PyList>> {
    /// The ids that `sys.monitoring` gives to its tools.
    const TOOLS: u8 = 6;
    let (sys, os) = (py.import("sys")?, py.import("os")?);
    let seen = PyList::empty(py);
    for name in [
        "excepthook",
        "unraisablehook",
        "displayhook",
        "breakpointhook",
        "stdin",
        "stdout",
        "stderr",
    ] {
        seen.append(sys.getattr(name)?)?;
    }
    seen.append(py.import("threading")?.getattr("excepthook")?)?;
    seen.append(sys.call_method0("gettrace")?)?;
    seen.append(sys.call_method0("getprofile")?)?;
    for tool in 0..TOOLS {
        seen.append(
            sys.getattr("monitoring")?
                .call_method1("get_tool", (tool,))?,
        )?;
    }
    seen.append(sys.getattr("path")?.call_method0("copy")?)?;
    seen.append(os.getattr("environ")?.call_method0("copy")?)?;
    seen.append(os.call_method0("getcwd")?)?;
    let signals = py.import("_signal")?;
    for signum in 1..signals.getattr("NSIG")?.extract::<i32>()? {
        // The C library keeps some numbers for itself.
        if let Ok(handler) = signals.call_method1("getsignal", (signum,)) {
            seen.append(handler)?;
        }
    }
    // `weakref` registers one function for all finalizers of the process.
    let finalizers = py.import("weakref")?.getattr("finalize")?;
    for finalizer in finalizers.getattr("_registry")?.cast::<PyDict>()?.keys() {
        if finalizer.getattr("atexit")?.is_truthy()? {
            seen.append(finalizer)?;
        }
    }
    let modules = sys.getattr("modules")?;
    for name in names {
        if modules.contains(name)? {
            seen.append(name)?;
        }
    }
    Ok(seen)
}

/// Puts in the place of the function `name` of `module` one that calls it, and that notes each
/// call whose keywords `counts` takes. The standard library registers functions that work on
/// what the process holds by then, so a call of its own does not count. Gives what the function
/// replaced.
fn noted<'py>(
    py: Python<'py>,
    module: &str,
    name: &'static str,
    counts: fn(&Bound<'_, PyDict>) -> bool,
) -> PyResult<(Bound<'py, PyModule>, &'static str, Py<PyAny>)> {
    let module = py.import(module)?;
    let real = module.getattr(name)?.unbind();
    let calls = real.clone_ref(py);
    let register = PyCFunction::new_closure(py, None, None, move |args, keywords| {
        let py = args.py();
        let none = PyDict::new(py);
        if counts(keywords.unwrap_or(&none)) && !by_standard_library(py)? {
            REGISTERED.store(true, Ordering::SeqCst);
        }
        calls.call(py, args, keywords)
    })?;
    module.setattr(name, register)?;
    Ok((module, name, real))
}

/// Whether the code that runs now is of the standard library.
fn by_standard_library(py: Python<'_>) -> PyResult<bool> {
    let Some(frame) = whence::running(py) else {
        return Ok(false);
    };
    let Ok(name) = frame.getattr("f_globals")?.get_item("__name__") else {
        return Ok(false);
    };
    let name = name.str()?.to_string();
    let package = name.split('.').next().unwrap_or_default();
    py.import("sys")?
        .getattr("stdlib_module_names")?
        .contains(package)
}
