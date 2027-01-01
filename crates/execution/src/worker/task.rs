//! The loop of an async case, and the one task that makes each call of it.
//!
//! The decision, in `docs/decisions`: purba runs an async case on a loop of its own, in one
//! task from its first input to its last undo.

use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use purba_kit::{DebuggerOff, Next};
use pyo3::exceptions::{PyKeyboardInterrupt, PyValueError};
use pyo3::panic::PanicException;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyAnyMethods, PyBytes, PyBytesMethods, PyDict, PyModule, PyTuple};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, intern};

use crate::process;
use crate::watch::Tasks;

/// What the task calls.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Calls {
    /// A fixture, or a method of a stock that builds an input.
    Input,
    Test,
    /// A method of a stock that undoes one. It runs after a stop too.
    Undo,
}

/// One call, and the future of the loop that ends once the call does.
struct Step {
    function: Py<PyAny>,
    args: Py<PyTuple>,
    kwargs: Option<Py<PyDict>>,
    calls: Calls,
    done: Py<PyAny>,
}

/// The loop of the case and its task.
struct Open {
    /// The process that opened the loop.
    pid: libc::pid_t,
    runner: Py<PyAny>,
    events: Py<PyAny>,
    /// A queue of the loop, which wakes the task for a step.
    wakes: Py<PyAny>,
    task: Mutex<Option<Py<PyAny>>>,
    step: Mutex<Option<Step>>,
    /// What the last step gave.
    gave: Mutex<Option<PyResult<Py<PyAny>>>>,
    /// Whether the tester's code runs in the task, so that a raise reaches it.
    calling: AtomicBool,
    /// Whether an interrupt or the time limit stopped the case.
    stopped: AtomicBool,
    tasks: Arc<Tasks>,
}

static OPEN: Mutex<Option<Arc<Open>>> = Mutex::new(None);

/// What [`raised_late`] says.
static LATE: AtomicBool = AtomicBool::new(false);

/// The functions of `task.py`, and what purba takes from `asyncio`, `inspect` and `types`.
struct Functions {
    asyncio: Py<PyModule>,
    is_async: Py<PyAny>,
    coroutine: Py<PyAny>,
    stack: Py<PyAny>,
    named: Py<PyAny>,
}

static FUNCTIONS: PyOnceLock<Functions> = PyOnceLock::new();

/// Imports `asyncio` and compiles `task.py`, which a zygote does once, before it forks its
/// cases.
///
/// # Errors
///
/// Python could not import `asyncio`.
pub fn prepare(py: Python<'_>) -> PyResult<()> {
    functions(py).map(drop)
}

