//! Turns the debugger of the tester off and on.
//!
//! A debugger watches through the function of `sys.settrace`, as `pdb` does
//! before 3.14, or through its tool of `sys.monitoring`, as `breakpoint()` does
//! from 3.14 on:
//! <https://docs.python.org/3.14/library/pdb.html#pdb.set_default_backend>

use pyo3::sync::PyOnceLock;
use pyo3::types::{PyAnyMethods, PyDict, PyTuple};
use pyo3::{Bound, Py, PyAny, PyResult, Python, pyfunction, wrap_pyfunction};
use std::cell::{Cell, RefCell};

/// `sys.monitoring.DEBUGGER_ID`.
const DEBUGGER: u8 = 0;

/// Python's own functions, which a test can replace in `sys`.
struct Functions {
    gettrace: Py<PyAny>,
    settrace: Py<PyAny>,
    monitoring: Py<PyAny>,
    breakpoint: Py<PyAny>,
    breakpointhook: Py<PyAny>,
    /// `PYTHONBREAKPOINT`, which names the debugger that `breakpoint()` starts.
    named: Py<PyAny>,
}

static FUNCTIONS: PyOnceLock<Functions> = PyOnceLock::new();

fn functions(py: Python<'_>) -> PyResult<&Functions> {
    FUNCTIONS.get_or_try_init(py, || {
        let sys = py.import("sys")?;
        Ok(Functions {
            gettrace: sys.getattr("gettrace")?.unbind(),
            settrace: sys.getattr("settrace")?.unbind(),
            monitoring: sys.getattr("monitoring")?.unbind(),
            breakpoint: py.import("builtins")?.getattr("breakpoint")?.unbind(),
            breakpointhook: sys.getattr("__breakpointhook__")?.unbind(),
            named: named(py)?.unbind(),
        })
    })
}

fn named(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
    py.import("os")?
        .getattr("environ")?
        .call_method1("get", ("PYTHONBREAKPOINT",))
}

/// What a debugger set: the function of `sys.settrace` on this thread, and the
/// events of its tool for the process.
#[derive(Default)]
struct Watching {
    tracer: Option<Py<PyAny>>,
    events: u32,
}

impl Watching {
    /// Takes both off, and keeps what they were.
    fn take(&mut self, py: Python<'_>) -> PyResult<()> {
        let functions = functions(py)?;
        let tracer = functions.gettrace.call0(py)?;
        if !tracer.is_none(py) {
            functions.settrace.call1(py, (py.None(),))?;
            self.tracer = Some(tracer);
        }
        let monitoring = functions.monitoring.bind(py);
        if !monitoring.call_method1("get_tool", (DEBUGGER,))?.is_none() {
            let events: u32 = monitoring
                .call_method1("get_events", (DEBUGGER,))?
                .extract()?;
            if events != 0 {
                monitoring.call_method1("set_events", (DEBUGGER, 0))?;
                self.events = events;
            }
        }
        Ok(())
    }

    /// Puts back what `take` kept.
    fn put(self, py: Python<'_>) -> PyResult<()> {
        let functions = functions(py)?;
        if self.events != 0 {
            functions
                .monitoring
                .call_method1(py, "set_events", (DEBUGGER, self.events))?;
        }
        if let Some(tracer) = self.tracer {
            functions.settrace.call1(py, (tracer,))?;
        }
        Ok(())
    }
}

thread_local! {
    /// What is off now on this thread.
    static OFF: RefCell<Watching> = RefCell::default();
    /// Whether [`tester`] runs the tester's code now on this thread, and that code
    /// is not inside a call into purba.
    static TESTER: Cell<bool> = const { Cell::new(false) };
}

fn turn_off(py: Python<'_>) {
    let mut watching = OFF.take();
    // A Python that refuses a call keeps the debugger on, as with no purba.
    drop(watching.take(py));
    OFF.set(watching);
}

fn turn_on(py: Python<'_>) {
    drop(OFF.take().put(py));
}

/// Keeps the debugger off while it lives, for a call from the tester's code
/// into purba.
#[must_use]
pub struct DebuggerOff<'py> {
    py: Python<'py>,
    tester: bool,
}

impl<'py> DebuggerOff<'py> {
    pub fn new(py: Python<'py>) -> Self {
        turn_off(py);
        Self {
            py,
            tester: TESTER.replace(false),
        }
    }
}

impl Drop for DebuggerOff<'_> {
    fn drop(&mut self) {
        TESTER.set(self.tester);
        turn_on(self.py);
    }
}

/// The inverse of [`DebuggerOff`], for a call from purba into the tester's code.
struct DebuggerOn<'py> {
    py: Python<'py>,
    tester: bool,
}

impl Drop for DebuggerOn<'_> {
    fn drop(&mut self) {
        turn_off(self.py);
        TESTER.set(self.tester);
    }
}

