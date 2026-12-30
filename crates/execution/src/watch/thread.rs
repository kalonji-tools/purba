//! The hook on `threading.excepthook` and `sys.unraisablehook`. It keeps each
//! exception that a thread raises until the watch takes it.

use std::sync::{Mutex, PoisonError};

use purba_assertion::Replaced;
use pyo3::exceptions::PySystemExit;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyAnyMethods, PyModule};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, pyclass, pymethods};

/// An exception that a thread raised: the thread, when Python gives one, and
/// `thread <name> raised <type>: <message>`.
pub struct Raised {
    pub thread: Option<Py<PyAny>>,
    pub text: String,
}

/// Takes the place of `threading.excepthook`. It keeps each exception but
/// `SystemExit` itself, then calls `threading.__excepthook__`, which prints the
/// traceback. It also holds the real `threading.enumerate` and
/// `threading.main_thread`, so a test that replaces either changes no owner.
///
/// It also takes the place of `sys.unraisablehook`, where `CPython` sends the
/// exception of a thread that `_thread` starts. It keeps that entry alone, and
/// then calls `sys.__unraisablehook__`, which prints each entry.
#[pyclass(frozen)]
pub struct Hook {
    default: Py<PyAny>,
    unraisable_default: Py<PyAny>,
    enumerate: Py<PyAny>,
    main_thread: Py<PyAny>,
    raised: Mutex<Vec<Raised>>,
}

#[pymethods]
impl Hook {
    fn __call__(&self, args: &Bound<'_, PyAny>) -> PyResult<()> {
        let kept = (|| {
            self.keep(
                &args.getattr("exc_type")?,
                &args.getattr("exc_value")?,
                args.getattr("thread")?,
            )
        })();
        self.default.call1(args.py(), (args,))?;
        kept
    }

    /// `CPython` names the entry of a thread that `_thread` starts by this
    /// message, followed by the function in 3.13 and later:
    /// <https://github.com/python/cpython/blob/v3.12.0/Modules/_threadmodule.c#L1088>
    /// <https://github.com/python/cpython/blob/v3.12.0/Python/errors.c#L1646>
    /// <https://github.com/python/cpython/blob/v3.13.0/Modules/_threadmodule.c#L343-L344>
    /// <https://github.com/python/cpython/blob/v3.14.0/Modules/_threadmodule.c#L365-L366>
    fn unraisable(&self, args: &Bound<'_, PyAny>) -> PyResult<()> {
        let py = args.py();
        let kept = (|| {
            let message = args.getattr("err_msg")?;
            if message.is_none()
                || !message
                    .str()?
                    .to_string()
                    .starts_with("Exception ignored in thread started by")
            {
                return Ok(());
            }
            self.keep(
                &args.getattr("exc_type")?,
                &args.getattr("exc_value")?,
                py.None().into_bound(py),
            )
        })();
        self.unraisable_default.call1(py, (args,))?;
        kept
    }
}

impl Hook {
    /// Python's own hook prints nothing for `SystemExit` alone, and prints a
    /// subclass of it:
    /// <https://github.com/python/cpython/blob/v3.14.0/Modules/_threadmodule.c#L2283-L2287>
    fn keep(
        &self,
        kind: &Bound<'_, PyAny>,
        value: &Bound<'_, PyAny>,
        thread: Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let py = kind.py();
        if kind.is(py.get_type::<PySystemExit>()) {
            return Ok(());
        }
        let name = if thread.is_none() {
            py.import("threading")?
                .getattr("get_ident")?
                .call0()?
                .str()?
                .to_string()
        } else {
            thread.getattr("name")?.str()?.to_string()
        };
        let exception = if value.is_none() {
            kind.getattr("__qualname__")?.str()?.to_string()
        } else {
            purba_kit::told(&PyErr::from_value(value.clone())).text
        };
        self.raised
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(Raised {
                thread: (!thread.is_none()).then(|| thread.unbind()),
                text: format!("thread {name} raised {exception}"),
            });
        Ok(())
    }