fn functions(py: Python<'_>) -> PyResult<&Functions> {
    FUNCTIONS.get_or_try_init(py, || {
        let builtins = py.import("builtins")?;
        // A file in angle brackets, which no row and no frame of a line names.
        let code =
            builtins.call_method1("compile", (include_str!("task.py"), "<purba>", "exec"))?;
        let names = PyDict::new(py);
        builtins.call_method1("exec", (code, &names))?;
        let names = names.as_any();
        Ok(Functions {
            asyncio: py.import("asyncio")?.unbind(),
            is_async: py
                .import("inspect")?
                .getattr("iscoroutinefunction")?
                .unbind(),
            coroutine: py.import("types")?.getattr("CoroutineType")?.unbind(),
            stack: names.get_item("stack")?.unbind(),
            named: names.get_item("named")?.unbind(),
        })
    })
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The loop of the case, if its first call opened it.
fn open() -> Option<Arc<Open>> {
    held(&OPEN).clone()
}

impl Open {
    /// Opens the loop and starts its task.
    fn new(py: Python<'_>) -> PyResult<Arc<Self>> {
        let asyncio = functions(py)?.asyncio.bind(py);
        let runner = asyncio.call_method0("Runner")?;
        let events = runner.call_method0("get_loop")?;
        let open = Arc::new(Self {
            pid: process::pid(),
            wakes: asyncio.call_method0("Queue")?.unbind(),
            task: Mutex::new(None),
            step: Mutex::new(None),
            gave: Mutex::new(None),
            calling: AtomicBool::new(false),
            stopped: AtomicBool::new(false),
            tasks: Tasks::of(asyncio, &events)?,
            runner: runner.unbind(),
            events: events.clone().unbind(),
        });
        let takes = purba_kit::awaits(py, open.takes(py)?)?;
        let task = events.call_method1("create_task", (takes,))?;
        *held(&open.task) = Some(task.unbind());
        Ok(open)
    }

    fn task<'py>(&self, py: Python<'py>) -> Bound<'py, PyAny> {
        let task = held(&self.task).as_ref().map(|task| task.clone_ref(py));
        task.expect("a loop that opened has its task")
            .into_bound(py)
    }

    /// What the task awaits between two steps, and then the step.
    fn takes(self: &Arc<Self>, py: Python<'_>) -> PyResult<Next> {
        let open = Arc::clone(self);
        let wakes = self.wakes.call_method0(py, intern!(py, "get"))?;
        let then = move |py: Python<'_>, woken: PyResult<Py<PyAny>>| {
            match woken {
                // A stop between two steps has nothing to cancel.
                Err(err) if purba_kit::is_cancel(py, &err) => {
                    open.uncancel(py)?;
                    return open.takes(py);
                }
                // The loop runs no more in a process that the test forked.
                woken => woken?,
            };
            let step = held(&open.step).take();
            step.map_or_else(|| Ok(Next::Gives(py.None())), |step| open.calls(py, step))
        };
        Ok(Next::Awaits(wakes, Box::new(then)))
    }

    /// Makes the call of `step`, awaits what an async one gives, and waits for the next.
    fn calls(self: &Arc<Self>, py: Python<'_>, step: Step) -> PyResult<Next> {
        let functions = functions(py)?;
        let function = step.function.bind(py);
        let is_async = functions.is_async.call1(py, (function,))?.is_truthy(py)?;
        self.calling.store(true, SeqCst);
        let token = match step.calls {
            Calls::Test => Some(self.tasks.calls_test(py)?),
            _ => None,
        };
        purba_kit::enters(py);
        let gave = purba_kit::caught(|| {
            if step.calls != Calls::Undo && self.stopped.load(SeqCst) {
                return Err(PyKeyboardInterrupt::new_err(()));
            }
            let kwargs = step.kwargs.as_ref().map(|kwargs| kwargs.bind(py));
            function.call(step.args.bind(py), kwargs)
        });
        let awaits = gave.as_ref().is_ok_and(|gave| {
            let coroutine = || {
                gave.is_instance(functions.coroutine.bind(py))
                    .unwrap_or(false)
            };
            // A wrapper of the test that is no `async def` can give the coroutine of one.
            (is_async || step.calls == Calls::Test && coroutine())
                && gave.hasattr(intern!(py, "__await__")).unwrap_or(false)
        });
        let gave = gave.map(Bound::unbind);
        match gave {
            Ok(coroutine) if awaits => {
                let open = Arc::clone(self);
                let done = step.done;
                let then = move |py: Python<'_>, gave: PyResult<Py<PyAny>>| {
                    open.ends(py, &done, gave, token.as_ref())?;
                    open.takes(py)
                };
                Ok(Next::Awaits(coroutine, Box::new(then)))
            }
            gave => {
                self.ends(py, &step.done, gave, token.as_ref())?;
                self.takes(py)
            }
        }
    }

    /// Keeps what a step `gave`, and ends its future `done`. After the test, `token` is what
    /// [`Tasks::calls_test`] gave.
    fn ends(
        &self,
        py: Python<'_>,
        done: &Py<PyAny>,
        gave: PyResult<Py<PyAny>>,
        token: Option<&Py<PyAny>>,
    ) -> PyResult<()> {
        purba_kit::leaves(py);
        self.calling.store(false, SeqCst);
        if let Some(token) = token {
            self.tasks.returned(py, token)?;
        }
        self.uncancel(py)?;
        *held(&self.gave) = Some(gave);
        done.call_method1(py, intern!(py, "set_result"), (py.None(),))?;
        Ok(())
    }

    /// Takes each cancel of the task back.
    fn uncancel(&self, py: Python<'_>) -> PyResult<()> {
        while self
            .task(py)
            .call_method0(intern!(py, "uncancel"))?
            .is_truthy()?
        {}
        Ok(())
    }

    /// Runs the loop until the call of `function` ends, and gives what it gave.
    fn run<'py>(
        &self,
        function: &Bound<'py, PyAny>,
        args: &Bound<'py, PyTuple>,
        kwargs: Option<&Bound<'py, PyDict>>,
        calls: Calls,
    ) -> PyResult<Bound<'py, PyAny>> {
        let py = function.py();
        if calls == Calls::Undo {
            self.stopped.store(false, SeqCst);
        }
        let events = self.events.bind(py);
        let done = events.call_method0("create_future")?;
        *held(&self.step) = Some(Step {
            function: function.clone().unbind(),
            args: args.clone().unbind(),
            kwargs: kwargs.map(|kwargs| kwargs.clone().unbind()),
            calls,
            done: done.clone().unbind(),
        });
        self.wakes.call_method1(py, "put_nowait", (py.None(),))?;
        let mut escaped = None;
        while !done.call_method0("done")?.is_truthy()? {
            if let Err(err) = events.call_method1("run_until_complete", (&done,)) {
                // On macOS, Python closes the kqueue of the loop in a process that the step
                // forked, so the loop runs no more. CPython 3.12.0 leaves it open, and broken:
                // <https://github.com/python/cpython/blob/v3.13.1/Modules/selectmodule.c#L1969>
                let closed = self.pid != process::pid()
                    && (err.is_instance_of::<PyValueError>(py)
                        || err
                            .value(py)
                            .getattr("errno")
                            .is_ok_and(|errno| errno.eq(libc::EBADF).unwrap_or(false)));
                if closed {
                    let gave = held(&self.gave).take().unwrap_or(Err(err));
                    return gave.map(|gave| gave.into_bound(py));
                }
                if self.tasks.brought(py, &err) {
                    continue;
                }
                // Another task or a callback raised `SystemExit` or `KeyboardInterrupt`, or stopped
                // the loop.
                escaped.get_or_insert(err);
                self.task(py).call_method0("cancel")?;
            }
        }
        if calls == Calls::Test {
            let raised = self.tasks.waits(py)?;
            if escaped.is_none() && matches!(&*held(&self.gave), Some(Ok(_))) {
                LATE.store(raised.is_some(), SeqCst);
                escaped = raised;
            }
        }
        if let Some(err) = &escaped {
            self.tasks.escapes(py, err);
        }
        self.tasks.tells(py)?;
        let gave = held(&self.gave).take();
        if let Some(escaped) = escaped {
            return Err(escaped);
        }
        gave.expect("a step that ended gave something")
            .map(|gave| gave.into_bound(py))
            .map_err(|err| self.raised(py, err))
    }

    /// The raise that a step ended with, `err`, as the case shows it.
    fn raised(&self, py: Python<'_>, err: PyErr) -> PyErr {
        if err.is_instance_of::<PanicException>(py) {
            std::panic::resume_unwind(Box::new(err.value(py).to_string()));
        }
        if self.stopped.load(SeqCst) && purba_kit::is_cancel(py, &err) {
            return PyKeyboardInterrupt::new_err(());
        }
        let named = functions(py).and_then(|functions| functions.named.call1(py, (err.value(py),)));
        match named {
            Ok(named) if !named.is_none(py) => PyErr::from_value(named.into_bound(py)),
            _ => err,
        }
    }

    /// The task that runs now, or `None` between two callbacks of the loop.
    fn current<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        let asyncio = functions(py)?.asyncio.bind(py);
        let current = asyncio.call_method1("current_task", (&self.events,))?;
        Ok((!current.is_none()).then_some(current))
    }

    /// Ends the task and closes the loop.
    fn close(self: Arc<Self>, py: Python<'_>) -> PyResult<()> {
        self.wakes.call_method1(py, "put_nowait", (py.None(),))?;
        let own = self.task(py);
        drop(self.tasks.runs(&own, false)?);
        if !self.tasks.ends(py, &own)? {
            // Python logs a loop and a task that it drops, so both stay until the exit.
            std::mem::forget(self);
            return Ok(());
        }
        self.runner.call_method0(py, "close").map(drop)
    }
}

