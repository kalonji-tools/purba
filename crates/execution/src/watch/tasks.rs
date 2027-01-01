//! The tasks that an async case leaves on its loop: one that is still pending, and one that
//! raised what nothing read. Each is a line beside the outcome.
//!
//! The decision, in `docs/decisions`: purba cancels and names each task that an async case
//! leaves, and the case keeps its outcome.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use pyo3::types::{
    PyAnyMethods, PyCFunction, PyDict, PyDictMethods, PyTuple, PyTupleMethods, PyWeakrefMethods,
    PyWeakrefReference,
};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, intern};

use crate::facts::{Line, Step};
use crate::whence;

const PENDING: &str = "task-left-pending";
const RAISED: &str = "task-raised";

const ROOM: usize = 1024;

/// The longest wait for the tasks that a check cancelled, in seconds.
const WAIT: f64 = 0.1;

/// A task that the case started on its loop.
struct Started {
    /// The address of the task, which the loop's handler still gives once `task` is dead.
    at: usize,
    task: Py<PyWeakrefReference>,
    start: Start,
}

/// Where a task started.
#[derive(Default)]
struct Start {
    /// The code and the line of each frame, the innermost first.
    frames: Vec<(Py<PyAny>, usize)>,
    /// Whether the code of the test started it, or a task or a callback of that code.
    by_test: bool,
    /// PROTOTYPE: whether it started while the test ran.
    during: bool,
}

impl Start {
    fn copy(&self, py: Python<'_>) -> Self {
        Self {
            frames: self
                .frames
                .iter()
                .map(|(code, line)| (code.clone_ref(py), *line))
                .collect(),
            by_test: self.by_test,
            during: self.during,
        }
    }
}

/// A task that a check cancelled.
struct Left {
    task: Py<PyAny>,
    /// Whether the case's own code cancelled it before.
    asked: bool,
    when: &'static str,
}

