//! The tasks that an async case leaves on its loop: one that is still pending, and one that
//! raised what nothing read. Each is a line beside the outcome.
//!
//! The decision, in `docs/decisions`: purba cancels and names each task that an async case
//! leaves, and the case keeps its outcome.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use purba_kit::DebuggerOff;
use pyo3::exceptions::{PyKeyboardInterrupt, PySystemExit};
use pyo3::types::{
    PyAnyMethods, PyCFunction, PyDict, PyDictMethods, PyTuple, PyTupleMethods, PyType,
    PyTypeMethods, PyWeakrefMethods, PyWeakrefReference,
};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, intern};

use super::warning;
use crate::facts::{Line, Step};
use crate::whence::{self, Frames};

/// The longest wait for the tasks that a check found pending, in seconds.
const WAIT: f64 = 0.1;

/// How far from a frame of a task [`Tasks::unawaited`] looks: at an object that the frame holds,
/// its queue, the list of that queue, a pair in there, and what the pair holds.
const FAR: usize = 5;

/// At how many objects [`Tasks::unawaited`] looks for one task.
const MOST: usize = 10_000;

/// The start of the type name of each object that a task can wait in.
const WAITS: [&str; 3] = ["coroutine", "generator", "async_generator"];

/// A task that the case started on its loop.
struct Started {
    /// How many tasks started before it.
    nth: usize,
    task: Py<PyWeakrefReference>,
    /// The name of its coroutine, which a task that ran to its end as it started lets go of.
    name: String,
    frames: Frames,
    /// Whether the code of the test started it, or a task or a callback of that code.
    by_test: bool,
}

impl Started {
    /// Whether `task` is this one. One that no call of the loop started can have the address of
    /// a dead one. `None` when this one is dead.
    fn is(&self, task: &Bound<'_, PyAny>) -> Option<bool> {
        Some(self.task.bind(task.py()).upgrade()?.is(task))
    }
}

/// A task that a check found pending.
struct Left {
    task: Py<PyAny>,
    /// Whether the case, or the cancel of an earlier task of this check, cancelled it before its
    /// turn.
    asked: bool,
    when: &'static str,
}

/// What nothing awaited as purba cancelled `task`, which held it.
struct Unawaited {
    task: Py<PyAny>,
    held: Vec<Py<PyAny>>,
}

/// What a line says of a raise. It holds no exception, whose frames hold what the code held: a
/// coroutine that the code forgot to await must go while purba still takes each warning.
struct Raise {
    told: String,
    frames: Frames,
}