/// Calls `code`, which runs the tester's code, with the debugger on.
pub fn tester<R>(py: Python<'_>, code: impl FnOnce() -> R) -> R {
    // The first call keeps Python's own functions before the tester's code runs.
    drop(functions(py));
    turn_on(py);
    let _on = DebuggerOn {
        py,
        tester: TESTER.replace(true),
    };
    code()
}

/// Turns the debugger on as the tester's code starts on a loop. It stays on while that code
/// waits, for each other task, until [`leaves`].
pub fn enters(py: Python<'_>) {
    drop(functions(py));
    turn_on(py);
    TESTER.set(true);
}

/// Turns the debugger off as the code of [`enters`] returned.
pub fn leaves(py: Python<'_>) {
    turn_off(py);
    TESTER.set(false);
}

/// Whether the tester's code runs now on this thread, and is in no call into purba.
#[must_use]
pub fn runs_tester() -> bool {
    TESTER.get()
}

/// Forgets the debugger, which is off now, and makes `breakpoint()` do nothing
/// for the rest of this process. A tracer that is no debugger stays, because an
/// expectation can read it.
pub fn no_debugger(py: Python<'_>) {
    let mut watching = OFF.take();
    watching.events = 0;
    watching.tracer = watching
        .tracer
        .filter(|tracer| !is_debugger(py, tracer).unwrap_or(false));
    OFF.set(watching);
    drop(forget(py));
    drop(quiet(py));
}

/// Whether a debugger watches this process now.
#[must_use]
pub fn debugged(py: Python<'_>) -> bool {
    watched(py, |tool| Ok(!tool.is_none())).unwrap_or(false)
}

/// Whether a debugger built on `bdb` watches this process now, as `pdb` is. Such a debugger
/// reads its commands from the terminal or from stdin:
/// <https://github.com/python/cpython/blob/v3.14.0/Lib/bdb.py#L42>
#[must_use]
pub fn prompts(py: Python<'_>) -> bool {
    watched(py, |tool| tool.eq("bdbtracer")).unwrap_or(false)
}

/// Whether `is_one` holds for the name of the tool of a debugger, or `None`, or whether a
/// debugger watches through `sys.settrace`.
fn watched(
    py: Python<'_>,
    is_one: impl FnOnce(&Bound<'_, PyAny>) -> PyResult<bool>,
) -> PyResult<bool> {
    let functions = functions(py)?;
    let now = functions.gettrace.call0(py)?;
    let off = OFF.with_borrow(|off| off.tracer.as_ref().map(|tracer| tracer.clone_ref(py)));
    let monitoring = functions.monitoring.bind(py);
    Ok(is_one(&monitoring.call_method1("get_tool", (DEBUGGER,))?)?
        || is_debugger(py, &now).unwrap_or(false)
        || off.is_some_and(|tracer| is_debugger(py, &tracer).unwrap_or(false)))
}

/// Whether `tracer` is a method of a `bdb.Bdb`, as the one of `pdb` is.
fn is_debugger(py: Python<'_>, tracer: &Py<PyAny>) -> PyResult<bool> {
    let modules = py.import("sys")?.getattr("modules")?;
    let Ok(bdb) = modules.get_item("bdb") else {
        return Ok(false);
    };
    tracer
        .bind(py)
        .getattr("__self__")?
        .is_instance(&bdb.getattr("Bdb")?)
}

/// Takes each callback off the tool of the debugger, because `pdb` also asks
/// for events of one code object at a time, which `set_events` leaves on.
fn forget(py: Python<'_>) -> PyResult<()> {
    let monitoring = functions(py)?.monitoring.bind(py);
    let events = monitoring.getattr("events")?.getattr("__dict__")?;
    for event in events.call_method0("values")?.try_iter()? {
        // `register_callback` refuses a value that is no event.
        drop(monitoring.call_method1("register_callback", (DEBUGGER, event?, py.None())));
    }
    Ok(())
}

/// Puts [`skip`] in the place of Python's own `breakpoint`. An expectation can
/// read `sys.breakpointhook` and the environment, so both stay.
fn quiet(py: Python<'_>) -> PyResult<()> {
    let builtins = py.import("builtins")?;
    if builtins
        .getattr("breakpoint")?
        .is(&functions(py)?.breakpoint)
    {
        builtins.setattr("breakpoint", wrap_pyfunction!(skip, py)?)?;
    }
    Ok(())
}

/// Does nothing, unless the test set a hook in `sys.breakpointhook`, or named
/// one in `PYTHONBREAKPOINT`.
#[pyfunction]
#[pyo3(signature = (*args, **kwargs))]
fn skip(args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Py<PyAny>> {
    let py = args.py();
    let functions = functions(py)?;
    let hook = py.import("sys")?.getattr("breakpointhook")?;
    let named = named(py)?;
    if hook.is(&functions.breakpointhook) && (!named.is_truthy()? || named.eq(&functions.named)?) {
        return Ok(py.None());
    }
    functions.breakpoint.call(py, args, kwargs)
}