/// What a line says of a task.
struct Found {
    start: Start,
    name: String,
    /// When the check cancelled it, and whether it ended. `None` for one that raised.
    left: Option<(&'static str, bool)>,
    raised: Option<PyErr>,
}

/// The tasks of the loop of one case.
pub struct Tasks {
    asyncio: Py<PyAny>,
    events: Py<PyAny>,
    /// Set in the context of the test, which each task that its code starts copies.
    of_test: Py<PyAny>,
    started: Mutex<Vec<Started>>,
    left: Mutex<Vec<Left>>,
    found: Mutex<Vec<Found>>,
    /// The frames under the loop, which are purba's own.
    below: usize,
    /// How many tasks the list of the started ones takes before it loses each dead one.
    room: std::sync::atomic::AtomicUsize,
    /// PROTOTYPE: whether the test runs.
    runs: std::sync::atomic::AtomicBool,
    /// Each task that outlived its cancel.
    outlived: Mutex<Vec<Py<PyAny>>>,
    /// The raise of a task that ended the run of the loop, which the case shows.
    escaped: Mutex<Option<Py<PyAny>>>,
}

static FOUND: Mutex<Vec<Found>> = Mutex::new(Vec::new());

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Tasks {
    /// The tasks that start on the loop `events` from now on. It takes the place of two methods
    /// of that one loop, so that a test which sets a task factory or an exception handler of
    /// its own, or asks for the one of the loop, meets nothing of purba.
    ///
    /// # Errors
    ///
    /// The loop lets nobody replace a method.
    pub fn of(asyncio: &Bound<'_, PyAny>, events: &Bound<'_, PyAny>) -> PyResult<Arc<Self>> {
        let py = events.py();
        let of_test = py
            .import("contextvars")?
            .getattr("ContextVar")?
            .call1(("test",))?;
        let tasks = Arc::new(Self {
            asyncio: asyncio.clone().unbind(),
            events: events.clone().unbind(),
            of_test: of_test.unbind(),
            started: Mutex::new(Vec::new()),
            left: Mutex::new(Vec::new()),
            found: Mutex::new(Vec::new()),
            below: frames(py).len(),
            room: std::sync::atomic::AtomicUsize::new(ROOM),
            runs: std::sync::atomic::AtomicBool::new(false),
            outlived: Mutex::new(Vec::new()),
            escaped: Mutex::new(None),
        });
        let (own, creates) = (Arc::clone(&tasks), events.getattr("create_task")?.unbind());
        let create = move |args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>| {
            let py = args.py();
            let start = own.start(py);
            let task = creates.bind(py).call(args, kwargs)?;
            own.keep(&task, start);
            Ok::<_, PyErr>(task.unbind())
        };
        events.setattr(
            "create_task",
            PyCFunction::new_closure(py, None, None, create)?,
        )?;
        let (own, calls) = (
            Arc::clone(&tasks),
            events.getattr("call_exception_handler")?.unbind(),
        );
        let handle = move |args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>| {
            if let Ok(context) = args.get_item(0) {
                drop(own.hears(&context));
            }
            calls.bind(args.py()).call(args, kwargs).map(Bound::unbind)
        };
        events.setattr(
            "call_exception_handler",
            PyCFunction::new_closure(py, None, None, handle)?,
        )?;
        Ok(tasks)
    }

    /// Where the task that starts now does so.
    fn start(&self, py: Python<'_>) -> Start {
        let mut frames = frames(py);
        frames.truncate(frames.len().saturating_sub(self.below));
        let by_test = self
            .of_test
            .call_method1(py, intern!(py, "get"), (false,))
            .and_then(|own| own.is_truthy(py))
            .unwrap_or_default();
        let during = self.runs.load(std::sync::atomic::Ordering::SeqCst);
        Start {
            frames,
            by_test,
            during,
        }
    }

    fn keep(&self, task: &Bound<'_, PyAny>, start: Start) {
        let Ok(weak) = PyWeakrefReference::new(task) else {
            return;
        };
        let started = Started {
            at: task.as_ptr() as usize,
            task: weak.unbind(),
            start,
        };
        let full = {
            let mut all = held(&self.started);
            all.push(started);
            let room = self.room.load(std::sync::atomic::Ordering::SeqCst);
            (all.len() >= room).then(|| std::mem::take(&mut *all))
        };
        let Some(full) = full else {
            return;
        };
        let py = task.py();
        // The last reference to a task can go here, which calls [`Tasks::hears`]. So each one
        // goes only after the list is back.
        let (mut alive, tasks): (Vec<_>, Vec<_>) = full
            .into_iter()
            .filter_map(|started| {
                let task = started.task.bind(py).upgrade()?;
                Some((started, task))
            })
            .unzip();
        let room = (alive.len() * 2).max(ROOM);
        self.room.store(room, std::sync::atomic::Ordering::SeqCst);
        {
            let mut all = held(&self.started);
            alive.append(&mut all);
            *all = alive;
        }
        drop(tasks);
    }

    /// Hears what the loop tells its exception handler: a task that raised, and that Python
    /// drops before any code read the raise. A handler of the test's own reads it.
    fn hears(&self, context: &Bound<'_, PyAny>) -> PyResult<()> {
        let py = context.py();
        let task = context.call_method1("get", ("future",))?;
        let raised = context.call_method1("get", ("exception",))?;
        let kind = self.asyncio.bind(py).getattr("Task")?;
        if raised.is_none() || !task.is_instance(&kind)? {
            return Ok(());
        }
        let own = self.events.bind(py).call_method0("get_exception_handler")?;
        if own.is_none() {
            self.raised(&task, raised);
        }
        Ok(())
    }

    fn raised(&self, task: &Bound<'_, PyAny>, raised: Bound<'_, PyAny>) {
        let py = task.py();
        let shown = held(&self.escaped)
            .as_ref()
            .is_some_and(|escaped| escaped.is(&raised));
        if shown {
            return;
        }
        let found = self.finds(py, task, None, Some(PyErr::from_value(raised)));
        held(&self.found).push(found);
    }

    fn finds(
        &self,
        py: Python<'_>,
        task: &Bound<'_, PyAny>,
        left: Option<(&'static str, bool)>,
        raised: Option<PyErr>,
    ) -> Found {
        let at = task.as_ptr() as usize;
        let start = held(&self.started)
            .iter()
            .rfind(|started| started.at == at)
            .map(|started| started.start.copy(py))
            .unwrap_or_default();
        let named = || -> PyResult<String> {
            let coroutine = task.call_method0("get_coro")?;
            coroutine.getattr("__qualname__")?.extract()
        };
        Found {
            start,
            name: named().unwrap_or_else(|_| "an unnamed coroutine".to_owned()),
            left,
            raised,
        }
    }

    /// Says that the code of the test runs next in this task. Gives what [`Tasks::returned`]
    /// takes.
    pub fn calls_test(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        self.runs.store(true, std::sync::atomic::Ordering::SeqCst);
        self.of_test.call_method1(py, "set", (true,))
    }

    /// Says that the test returned, and cancels each task that its code started and left
    /// pending, before any of them runs again.
    pub fn returned(&self, py: Python<'_>, token: &Py<PyAny>) -> PyResult<()> {
        self.runs.store(false, std::sync::atomic::Ordering::SeqCst);
        self.of_test.call_method1(py, "reset", (token,))?;
        // PROTOTYPE: `flag` names each task that started while the test ran, as the record does.
        let each = std::env::var("PURBA_PROTO_MINE").is_ok_and(|rule| rule == "flag");
        let mine: Vec<_> = held(&self.started)
            .iter()
            .filter(|started| started.start.by_test || each && started.start.during)
            .map(|started| started.task.clone_ref(py))
            .collect();
        let pending: Vec<_> = mine
            .iter()
            .filter_map(|task| task.bind(py).upgrade())
            .filter(|task| is_pending(task))
            .collect();
        self.cancels(pending, "when the test returned")
    }

    fn cancels(&self, tasks: Vec<Bound<'_, PyAny>>, when: &'static str) -> PyResult<()> {
        for task in tasks {
            let asked = task.call_method0("cancelling")?.is_truthy()?;
            if !asked {
                task.call_method0("cancel")?;
            }
            let left = Left {
                task: task.unbind(),
                asked,
                when,
            };
            held(&self.left).push(left);
        }
        Ok(())
    }

    /// Waits for each task that a check cancelled, and keeps what its line says. Says whether
    /// each one ended.
    pub fn waits(&self, py: Python<'_>) -> PyResult<bool> {
        let left = std::mem::take(&mut *held(&self.left));
        if left.is_empty() {
            return Ok(true);
        }
        let tasks: Vec<_> = left.iter().map(|left| left.task.clone_ref(py)).collect();
        let limit = PyDict::new(py);
        limit.set_item("timeout", WAIT)?;
        for _ in &left {
            let wait = self
                .asyncio
                .bind(py)
                .call_method("wait", (&tasks,), Some(&limit))?;
            let ran = purba_kit::tester(py, || {
                self.events.call_method1(py, "run_until_complete", (wait,))
            });
            // A task that raises `SystemExit` ends the run of the loop.
            if ran.is_ok() {
                break;
            }
        }
        let mut ended = true;
        for Left { task, asked, when } in left {
            let task = task.bind(py);
            let done = !is_pending(task);
            if !done {
                held(&self.outlived).push(task.clone().unbind());
            }
            ended &= done;
            let raised = unread(task)?;
            if asked && done {
                if let Some(raised) = raised {
                    self.raised(task, raised);
                }
                continue;
            }
            let raised = raised.map(PyErr::from_value);
            let found = self.finds(py, task, Some((when, done)), raised);
            held(&self.found).push(found);
        }
        Ok(ended)
    }

    /// Checks the loop after the last undo: cancels each task but the `own` one of the case, and
    /// waits for it. Then finds each one that raised, and that the tester's code still holds.
    /// Says whether each task ended.
    pub fn ends(&self, py: Python<'_>, own: &Bound<'_, PyAny>) -> PyResult<bool> {
        let all = self
            .asyncio
            .bind(py)
            .call_method1("all_tasks", (&self.events,))?;
        let mut pending = Vec::new();
        let outlived = std::mem::take(&mut *held(&self.outlived));
        for task in all.try_iter()? {
            let task = task?;
            // One that did not end as the first check waited has its line.
            if !task.is(own) && !outlived.iter().any(|known| known.is(&task)) {
                pending.push(task);
            }
        }
        self.cancels(pending, "at the end of the case")?;
        self.waits(py)?;
        let started: Vec<_> = held(&self.started)
            .iter()
            .map(|started| started.task.clone_ref(py))
            .collect();
        for task in started {
            if let Some(task) = task.bind(py).upgrade()
                && let Some(raised) = unread(&task)?
            {
                self.raised(&task, raised);
            }
        }
        held(&FOUND).append(&mut held(&self.found));
        let all = self
            .asyncio
            .bind(py)
            .call_method1("all_tasks", (&self.events,))?;
        Ok(!all.is_truthy()?)
    }

    /// Says that `err`, which a task raised, ends the call of the case.
    pub fn escapes(&self, py: Python<'_>, err: &PyErr) {
        *held(&self.escaped) = Some(err.value(py).clone().into_any().unbind());
    }
}

/// The code and the line of each frame that runs in this thread, the innermost first.
fn frames(py: Python<'_>) -> Vec<(Py<PyAny>, usize)> {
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
    frames
}

fn is_pending(task: &Bound<'_, PyAny>) -> bool {
    task.call_method0("done")
        .and_then(|done| done.is_truthy())
        .is_ok_and(|done| !done)
}

/// What `task` raised, when nothing read it. This reads it, so Python does not tell the loop.
/// No public name says whether any code read it:
/// <https://github.com/python/cpython/blob/v3.14.4/Lib/asyncio/futures.py#L112-L119>
fn unread<'py>(task: &Bound<'py, PyAny>) -> PyResult<Option<Bound<'py, PyAny>>> {
    let unread = task
        .getattr("_log_traceback")
        .is_ok_and(|unread| unread.is_truthy().unwrap_or_default());
    if !unread {
        return Ok(None);
    }
    task.call_method0("exception").map(Some)
}