/// What a line says of a task.
struct Found {
    name: String,
    frames: Frames,
    /// When the check met it, and whether it ended. `None` when the line says only what it raised.
    left: Option<(&'static str, bool)>,
    raised: Option<Raise>,
    /// Whether the outcome of the case, or the line of an undo, names what it raised.
    shown: bool,
}

/// What the checks found in this process.
static FOUND: Mutex<Vec<Found>> = Mutex::new(Vec::new());

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The tasks of the loop of one case.
pub struct Tasks {
    asyncio: Py<PyAny>,
    events: Py<PyAny>,
    /// Set in the context of the test, which each task that its code starts copies.
    of_test: Py<PyAny>,
    /// How many frames run under the loop.
    below: usize,
    /// Each task that started, by its address. A later task at the address of a dead one takes
    /// its place.
    started: Mutex<HashMap<usize, Started>>,
    count: AtomicUsize,
    left: Mutex<Vec<Left>>,
    /// Each task that the cancels of a check reached, and that nothing had cancelled before.
    reached: Mutex<Vec<Py<PyAny>>>,
    /// Each task that outlived its cancel, and purba's own wait for them where the loop broke.
    outlived: Mutex<Vec<Py<PyAny>>>,
    unawaited: Mutex<Vec<Unawaited>>,
    /// Each raise that ended the call of a step, and that the line of that step names.
    escaped: Mutex<Vec<Py<PyAny>>>,
}

impl Tasks {
    /// The tasks that start on the loop `events` from now on. It takes the place of two methods
    /// of that one loop, so a test can set a task factory and an exception handler of its own.
    ///
    /// # Errors
    ///
    /// The loop lets nobody replace a method.
    pub fn of(asyncio: &Bound<'_, PyAny>, events: &Bound<'_, PyAny>) -> PyResult<Arc<Self>> {
        let py = events.py();
        let of_test = py
            .import("contextvars")?
            .getattr("ContextVar")?
            .call1(("purba",))?;
        let tasks = Arc::new(Self {
            asyncio: asyncio.clone().unbind(),
            events: events.clone().unbind(),
            of_test: of_test.unbind(),
            below: frames(py).len(),
            started: Mutex::default(),
            count: AtomicUsize::new(0),
            left: Mutex::default(),
            reached: Mutex::default(),
            outlived: Mutex::default(),
            unawaited: Mutex::default(),
            escaped: Mutex::default(),
        });
        let (own, creates) = (Arc::clone(&tasks), events.getattr("create_task")?.unbind());
        let create = move |args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>| {
            let task = creates.bind(args.py()).call(args, kwargs)?;
            own.keep(&task, args, kwargs);
            Ok::<_, PyErr>(task.unbind())
        };
        let create = PyCFunction::new_closure(py, None, None, create)?;
        events.setattr("create_task", create)?;
        let own = Arc::clone(&tasks);
        let handles = events.getattr("call_exception_handler")?.unbind();
        let handle = move |args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>| {
            if let Ok(context) = args.get_item(0) {
                drop(own.hears(&context));
            }
            handles
                .bind(args.py())
                .call(args, kwargs)
                .map(Bound::unbind)
        };
        let handle = PyCFunction::new_closure(py, None, None, handle)?;
        events.setattr("call_exception_handler", handle)?;
        Ok(tasks)
    }

    /// Keeps where `task` started, which the call of `create_task` with `args` and `kwargs` gave.
    fn keep(
        &self,
        task: &Bound<'_, PyAny>,
        args: &Bound<'_, PyTuple>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) {
        let py = task.py();
        // A factory of the test can give what no weak reference takes.
        let Ok(weak) = PyWeakrefReference::new(task) else {
            return;
        };
        let coroutine = args
            .get_item(0)
            .ok()
            .or_else(|| kwargs?.get_item("coro").ok()?);
        let mut frames = frames(py);
        frames.drain(..self.below.min(frames.len()));
        let by_test = self
            .of_test
            .call_method1(py, intern!(py, "get"), (false,))
            .and_then(|own| own.is_truthy(py))
            .unwrap_or_default();
        let started = Started {
            nth: self.count.fetch_add(1, SeqCst),
            task: weak.unbind(),
            name: named(coroutine.as_ref()),
            frames,
            by_test,
        };
        let dead = held(&self.started).insert(task.as_ptr() as usize, started);
        drop(dead);
    }

    /// Hears what the loop tells its exception handler, and keeps the raise of a task that it
    /// names. A handler of the test's own reads it.
    fn hears(&self, context: &Bound<'_, PyAny>) -> PyResult<()> {
        let py = context.py();
        let _off = purba_kit::runs_tester().then(|| DebuggerOff::new(py));
        let task = context.call_method1("get", ("future",))?;
        let raised = context.call_method1("get", ("exception",))?;
        let kind = self.asyncio.bind(py).getattr("Task")?;
        let own = self.events.bind(py).call_method0("get_exception_handler")?;
        if !raised.is_none() && task.is_instance(&kind)? && own.is_none() {
            self.finds(&task, None, Some(raised));
        }
        Ok(())
    }

