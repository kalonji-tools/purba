//! The terminal that a debugger gets back, in the process of the case or of the load that
//! starts it, and the line there that names the case at each stop.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::fd::RawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use pyo3::types::{PyAnyMethods, PyDict, PyTuple, PyTupleMethods};
use pyo3::{Bound, Py, PyAny, PyResult, Python, pyclass, pyfunction, pymethods, wrap_pyfunction};

use super::guard::page;
use super::held::{point, reads_again, with_held};
use super::{flush, pid};
use crate::{limit, whence};

/// Whether purba's stdin was a terminal as it forked the zygote.
static TERMINAL: AtomicBool = AtomicBool::new(false);

/// Whether each case has purba's own streams, because a debugger started before purba.
static OWN_STREAMS: AtomicBool = AtomicBool::new(false);

const STREAMS: [RawFd; 3] = [libc::STDIN_FILENO, libc::STDOUT_FILENO, libc::STDERR_FILENO];

/// Whether the terminal took the place of the streams of the process.
static GIVEN: AtomicBool = AtomicBool::new(false);

/// The line that names the case of this process, or no text in a zygote.
static LINE: Mutex<String> = Mutex::new(String::new());

/// The last `breakpoint()` that called another debugger than Python's own: its frame, and the
/// place of the call in it.
static CALLED: Mutex<Option<(usize, i32)>> = Mutex::new(None);

/// In a new zygote that has purba's stdin still: keeps whether that is a terminal, which a
/// debugger can then have. `own` says whether each case keeps purba's streams.
pub fn keep(own: bool) {
    // SAFETY: `isatty` only reads.
    let terminal = unsafe { libc::isatty(libc::STDIN_FILENO) } == 1;
    TERMINAL.store(terminal, Ordering::SeqCst);
    OWN_STREAMS.store(own, Ordering::SeqCst);
    // A test can run purba, and its own stops are not those of this run.
    GIVEN.store(false, Ordering::SeqCst);
    name_stops("");
}

/// Keeps `line`, which names the case that this process runs from now on.
pub fn name_stops(line: &str) {
    line.clone_into(&mut LINE.lock().unwrap_or_else(PoisonError::into_inner));
}

/// Sees each debugger that the code of the tester starts from now on. The stable ABI leaves
/// out `PySys_AddAuditHook`, so the hook is Python's.
/// <https://docs.python.org/3.12/c-api/stable.html#contents-of-limited-api>
pub fn see_debuggers(py: Python<'_>) {
    /// A test can run purba in its own process, which has the hook already.
    static SEES: AtomicBool = AtomicBool::new(false);
    if SEES.swap(true, Ordering::SeqCst) {
        return;
    }
    drop(py.import("sys").and_then(|sys| {
        sys.getattr("addaudithook")?
            .call1((wrap_pyfunction!(audit, py)?,))
    }));
}

/// Sees each `breakpoint()`, and each `pdb.Pdb` that reads the stdin of the process:
/// <https://docs.python.org/3.14/library/audit_events.html>
/// <https://github.com/python/cpython/blob/v3.12.0/Lib/pdb.py#L235>
#[pyfunction]
fn audit(event: &str, args: &Bound<'_, PyAny>) {
    match event {
        "builtins.breakpoint" => {
            if std::env::var_os("PYTHONBREAKPOINT").is_none_or(|named| named != "0") {
                limit::lift();
            }
            drop(hook_starts(args));
        }
        "pdb.Pdb" => {
            limit::lift();
            drop(pdb_starts(args.py()));
        }
        // Each `id()` of a test comes here too.
        _ => {}
    }
}

/// `args` holds `sys.breakpointhook`. Python's own hook stops through a `Pdb`, which
/// [`pdb_starts`] sees, unless `PYTHONBREAKPOINT` names another debugger or is `0`.
fn hook_starts(args: &Bound<'_, PyAny>) -> PyResult<()> {
    let py = args.py();
    let own = py.import("sys")?.getattr("__breakpointhook__")?;
    let named = std::env::var_os("PYTHONBREAKPOINT").unwrap_or_default();
    if args.get_item(0)?.is(&own) && (named.is_empty() || named == "0") {
        return Ok(());
    }
    stops(py);
    let called = whence::running(py).map(|frame| place(&frame)).transpose()?;
    *CALLED.lock().unwrap_or_else(PoisonError::into_inner) = called;
    Ok(())
}

/// Which frame `frame` is, and where it runs.
fn place(frame: &Bound<'_, PyAny>) -> PyResult<(usize, i32)> {
    Ok((
        frame.as_ptr() as usize,
        frame.getattr("f_lasti")?.extract()?,
    ))
}

/// Whether the debugger that a `breakpoint()` called runs now. That call named the stop.
fn in_called(py: Python<'_>) -> bool {
    let called = *CALLED.lock().unwrap_or_else(PoisonError::into_inner);
    let mut frame = called.and_then(|_| whence::running(py));
    while let Some(now) = frame {
        if place(&now).ok() == called {
            return true;
        }
        frame = now.getattr("f_back").ok().filter(|back| !back.is_none());
    }
    false
}