/// Takes the line of each task that the case left, each line once.
pub fn lines(py: Python<'_>, folders: &whence::Folders) -> Vec<Line> {
    let found = std::mem::take(&mut *held(&FOUND));
    let mut lines: Vec<Line> = Vec::new();
    for found in found {
        let line = found.line(py, folders);
        if !lines.iter().any(|known| known.words == line.words) {
            lines.push(line);
        }
    }
    lines
}

impl Found {
    fn line(self, py: Python<'_>, folders: &whence::Folders) -> Line {
        let frames: Vec<_> = self
            .start
            .frames
            .iter()
            .filter_map(|(code, line)| {
                let file = code.getattr(py, "co_filename").ok()?;
                Some((file.extract::<String>(py).ok()?, *line))
            })
            .collect();
        let name = &self.name;
        let task = whence::of_tester(py, folders, &frames).map_or_else(
            || format!("a task of {name}"),
            |(file, line)| {
                let file = whence::from_root(folders, file);
                format!("{file}:{line} started a task of {name},")
            },
        );
        let which = if task.ends_with(',') { " which" } else { "" };
        let told = self.raised.as_ref().map(|err| purba_kit::told(err).text);
        let rows = self
            .raised
            .as_ref()
            .and_then(|err| whence::of(py, folders, err, None));
        let (check, words) = match (self.left, told) {
            (None, told) => (
                RAISED,
                format!(
                    "{task}{which} raised {}, and nothing awaited it",
                    told.unwrap_or_default()
                ),
            ),
            (Some((when, true)), Some(told)) => (
                PENDING,
                format!("{task}{which} was pending {when}, is cancelled, and raised {told}"),
            ),
            (Some((when, true)), None) => (
                PENDING,
                format!("{task}{which} was pending {when} and is cancelled"),
            ),
            (Some((when, false)), _) => (
                PENDING,
                format!("{task}{which} was pending {when} and did not end when cancelled"),
            ),
        };
        Line {
            check: Some(check.to_owned()),
            words,
            rows,
            charges: Step::Test,
            ends_replays: false,
        }
    }
}