    fn finds(
        &self,
        task: &Bound<'_, PyAny>,
        left: Option<(&'static str, bool)>,
        raised: Option<Bound<'_, PyAny>>,
    ) {
        let shown = raised.as_ref().is_some_and(|raised| {
            let escaped = held(&self.escaped);
            escaped.iter().any(|escaped| escaped.is(raised))
        });
        let started = held(&self.started).remove(&(task.as_ptr() as usize));
        // Python can clear the weak reference to a task before the loop tells of its raise.
        let started = started.filter(|started| started.is(task).unwrap_or_else(|| left.is_none()));
        let (name, frames) = started.map_or_else(
            || {
                let coroutine = task.call_method0("get_coro").ok();
                (named(coroutine.as_ref()), Vec::new())
            },
            |started| (started.name, started.frames),
        );
        // Python can drop another task as it gives the text, and that comes back here.
        let raised = raised.map(|raised| Raise::of(task.py(), &PyErr::from_value(raised)));
        held(&FOUND).push(Found {
            name,
            frames,
            left,
            raised,
            shown,
        });
    }

    /// Says that the code of the test runs next in this task. Gives what [`Tasks::returned`]
    /// takes.
    ///
    /// # Errors
    ///
    /// Python could not set the variable of the context.
    pub fn calls_test(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        self.of_test.call_method1(py, "set", (true,))
    }

    /// Says that the test returned, and cancels each pending task that its code started and did
    /// not cancel, before any of them runs again.
    ///
    /// # Errors
    ///
    /// A task refused the cancel.
    pub fn returned(&self, py: Python<'_>, token: &Py<PyAny>) -> PyResult<()> {
        self.of_test.call_method1(py, "reset", (token,))?;
        let mut pending = self.alive(py, |started| started.by_test);
        pending.retain(is_pending);
        self.cancels(pending, "when the test returned")
    }

    /// Each task that lives and that `picks` takes, in the order of their start.
    fn alive<'py>(
        &self,
        py: Python<'py>,
        picks: impl Fn(&Started) -> bool,
    ) -> Vec<Bound<'py, PyAny>> {
        let started = held(&self.started);
        let mut tasks: Vec<_> = started
            .values()
            .filter(|started| picks(started))
            .filter_map(|started| Some((started.nth, started.task.bind(py).upgrade()?)))
            .collect();
        drop(started);
        tasks.sort_by_key(|(nth, _)| *nth);
        tasks.into_iter().map(|(_, task)| task).collect()
    }