    /// Each exception kept since the last take, in the order threads raised them.
    pub(super) fn take(&self) -> Vec<Raised> {
        std::mem::take(&mut *self.raised.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// The threads that are alive now, other than the main one.
    ///
    /// # Errors
    ///
    /// `threading.main_thread` or `threading.enumerate` raised, or a signal
    /// handler raised inside one of them.
    pub(super) fn others(&self, py: Python<'_>) -> PyResult<Vec<Py<PyAny>>> {
        let main = self.main_thread.call0(py)?;
        let alive: Vec<Py<PyAny>> = self.enumerate.call0(py)?.extract(py)?;
        Ok(alive
            .into_iter()
            .filter(|thread| !thread.is(&main))
            .collect())
    }

    /// Calls what `threading` holds for its shutdown, which stops the idle workers of
    /// each executor. Then marks the main thread as done, and joins each other thread
    /// that is not a daemon, until none is alive. An interrupt raises in a join, and
    /// ends the wait. Gives what Python raised when it could not list the threads, since
    /// a thread can then run on.
    ///
    /// `_SHUTTING_DOWN` refuses an executor that a thread loads only now, since nothing
    /// would stop its workers.
    ///
    /// This does not call `threading._shutdown`, since from 3.13 on that prints the
    /// traceback of an interrupt:
    /// <https://github.com/python/cpython/blob/v3.13.13/Modules/_threadmodule.c#L2365-L2371>
    ///
    /// # Errors
    ///
    /// A call for the shutdown raised, `threading` refused a step, or an interrupt
    /// ended a join.
    pub(super) fn join(&self, py: Python<'_>) -> PyResult<Option<PyErr>> {
        let threading = py.import("threading")?;
        threading.setattr("_SHUTTING_DOWN", true)?;
        let calls = threading.getattr("_threading_atexits")?;
        for call in calls.call_method0("__reversed__")?.try_iter()? {
            call?.call0()?;
        }
        self.end_main(py)?;
        loop {
            let mut joined = false;
            let threads = match self.others(py) {
                Ok(threads) => threads,
                Err(err) => return Ok(Some(err)),
            };
            for thread in threads {
                let thread = thread.bind(py);
                if !thread.getattr("daemon")?.is_truthy()? {
                    thread.call_method0("join")?;
                    joined = true;
                }
            }
            if !joined {
                return Ok(None);
            }
        }
    }

    /// Marks the main thread as done, as `threading._shutdown` does, so a thread
    /// that waits for it goes on. The place of the mark differs between 3.12, 3.13
    /// and 3.14:
    /// <https://github.com/python/cpython/blob/v3.14.4/Lib/threading.py#L1579-L1580>
    /// <https://github.com/python/cpython/blob/v3.13.13/Lib/threading.py#L1539-L1540>
    /// <https://github.com/python/cpython/blob/v3.12.15/Lib/threading.py#L1597-L1604>
    ///
    /// On 3.12, each waiting thread takes the lock, and `_stop` asserts that nobody
    /// holds it. So this does the work of `_stop` first, and releases the lock last.
    /// The lock is `None` once the test called `threading._shutdown` itself:
    /// <https://github.com/python/cpython/blob/v3.12.15/Lib/threading.py#L1098-L1102>
    ///
    /// # Errors
    ///
    /// `threading.main_thread` raised, or a signal handler raised inside a call.
    fn end_main(&self, py: Python<'_>) -> PyResult<()> {
        let main = self.main_thread.bind(py).call0()?;
        for place in ["_os_thread_handle", "_handle"] {
            if let Ok(mark) = main
                .getattr(place)
                .and_then(|handle| handle.getattr("_set_done"))
            {
                return mark.call0().map(drop);
            }
        }
        if let Ok(lock) = main.getattr("_tstate_lock")
            && !lock.is_none()
        {
            main.setattr("_is_stopped", true)?;
            main.setattr("_tstate_lock", py.None())?;
            lock.call_method0("release")?;
        }
        Ok(())
    }
}

/// The hook, the object that `sys.unraisablehook` holds for it, and the modules
/// `threading` and `sys`, since an `import` of them can run a
/// `builtins.__import__` of the test.
struct Taken {
    hook: Py<Hook>,
    unraisable: Py<PyAny>,
    threading: Py<PyModule>,
    sys: Py<PyModule>,
}

/// The hook, once it took its two places.
static HOOK: PyOnceLock<Taken> = PyOnceLock::new();

/// The hook, which takes the place of `threading.excepthook` and
/// `sys.unraisablehook` once per process.
pub fn hook(py: Python<'_>) -> PyResult<&'static Py<Hook>> {
    let taken = HOOK.get_or_try_init(py, || {
        let threading = py.import("threading")?;
        let sys = py.import("sys")?;
        let hook = Py::new(
            py,
            Hook {
                default: threading.getattr("__excepthook__")?.unbind(),
                unraisable_default: sys.getattr("__unraisablehook__")?.unbind(),
                enumerate: threading.getattr("enumerate")?.unbind(),
                main_thread: threading.getattr("main_thread")?.unbind(),
                raised: Mutex::new(Vec::new()),
            },
        )?;
        let unraisable = hook.getattr(py, "unraisable")?;
        threading.setattr("excepthook", &hook)?;
        sys.setattr("unraisablehook", &unraisable)?;
        Ok::<_, PyErr>(Taken {
            hook,
            unraisable,
            threading: threading.unbind(),
            sys: sys.unbind(),
        })
    })?;
    Ok(&taken.hook)
}

/// The hook, once `hook` gave it, in this process or in a process that this
/// process forked from. Gives `None` before that.
pub fn taken(py: Python<'_>) -> Option<&'static Py<Hook>> {
    HOOK.get(py).map(|taken| &taken.hook)
}

/// Names what the process replaced: the first place of `threading.excepthook`
/// and `sys.unraisablehook` that holds anything but the hook, which
/// [`hooks_replaced`] puts back, or else the warning filters, when they differ
/// from those last held, or hold them in another order. Gives `None` otherwise.
///
/// # Errors
///
/// A signal handler raised while Python compared the filters, or Python could
/// not compare them.
pub fn replaced(py: Python<'_>) -> PyResult<Option<Replaced>> {
    if let Some(hook) = hooks_replaced(py) {
        return Ok(Some(Replaced::Hook(hook)));
    }
    Ok(filters_differ(py)?.then_some(Replaced::Filters))
}

/// The warning filters that a call or a load began with: a copy of
/// `warnings.filters`.
static FILTERS: Mutex<Option<Py<PyAny>>> = Mutex::new(None);

/// Holds a copy of `warnings.filters`, which [`replaced`] compares with the
/// filters it finds.
pub fn hold_filters(py: Python<'_>) {
    let held = purba_kit::filters(py)
        .and_then(|filters| filters.call_method0("copy"))
        .ok()
        .map(Bound::unbind);
    *FILTERS.lock().unwrap_or_else(PoisonError::into_inner) = held;
}

/// Whether `warnings.filters` differs from the filters held, by a filter or by
/// their order. No filters held is no difference, and neither are the filters
/// that an open `warns` set.
fn filters_differ(py: Python<'_>) -> PyResult<bool> {
    let held = FILTERS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map(|held| held.clone_ref(py));
    let Some(held) = held else {
        return Ok(false);
    };
    let filters = purba_kit::filters(py)?;
    Ok(!filters.eq(held.bind(py))? && !purba_kit::set_by_warns(&filters)?)
}

/// Puts the hook back in each place of `threading.excepthook` and
/// `sys.unraisablehook` that holds anything else, and names the first such
/// place. Gives `None` when both hold the hook, or before the hook takes them.
/// It asks which object each place holds, and never `==`, which can run the
/// tester's code.
fn hooks_replaced(py: Python<'_>) -> Option<&'static str> {
    let Taken {
        hook,
        unraisable,
        threading,
        sys,
    } = HOOK.get(py)?;
    let (threading, sys) = (threading.bind(py), sys.bind(py));
    let mut first = if threading
        .getattr("excepthook")
        .is_ok_and(|held| held.is(hook))
    {
        None
    } else {
        drop(threading.setattr("excepthook", hook));
        Some("threading.excepthook")
    };
    if !sys
        .getattr("unraisablehook")
        .is_ok_and(|held| held.is(unraisable))
    {
        drop(sys.setattr("unraisablehook", unraisable));
        first.get_or_insert("sys.unraisablehook");
    }
    first
}
