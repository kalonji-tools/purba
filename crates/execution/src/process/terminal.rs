//! The terminal that a debugger gets back, in the process of the case or of the load that
//! starts it.

use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::RawFd;
use std::sync::atomic::{AtomicBool, Ordering};

use pyo3::types::{PyAnyMethods, PyDict, PyTuple};
use pyo3::{Bound, PyAny, PyResult, Python, pyfunction, wrap_pyfunction};

use super::guard::page;
use super::held::{point, reads_again, with_held};
use super::{flush, pid};
use crate::{limit, whence};

/// Whether purba's stdin was a terminal as it forked the zygote.
static TERMINAL: AtomicBool = AtomicBool::new(false);

const STREAMS: [RawFd; 3] = [libc::STDIN_FILENO, libc::STDOUT_FILENO, libc::STDERR_FILENO];

/// Whether the terminal took the place of the streams of the process.
static GIVEN: AtomicBool = AtomicBool::new(false);

/// In a new zygote that has purba's stdin still: keeps whether that is a terminal, which a
/// debugger can then have.
pub fn keep() {
    // SAFETY: `isatty` only reads.
    let terminal = unsafe { libc::isatty(libc::STDIN_FILENO) } == 1;
    TERMINAL.store(terminal, Ordering::SeqCst);
}

/// Sees each debugger that the code of the tester starts from now on. The stable ABI leaves
/// out `PySys_AddAuditHook`, so the hook is Python's.
/// <https://docs.python.org/3.12/c-api/stable.html#contents-of-limited-api>
pub fn see_debuggers(py: Python<'_>) {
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

/// `args` holds `sys.breakpointhook`. Python's own hook starts a `Pdb`, which gives an event
/// of its own, unless `PYTHONBREAKPOINT` names another debugger or is `0`.
fn hook_starts(args: &Bound<'_, PyAny>) -> PyResult<()> {
    let py = args.py();
    let own = py.import("sys")?.getattr("__breakpointhook__")?;
    let named = std::env::var_os("PYTHONBREAKPOINT").unwrap_or_default();
    if !args.get_item(0)?.is(&own) || !(named.is_empty() || named == "0") {
        give(py);
    } else if named.is_empty() {
        // The last `Pdb` gives no event as it starts again.
        last_pdb(py, |_, _| {
            give(py);
            Ok(())
        })?;
    }
    Ok(())
}

/// `Pdb.__init__` runs. A caller such as `doctest` gives it a stdout of its own.
fn pdb_starts(py: Python<'_>) -> PyResult<()> {
    let Some(frame) = whence::running(py) else {
        return Ok(());
    };
    let locals = frame.getattr("f_locals")?;
    if !locals.get_item("stdin")?.is_none() || !locals.get_item("stdout")?.is_none() {
        return Ok(());
    }
    if reads_again() {
        return never_stops(&locals.get_item("self")?);
    }
    give(py);
    Ok(())
}

/// Puts the terminal in place of the streams of the process, and shows there what it wrote
/// so far. Does nothing where purba's own stdin is no terminal.
fn give(py: Python<'_>) {
    // After a stop, the code can have put back a stream itself.
    if reads_again() || !TERMINAL.load(Ordering::SeqCst) || STREAMS.into_iter().all(given) {
        return;
    }
    let Ok(mut terminal) = OpenOptions::new().read(true).write(true).open("/dev/tty") else {
        return;
    };
    flush(py);
    with_held(|held| {
        if let Some(mut text) = held.text() {
            drop(io::copy(&mut text, &mut terminal));
        }
        held.empty();
    });
    GIVEN.store(true, Ordering::SeqCst);
    page().debugged.store(true, Ordering::SeqCst);
    point(&terminal, &STREAMS);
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
    // Else a test that starts this `Pdb` again gives no event.
    drop(last_pdb(py, |class, _| {
        class.setattr("_last_pdb_instance", py.None())
    }));
}

/// In a process that reads again what its case read: no `Pdb` that the case started stops.
pub fn leave(py: Python<'_>) {
    drop(last_pdb(py, |_, last| {
        let stdin = py.import("sys")?.getattr("stdin")?;
        if last.getattr("stdin")?.is(&stdin) {
            never_stops(last)?;
        }
        Ok(())
    }));
}

/// Hands `takes` the class `Pdb`, and the one that `pdb.set_trace` starts again with no
/// event from 3.14 on, if there is one:
/// <https://github.com/python/cpython/blob/v3.14.0/Lib/pdb.py#L2694>
fn last_pdb(
    py: Python<'_>,
    takes: impl FnOnce(&Bound<'_, PyAny>, &Bound<'_, PyAny>) -> PyResult<()>,
) -> PyResult<()> {
    let modules = py.import("sys")?.getattr("modules")?;
    let class = modules.get_item("pdb")?.getattr("Pdb")?;
    let last = class.getattr("_last_pdb_instance")?;
    if last.is_none() {
        return Ok(());
    }
    takes(&class, &last)
}

/// Makes `set_trace` of `pdb` do nothing.
fn never_stops(pdb: &Bound<'_, PyAny>) -> PyResult<()> {
    pdb.setattr("set_trace", wrap_pyfunction!(skip, pdb.py())?)
}

#[pyfunction]
#[pyo3(signature = (*_args, **_kwargs))]
const fn skip(_args: &Bound<'_, PyTuple>, _kwargs: Option<&Bound<'_, PyDict>>) {}