    /// Each coroutine, and each step of an async generator such as the one of `anext(rows)`, that
    /// `task` holds and that nothing awaited yet. Python warns of one that goes so. The test did
    /// not forget it where purba's cancel stops what was to await it, so purba holds each until
    /// the task ends. `known` says how far from a task each object was that this looked at.
    ///
    /// shortcut: looks at the nearest objects alone, [`MOST`] for a task; raise it once a tester
    /// gets the warning of a coroutine that a large task holds.
    fn unawaited(
        &self,
        task: &Bound<'_, PyAny>,
        known: &mut HashMap<usize, usize>,
    ) -> PyResult<Vec<Py<PyAny>>> {
        let py = task.py();
        let referents = py.import("gc")?.getattr("get_referents")?;
        let says = |one: &Bound<'_, PyAny>, name: &str| {
            one.getattr(name)
                .is_ok_and(|one| one.is_truthy().unwrap_or_default())
        };
        let mut found = Vec::new();
        // What a factory of the test gave can have no coroutine.
        let coroutine = task.call_method0("get_coro").into_iter();
        let mut next: VecDeque<_> = coroutine.map(|one| (one, 0)).collect();
        for _ in 0..MOST {
            let Some((one, far)) = next.pop_front() else {
                break;
            };
            let (at, of) = (one.as_ptr() as usize, kind(&one));
            // A function leads to each global of its module too, and a class to each of its bases.
            if of == "function" {
                next.extend(one.getattr("__closure__").map(|held| (held, far + 1)));
                continue;
            }
            let skips = ["builtin_function_or_method", "module"].contains(&of.as_str())
                || one.is_instance_of::<PyType>()
                || one.is(&self.events);
            if skips || known.get(&at).is_some_and(|known| *known <= far) {
                continue;
            }
            let seen = known.insert(at, far).is_some();
            let is_step = of.starts_with("async_generator_a");
            let holds: Vec<_> = if far < FAR || is_step {
                let all = referents.call1((&one,))?;
                // The walk ends before it reaches more. A step holds at most two objects.
                let room = MOST.saturating_sub(next.len()).max(2);
                all.try_iter()?.take(room).collect::<PyResult<_>>()?
            } else {
                Vec::new()
            };
            // A step that something awaits runs its generator.
            let runs = |one| kind(one) == "async_generator" && says(one, "ag_running");
            let is_new = is_step && !holds.iter().any(runs)
                || of == "coroutine"
                    && says(&one, "cr_frame")
                    && !says(&one, "cr_running")
                    && !says(&one, "cr_suspended");
            if far < FAR {
                next.extend(holds.into_iter().map(|held| {
                    // A frame that waits holds the next one.
                    let waits = far == 0 && WAITS.iter().any(|name| kind(&held).starts_with(name));
                    (held, if waits { 0 } else { far + 1 })
                }));
            }
            if is_new && !seen {
                found.push(one.unbind());
            }
        }
        Ok(found)
    }

    /// Each task of the loop that did not end.
    fn pending<'py>(&self, py: Python<'py>) -> PyResult<Vec<Bound<'py, PyAny>>> {
        let asyncio = self.asyncio.bind(py);
        let all = asyncio.call_method1("all_tasks", (&self.events,))?;
        all.try_iter()?.collect()
    }

    fn cancels(&self, tasks: Vec<Bound<'_, PyAny>>, when: &'static str) -> PyResult<()> {
        let Some(first) = tasks.first() else {
            return Ok(());
        };
        let is_asked = |task: &Bound<'_, PyAny>| task.call_method0("cancelling")?.is_truthy();
        let mut calm = self.pending(first.py())?;
        calm.retain(|task| is_asked(task).is_ok_and(|asked| !asked));
        let mut known = HashMap::new();
        // The cancel of a task cancels what it waits on too, such as a task of a stock.
        for task in &tasks {
            if !is_asked(task)? {
                let unawaited = Unawaited {
                    held: self.unawaited(task, &mut known)?,
                    task: task.clone().unbind(),
                };
                held(&self.unawaited).push(unawaited);
            }
        }
        for task in tasks {
            let asked = is_asked(&task)?;
            if !asked {
                task.call_method0("cancel")?;
            }
            held(&self.left).push(Left {
                task: task.unbind(),
                asked,
                when,
            });
        }
        calm.retain(|task| is_asked(task).unwrap_or_default());
        held(&self.reached).extend(calm.into_iter().map(Bound::unbind));
        Ok(())
    }

    /// Waits for each task that a check found pending. Gives what [`Tasks::runs`] gives.
    ///
    /// # Errors
    ///
    /// `asyncio` could not wait.
    pub fn waits(&self, py: Python<'_>) -> PyResult<Option<PyErr>> {
        let left = held(&self.left);
        let tasks: Vec<_> = left.iter().map(|left| left.task.clone_ref(py)).collect();
        drop(left);
        if tasks.is_empty() {
            return Ok(None);
        }
        let asyncio = self.asyncio.bind(py);
        let limit = PyDict::new(py);
        limit.set_item("timeout", WAIT)?;
        let wait = asyncio.call_method("wait", (tasks,), Some(&limit))?;
        // A factory of the test makes no task of purba.
        let on = PyDict::new(py);
        on.set_item("loop", &self.events)?;
        let wait = asyncio.call_method("Task", (wait,), Some(&on))?;
        let escaped = self.timed(py, || self.runs(&wait, true))?;
        if is_pending(&wait) {
            held(&self.outlived).push(wait.unbind());
        }
        Ok(escaped)
    }

    /// Calls `runs` with a clock of the loop that goes on where the tester's code stopped
    /// `time.monotonic`.
    fn timed<T>(&self, py: Python<'_>, runs: impl FnOnce() -> PyResult<T>) -> PyResult<T> {
        let events = self.events.bind(py);
        let own = events.getattr("__dict__")?.call_method1("get", ("time",))?;
        let now = events.call_method0("time").and_then(|now| now.extract());
        let now: f64 = now.unwrap_or_default();
        let since = Instant::now();
        let time = move |_: &Bound<'_, PyTuple>, _: Option<&Bound<'_, PyDict>>| {
            now + since.elapsed().as_secs_f64()
        };
        let time = PyCFunction::new_closure(py, None, None, time)?;
        events.setattr("time", &time)?;
        let gave = runs();
        // A task can take its own clock back as it ends.
        let now = events.getattr("__dict__")?.call_method1("get", ("time",))?;
        if now.is(&time) {
            if own.is_none() {
                events.delattr("time")?;
            } else {
                events.setattr("time", own)?;
            }
        }
        gave
    }

    /// Runs the loop until `future` is done. A run can end before that: a task or a callback
    /// raises `SystemExit` or `KeyboardInterrupt`, or something stops the loop. The next run goes
    /// on. A loop that the test broke runs no callback, and then this gives up. Gives the first
    /// raise that no cancel of a check brought. A debugger sees the runs when `seen` says so.
    ///
    /// # Errors
    ///
    /// The loop takes no callback.
    pub fn runs(&self, future: &Bound<'_, PyAny>, seen: bool) -> PyResult<Option<PyErr>> {
        let py = future.py();
        let events = self.events.bind(py);
        let mut escaped = None;
        while is_pending(future) {
            let ran = events.call_method0("create_future")?;
            events.call_method1("call_soon", (ran.getattr("set_result")?, py.None()))?;
            let run = || events.call_method1("run_until_complete", (future,));
            let gave = if seen {
                purba_kit::tester(py, run)
            } else {
                run()
            };
            let Err(err) = gave else { break };
            if err.is_instance_of::<PySystemExit>(py)
                || err.is_instance_of::<PyKeyboardInterrupt>(py)
            {
                if !self.brought(py, &err) {
                    escaped.get_or_insert(err);
                }
            } else if is_pending(&ran) {
                break;
            }
        }
        Ok(escaped)
    }

    /// Whether a task raised `err` after a check cancelled that task, or cancelled a task that
    /// waited on it.
    pub fn brought(&self, py: Python<'_>, err: &PyErr) -> bool {
        let reached = held(&self.reached);
        let tasks: Vec<_> = reached.iter().map(|task| task.clone_ref(py)).collect();
        drop(reached);
        tasks.iter().any(|task| {
            let raised = raise(task.bind(py));
            raised.is_ok_and(|raised| raised.is_some_and(|raised| raised.is(err.value(py))))
        })
    }

    /// Keeps what the line of each task that a check found pending says, after the wait for it.
    ///
    /// # Errors
    ///
    /// A task did not tell how it ended.
    pub fn tells(&self, py: Python<'_>) -> PyResult<()> {
        let reached = std::mem::take(&mut *held(&self.reached));
        drop(reached);
        let left = std::mem::take(&mut *held(&self.left));
        for left in left {
            let task = left.task.into_bound(py);
            let ended = !is_pending(&task);
            let when = Some((left.when, ended));
            if !left.asked {
                self.finds(&task, when, raise(&task)?);
            } else if let Some(raised) = unread(&task)? {
                self.finds(&task, None, Some(raised));
            } else if !ended {
                self.finds(&task, when, None);
            }
            if !ended {
                held(&self.outlived).push(task.unbind());
            }
        }
        Ok(())
    }

    /// Checks the loop after the last undo: cancels each pending task that the case did not
    /// cancel, and waits for it. `own` is the task of the case, which no check takes. Then finds
    /// each task that raised, and that the tester's code still holds. Says whether each task
    /// ended.
    ///
    /// # Errors
    ///
    /// `asyncio` could not read its tasks, or could not wait.
    pub fn ends(&self, py: Python<'_>, own: &Bound<'_, PyAny>) -> PyResult<bool> {
        // A task that outlived the first check has its line.
        let outlived = std::mem::take(&mut *held(&self.outlived));
        let known: HashSet<_> = outlived.iter().map(Py::as_ptr).collect();
        let mut new = self.pending(py)?;
        new.retain(|task| !task.is(own) && !known.contains(&task.as_ptr()));
        // asyncio gives a set.
        new.sort_by_cached_key(|task| {
            let at = task.as_ptr() as usize;
            held(&self.started)
                .get(&at)
                .filter(|started| started.is(task).unwrap_or_default())
                .map_or(usize::MAX, |started| started.nth)
        });
        self.cancels(new, "at the end of the case")?;
        drop(self.waits(py)?);
        self.tells(py)?;
        // One that raised in the undo has its line, so Python must not tell the loop of it.
        for task in outlived {
            unread(task.bind(py))?;
        }
        for task in self.alive(py, |_| true) {
            if let Some(raised) = unread(&task)? {
                self.finds(&task, None, Some(raised));
            }
        }
        self.lets_go(py);
        Ok(self.pending(py)?.is_empty())
    }

    /// Says that the line of a step names `err`, which ended its call.
    pub fn escapes(&self, py: Python<'_>, err: &PyErr) {
        held(&self.escaped).push(err.value(py).clone().into_any().unbind());
    }

    /// Lets go of what each task that ended did not await. Nothing else must hold it by then, as
    /// the test does by a task that raised, whose traceback holds its frames.
    pub fn lets_go(&self, py: Python<'_>) {
        let all = std::mem::take(&mut *held(&self.unawaited)).into_iter();
        let (mut pending, ended): (Vec<_>, Vec<_>) =
            all.partition(|unawaited| is_pending(unawaited.task.bind(py)));
        // Two tasks can hold one coroutine, and the first look gave it to one of them alone.
        let gone = ended.iter().flat_map(|unawaited| &unawaited.held);
        let gone: HashSet<_> = gone.map(Py::as_ptr).collect();
        let mut known = HashMap::new();
        for unawaited in &mut pending {
            let holds = self.unawaited(unawaited.task.bind(py), &mut known);
            let mut holds = holds.unwrap_or_default();
            holds.retain(|one| gone.contains(&one.as_ptr()));
            unawaited.held.extend(holds);
        }
        *held(&self.unawaited) = pending;
        // The frames of one task can hold what another was to await, so each task goes first.
        let mut held = Vec::new();
        for unawaited in ended {
            // A cancelled task holds its frames until something reads its `CancelledError`.
            drop(unawaited.task.call_method0(py, "exception"));
            held.extend(unawaited.held);
        }
        warning::recorder(py).lets_go(held);
    }

    /// Says that the outcome names no raise, since the test had failed before it. Then the line of
    /// its task names it.
    pub fn failed() {
        for found in held(&FOUND).iter_mut() {
            found.shown = false;
        }
    }
}