/// `Pdb.__init__` runs. A caller such as `doctest` gives it a stdout of its own. The start
/// gives it the terminal, since a `Pdb` reads there whether it can show colours.
fn pdb_starts(py: Python<'_>) -> PyResult<()> {
    let Some(frame) = whence::running(py) else {
        return Ok(());
    };
    let locals = frame.getattr("f_locals")?;
    if !locals.get_item("stdin")?.is_none() || !locals.get_item("stdout")?.is_none() {
        return Ok(());
    }
    let class = py
        .import("sys")?
        .getattr("modules")?
        .get_item("pdb")?
        .getattr("Pdb")?;
    let real = class.getattr("set_trace")?;
    if !real.is_instance_of::<SetTrace>() {
        class.setattr(
            "set_trace",
            SetTrace {
                real: real.unbind(),
            },
        )?;
    }
    locals.get_item("self")?.setattr(NAMED, pid())?;
    if !in_called(py) {
        stops(py);
    }
    Ok(())
}

/// On a `Pdb` that reads the stdin of the process: the process where its start named its
/// first stop, until that stop.
const NAMED: &str = "_purba_named";

/// In the place of `pdb.Pdb.set_trace`. From 3.14 on, `pdb.set_trace()` starts its last `Pdb`
/// again, which gives no event:
/// <https://github.com/python/cpython/blob/v3.14.0/Lib/pdb.py#L2694>
///
/// Python calls it with no frame of its own, so `pdb` stops in the frame of the tester.
#[pyclass(frozen)]
struct SetTrace {
    real: Py<PyAny>,
}

#[pymethods]
impl SetTrace {
    fn __get__<'py>(
        own: &Bound<'py, Self>,
        pdb: &Bound<'py, PyAny>,
        _class: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        if pdb.is_none() {
            return Ok(own.clone().into_any());
        }
        let method = own.py().import("types")?.getattr("MethodType")?;
        method.call1((own, pdb))
    }

    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(
        &self,
        args: &Bound<'_, PyTuple>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<Py<PyAny>> {
        let py = args.py();
        let pdb = args.get_item(0)?;
        if let Ok(named) = pdb.getattr(NAMED) {
            if reads_again() {
                return Ok(py.None());
            }
            limit::lift();
            pdb.setattr(NAMED, 0)?;
            if !named.eq(pid())? && !in_called(py) {
                stops(py);
            }
        }
        self.real.call(py, args, kwargs)
    }
}

/// The code of the tester calls a debugger: puts the terminal in place of the streams of the
/// process, and writes there the line that names the case, and what the process wrote so far.
/// Does nothing where purba's own stdin is no terminal.
fn stops(py: Python<'_>) {
    if reads_again() || !TERMINAL.load(Ordering::SeqCst) {
        return;
    }
    let Ok(mut terminal) = OpenOptions::new().read(true).write(true).open("/dev/tty") else {
        return;
    };
    flush(py);
    let line = LINE.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let own = OWN_STREAMS.load(Ordering::SeqCst);
    let first = !own && !GIVEN.swap(true, Ordering::SeqCst);
    if first {
        drop(terminal.write_all(line.as_bytes()));
    }
    // After a stop, the code can have put back a stream itself.
    if !own && !STREAMS.into_iter().all(given) {
        with_held(|held| {
            if let Some(mut text) = held.text() {
                drop(io::copy(&mut text, &mut terminal));
            }
            held.empty();
        });
        page().debugged.store(true, Ordering::SeqCst);
        point(&terminal, &STREAMS);
    }
    if !first {
        drop(terminal.write_all(line.as_bytes()));
    }
}

/// Whether a debugger got the terminal in a process of the run. A signal handler may call it.
pub fn debugged() -> bool {
    page().debugged.load(Ordering::SeqCst)
}

/// Whether the descriptor `fd` of this process is a stream that reaches the terminal of a
/// debugger.
pub fn given(fd: RawFd) -> bool {
    // SAFETY: `isatty` only reads.
    GIVEN.load(Ordering::SeqCst) && STREAMS.contains(&fd) && unsafe { libc::isatty(fd) } == 1
}

/// As a load ends in a zygote: takes back the terminal that a debugger got in it. A test's
/// process that loads the module again keeps it, since the load is a part of its case.
pub fn take_back(py: Python<'_>) {
    if page().zygote.load(Ordering::SeqCst) != pid() {
        return;
    }
    if !GIVEN.load(Ordering::SeqCst) {
        return;
    }
    flush(py);
    // The load can have put back a stream itself.
    let [stdin, outputs @ ..] = STREAMS.map(|stream| Some(stream).filter(|&fd| given(fd)));
    if let Ok(null) = File::open("/dev/null") {
        point(&null, stdin.as_slice());
    }
    with_held(|held| {
        for output in outputs {
            held.takes(output.as_slice());
        }
    });
    GIVEN.store(false, Ordering::SeqCst);
}