/// Calls `function` in the task of the case, which awaits what an async one gives. The first
/// call of a process opens the loop.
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
    let case = match open() {
        Some(case) if case.pid == process::pid() => case,
        left => {
            // The loop runs no more in a process that an input forked, which goes on with a
            // loop of its own. Python logs a loop and a task that it drops.
            std::mem::forget(left);
            let opened = Open::new(function.py())?;
            *held(&OPEN) = Some(Arc::clone(&opened));
            opened
        }
    };
    case.run(function, args, kwargs, calls)
}

/// Whether `frame` runs in a callback of the loop, and not in the loop's own call of it, where
/// a raise would lose the callback.
///
/// shortcut: a loop that is not of `asyncio` shows no such call, so a callback that holds it
/// gets no raise; look for its own frames once a tester meets one.
fn in_callback(frame: &Bound<'_, PyAny>) -> PyResult<bool> {
    let mut at = frame.clone();
    while !at.is_none() {
        at = at.getattr("f_back")?;
        if !at.is_none()
            && at
                .getattr("f_code")?
                .getattr("co_qualname")?
                .eq("Handle._run")?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Stops the call of the task that runs now, for a signal handler. `held` is the frame that
/// the signal stopped, when the handler can raise in what holds the loop. `None` when no loop
/// is open, and else whether the handler must raise.
///
/// # Errors
///
/// The loop refused the cancel.
pub fn stop(py: Python<'_>, held: Option<&Bound<'_, PyAny>>) -> PyResult<Option<bool>> {
    let Some(case) = open() else {
        return Ok(None);
    };
    let _off = DebuggerOff::new(py);
    case.stopped.store(true, SeqCst);
    let task = case.task(py);
    let raises = match held {
        None => false,
        Some(frame) => match case.current(py)? {
            Some(holds) if holds.is(&task) && case.calling.load(SeqCst) => return Ok(Some(true)),
            Some(holds) => !holds.is(&task),
            None => in_callback(frame)?,
        },
    };
    task.call_method0("cancel")?;
    // The loop can wait for a descriptor, and wakes for any call.
    let nothing = py.import("builtins")?.getattr("bool")?;
    case.events
        .call_method1(py, "call_soon_threadsafe", (nothing,))?;
    Ok(Some(raises))
}

/// Whether the raise that ended the call of the test came after the test returned, as purba waited
/// for its tasks.
pub fn raised_late() -> bool {
    LATE.load(SeqCst)
}

/// Lets go of what no task of the test awaits, once the test let go of its tasks.
pub fn lets_go(py: Python<'_>) {
    if let Some(open) = open() {
        open.tasks.lets_go(py);
    }
}

/// Adds the stack of the task to the one that `faulthandler` wrote, when the loop waits. `held`
/// is the frame that the signal stopped.
///
/// # Errors
///
/// Python could not read the stack.
pub fn show(py: Python<'_>, held: &Bound<'_, PyAny>) -> PyResult<()> {
    let Some(case) = open() else {
        return Ok(());
    };
    let _off = DebuggerOff::new(py);
    if case.current(py)?.is_some() || in_callback(held)? {
        return Ok(());
    }
    let coroutine = case.task(py).call_method0("get_coro")?;
    let stack = functions(py)?.stack.call1(py, (coroutine,))?;
    let stack = stack.bind(py).cast::<PyBytes>()?.as_bytes();
    // SAFETY: `write` reads `stack.len()` bytes of `stack`, and may refuse them.
    unsafe { libc::write(process::stacks(), stack.as_ptr().cast(), stack.len()) };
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
    let open = held(&OPEN).take();
    match open {
        Some(open) if open.pid == process::pid() => open.close(py),
        _ => Ok(()),
    }
}