fn frames(py: Python<'_>) -> Frames {
    let mut frames = Vec::new();
    let mut at = whence::running(py);
    while let Some(frame) = at.filter(|frame| !frame.is_none()) {
        let read = || -> PyResult<(Py<PyAny>, usize)> {
            let line = frame.getattr(intern!(py, "f_lineno"))?.extract()?;
            Ok((frame.getattr(intern!(py, "f_code"))?.unbind(), line))
        };
        frames.extend(read());
        at = frame.getattr(intern!(py, "f_back")).ok();
    }
    frames.reverse();
    frames
}

fn named(coroutine: Option<&Bound<'_, PyAny>>) -> String {
    coroutine
        .and_then(|coroutine| coroutine.getattr("__qualname__").ok()?.extract().ok())
        .unwrap_or_else(|| "an unnamed coroutine".to_owned())
}

fn kind(one: &Bound<'_, PyAny>) -> String {
    let name = one.get_type().name();
    name.map_or_else(|_| String::new(), |name| name.to_string())
}

fn is_pending(task: &Bound<'_, PyAny>) -> bool {
    task.call_method0("done")
        .and_then(|done| done.is_truthy())
        .is_ok_and(|done| !done)
}

/// What `task` raised, if it ended so.
fn raise<'py>(task: &Bound<'py, PyAny>) -> PyResult<Option<Bound<'py, PyAny>>> {
    if is_pending(task) || task.call_method0("cancelled")?.is_truthy()? {
        return Ok(None);
    }
    let raised = task.call_method0("exception")?;
    Ok((!raised.is_none()).then_some(raised))
}

