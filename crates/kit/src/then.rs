//! An awaitable that runs Rust once what it awaits ends.
//!
//! It adds no frame of Python, so no traceback and no stack of the tester names it.

use pyo3::exceptions::PyStopIteration;
use pyo3::panic::PanicException;
use pyo3::types::PyAnyMethods;
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, intern, pyclass, pymethods};
use std::panic::AssertUnwindSafe;
use std::sync::{Mutex, PoisonError};

/// What an awaitable does next.
pub enum Next {
    /// It ends, and gives this value.
    Gives(Py<PyAny>),
    /// It awaits this, and then runs this with what that gave or raised.
    Awaits(Py<PyAny>, Then),
}

/// What runs once an awaited object ends.
pub type Then = Box<dyn FnOnce(Python<'_>, PyResult<Py<PyAny>>) -> PyResult<Next> + Send>;

/// The awaitable that [`awaits`] gives.
#[pyclass(frozen)]
pub struct Awaits {
    /// The iterator that it drives now, and what runs once that ends.
    now: Mutex<Option<(Py<PyAny>, Then)>>,
    /// What it gives with no wait, when it awaits nothing.
    ready: Mutex<Option<Py<PyAny>>>,
}

/// The awaitable of `next`.
///
/// # Errors
///
/// `next` awaits an object that Python cannot await.
pub fn awaits(py: Python<'_>, next: Next) -> PyResult<Bound<'_, PyAny>> {
    let (now, ready) = match next {
        Next::Gives(value) => (None, Some(value)),
        Next::Awaits(awaited, then) => (Some((iterator(awaited.bind(py))?, then)), None),
    };
    let awaits = Awaits {
        now: Mutex::new(now),
        ready: Mutex::new(ready),
    };
    Ok(Bound::new(py, awaits)?.into_any())
}

/// The flag of the code of a generator that `types.coroutine` made, which Python can await:
/// <https://docs.python.org/3.12/library/inspect.html#inspect.CO_ITERABLE_COROUTINE>
const ITERABLE_COROUTINE: u32 = 0x100;

/// Whether Python can await `given`.
///
/// # Errors
///
/// An attribute of `given` raised.
pub fn is_awaitable(given: &Bound<'_, PyAny>) -> PyResult<bool> {
    let py = given.py();
    if given.hasattr(intern!(py, "__await__"))? {
        return Ok(true);
    }
    let Some(code) = given.getattr_opt(intern!(py, "gi_code"))? else {
        return Ok(false);
    };
    let flags: u32 = code.getattr(intern!(py, "co_flags"))?.extract()?;
    Ok(flags & ITERABLE_COROUTINE != 0)
}

/// The iterator that drives `awaited`. A coroutine drives itself, so that its frame stays
/// in reach of [`Awaits::awaited`], and so does a generator of `types.coroutine`.
fn iterator(awaited: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let py = awaited.py();
    if awaited.hasattr(intern!(py, "cr_frame"))? || awaited.hasattr(intern!(py, "gi_frame"))? {
        return Ok(awaited.clone().unbind());
    }
    Ok(awaited.call_method0(intern!(py, "__await__"))?.unbind())
}

impl Awaits {
    /// Runs one `step` of what it drives, and each thing that follows until it waits again.
    fn drive(
        &self,
        py: Python<'_>,
        step: impl FnOnce(&Bound<'_, PyAny>) -> PyResult<Py<PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        let taken = self
            .now
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let Some((mut driven, mut then)) = taken else {
            let ready = self
                .ready
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
            return Err(ended(ready.unwrap_or_else(|| py.None())));
        };
        // A signal handler can look at `now` as the tester's code runs.
        let hold = |driven: &Py<PyAny>, then: Then| {
            *self.now.lock().unwrap_or_else(PoisonError::into_inner) =
                Some((driven.clone_ref(py), then));
        };
        let take = || {
            self.now
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take()
                .map(|(_, then)| then)
        };
        hold(&driven, then);
        let mut gave = caught(|| step(driven.bind(py)));
        loop {
            let ended_with = match gave {
                Ok(waits) => return Ok(waits),
                Err(err) if err.is_instance_of::<PyStopIteration>(py) => {
                    Ok(err.value(py).getattr(intern!(py, "value"))?.unbind())
                }
                Err(err) => Err(err),
            };
            let Some(runs) = take() else {
                return Err(ended(py.None()));
            };
            match runs(py, ended_with)? {
                Next::Gives(value) => return Err(ended(value)),
                Next::Awaits(awaited, after) => {
                    driven = iterator(awaited.bind(py))?;
                    then = after;
                }
            }
            hold(&driven, then);
            gave = caught(|| send(driven.bind(py), None));
        }
    }
}

/// What `call` gave, or its panic as the `PanicException` of `pyo3`.
///
/// # Errors
///
/// The raise of `call`, or its panic.
pub fn caught<T>(call: impl FnOnce() -> PyResult<T>) -> PyResult<T> {
    std::panic::catch_unwind(AssertUnwindSafe(call)).unwrap_or_else(|payload| {
        let text = payload.downcast_ref::<&str>().map(ToString::to_string);
        let words = payload.downcast_ref::<String>().cloned().or(text);
        let words = words.unwrap_or_default();
        Err(PanicException::new_err((words,)))
    })
}

/// The raise that ends an awaitable with `value`.
fn ended(value: Py<PyAny>) -> PyErr {
    PyStopIteration::new_err((value,))
}

fn send(driven: &Bound<'_, PyAny>, value: Option<&Bound<'_, PyAny>>) -> PyResult<Py<PyAny>> {
    let py = driven.py();
    let gave = match value {
        None if !driven.hasattr(intern!(py, "send"))? => {
            driven.call_method0(intern!(py, "__next__"))
        }
        value => driven.call_method1(intern!(py, "send"), (value,)),
    };
    gave.map(Bound::unbind)
}

#[pymethods]
impl Awaits {
    const fn __await__(slf: Py<Self>) -> Py<Self> {
        slf
    }

    const fn __iter__(slf: Py<Self>) -> Py<Self> {
        slf
    }

    fn __next__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        self.drive(py, |driven| send(driven, None))
    }

    fn send(&self, py: Python<'_>, value: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        self.drive(py, |driven| {
            send(driven, (!value.is_none()).then_some(value))
        })
    }

    #[pyo3(signature = (kind, value = None, traceback = None))]
    fn throw(
        &self,
        py: Python<'_>,
        kind: &Bound<'_, PyAny>,
        value: Option<&Bound<'_, PyAny>>,
        traceback: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Py<PyAny>> {
        self.drive(py, |driven| {
            let throw = driven.getattr(intern!(py, "throw"))?;
            match value.or(traceback) {
                None => throw.call1((kind,)),
                Some(_) => throw.call1((kind, value, traceback)),
            }
            .map(Bound::unbind)
        })
    }

    fn close(&self, py: Python<'_>) -> PyResult<()> {
        let taken = self
            .now
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        match taken {
            Some((driven, _)) if driven.bind(py).hasattr("close")? => {
                driven.call_method0(py, "close").map(drop)
            }
            _ => Ok(()),
        }
    }

    /// What it awaits now, for a walk down the stack of a task that waits. Its name is not
    /// `cr_await`, because `asyncio` then also reads a `cr_frame`.
    #[getter]
    fn awaited(&self, py: Python<'_>) -> Option<Py<PyAny>> {
        self.now
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map(|(driven, _)| driven.clone_ref(py))
    }
}