/// What `task` raised, when nothing read it. This reads it, so Python does not tell the loop.
/// No public name says whether any code read it:
/// <https://github.com/python/cpython/blob/v3.14.4/Lib/asyncio/futures.py#L112-L119>
fn unread<'py>(task: &Bound<'py, PyAny>) -> PyResult<Option<Bound<'py, PyAny>>> {
    let unread = task
        .getattr("_log_traceback")
        .is_ok_and(|unread| unread.is_truthy().unwrap_or_default());
    unread.then(|| task.call_method0("exception")).transpose()
}

/// Takes the line of each task that the case left, each line once.
pub fn lines(py: Python<'_>, folders: &whence::Folders) -> Vec<Line> {
    let found = std::mem::take(&mut *held(&FOUND));
    // One line of a test can start each of 100,000 tasks.
    let mut places = HashMap::new();
    let mut known = HashSet::new();
    let mut lines = Vec::new();
    for found in found.iter().filter(|found| !found.shown) {
        let frames = found.frames.iter();
        let stack: Vec<_> = frames.map(|(code, line)| (code.as_ptr(), *line)).collect();
        let place = places
            .entry(stack)
            .or_insert_with(|| place(py, folders, &found.frames));
        let line = found.line(py, folders, place.as_deref());
        if known.insert(line.words.clone()) {
            lines.push(line);
        }
    }
    lines
}

/// The innermost of `frames` in a file of the tester, or else outside Python's standard library.
fn place(py: Python<'_>, folders: &whence::Folders, frames: &Frames) -> Option<String> {
    let frames: Vec<(String, usize)> = frames
        .iter()
        .filter_map(|(code, line)| {
            let file = code.getattr(py, "co_filename").ok()?;
            Some((file.extract(py).ok()?, *line))
        })
        .collect();
    let own = frames.iter().rev().find_map(|(file, line)| {
        let shown = whence::from_root(folders, file);
        whence::is_testers(&shown).then(|| format!("{shown}:{line}"))
    });
    own.or_else(|| {
        let (file, line) = whence::outside_library(py, folders, &frames)?;
        Some(format!("{}:{line}", whence::from_root(folders, file)))
    })
}

impl Raise {
    fn of(py: Python<'_>, err: &PyErr) -> Self {
        Self {
            told: purba_kit::told(err).text,
            frames: whence::frames(py, err).unwrap_or_default(),
        }
    }
}

impl Found {
    fn line(&self, py: Python<'_>, folders: &whence::Folders, place: Option<&str>) -> Line {
        let name = &self.name;
        let task = place.map_or_else(
            || format!("a task of {name}"),
            |place| format!("{place} started a task of {name}, which"),
        );
        let raised = self.raised.as_ref();
        let told = raised.map(|raised| &raised.told);
        let (check, words) = match (self.left, told) {
            (None, told) => {
                let told = told.map_or("", String::as_str);
                // One with no message reads `ValueError: `.
                let class = told
                    .strip_suffix(": ")
                    .filter(|class| !class.contains(": "));
                let told = class.unwrap_or(told);
                (
                    "task-raised",
                    format!("raised {told}, and nothing awaited it"),
                )
            }
            (Some((when, ended)), told) => {
                let end = match told {
                    _ if !ended => " and did not end when cancelled".to_owned(),
                    Some(told) => format!(", is cancelled, and raised {told}"),
                    None => " and is cancelled".to_owned(),
                };
                ("task-left-pending", format!("was pending {when}{end}"))
            }
        };
        Line {
            check: Some(check.to_owned()),
            words: format!("{task} {words}"),
            rows: raised.and_then(|raised| whence::of_frames(py, folders, &raised.frames)),
            charges: Step::Test,
            ends_replays: false,
        }
    }
}
