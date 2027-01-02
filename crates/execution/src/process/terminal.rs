//! The terminal that a debugger gets back, in the process of the case or of the load that
//! starts it, and the line there that names the case at each stop.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::fd::RawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread::sleep;
use std::time::Duration;

use pyo3::types::{PyAnyMethods, PyDict, PyTuple, PyTupleMethods};
use pyo3::{Bound, Py, PyAny, PyResult, Python, pyclass, pyfunction, pymethods, wrap_pyfunction};

use super::guard::page;
use super::held::{point, reads_again, with_held};
use super::{flush, has_turn, pid};
use crate::{limit, whence, worker};

/// Whether purba's stdin was a terminal as it forked the zygote.
static TERMINAL: AtomicBool = AtomicBool::new(false);

/// Whether each case has purba's own streams, because a debugger started before purba.
static OWN_STREAMS: AtomicBool = AtomicBool::new(false);

const STREAMS: [RawFd; 3] = [libc::STDIN_FILENO, libc::STDOUT_FILENO, libc::STDERR_FILENO];

/// Whether the terminal took the place of the streams of the process.
static GIVEN: AtomicBool = AtomicBool::new(false);

/// The line that names the case of this process, or no text in a zygote.
static LINE: Mutex<String> = Mutex::new(String::new());

/// The last `breakpoint()`, if it called another debugger than Python's own: the code that runs
/// it, and the place of the call there. A frame would keep the objects of the tester alive.
static CALLED: Mutex<Option<(Py<PyAny>, i32)>> = Mutex::new(None);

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
///
/// # Errors
///
/// A signal handler raised while the case waited for its turn.
#[pyfunction]
fn audit(event: &str, args: &Bound<'_, PyAny>) -> PyResult<()> {
    let py = args.py();
    match event {
        "builtins.breakpoint" => {
            if std::env::var_os("PYTHONBREAKPOINT").is_none_or(|named| named != "0") {
                limit::lift();
            }
            if let Ok(other) = calls_other(args) {
                if other {
                    wait_for_turn(py)?;
                }
                drop(hook_starts(py, other));
            }
        }
        "pdb.Pdb" => {
            limit::lift();
            if let Ok(Some(locals)) = pdb_locals(py) {
                wait_for_turn(py)?;
                drop(pdb_starts(&locals));
            }
        }
        // Each `id()` of a test comes here too.
        _ => {}
    }
    Ok(())
}

/// How often a case that waits for its turn looks whether it has it.
const LOOK: Duration = Duration::from_millis(5);

/// Waits until no other case of the run has the debugger. A case keeps its turn until it ends.
///
/// # Errors
///
/// A signal handler raised meanwhile, such as purba's own at an interrupt.
fn wait_for_turn(py: Python<'_>) -> PyResult<()> {
    if reads_again() || !TERMINAL.load(Ordering::SeqCst) || has_turn() || !worker::stops() {
        return Ok(());
    }
    loop {
        // An interrupt reaches each case before the end of one gives the turn to the next. So
        // a case that reads its turn first sees here any interrupt that came before it.
        let has = has_turn();
        py.check_signals()?;
        if has {
            return Ok(());
        }
        py.detach(|| sleep(LOOK));
    }
}

/// Whether a `breakpoint()` calls another debugger than Python's own, as `args` and
/// `PYTHONBREAKPOINT` say. `args` holds `sys.breakpointhook`. Python's own hook stops through
/// a `Pdb`, which [`pdb_starts`] sees.
fn calls_other(args: &Bound<'_, PyAny>) -> PyResult<bool> {
    let own = args.py().import("sys")?.getattr("__breakpointhook__")?;
    let named = std::env::var_os("PYTHONBREAKPOINT").unwrap_or_default();
    Ok(!args.get_item(0)?.is(&own) || !(named.is_empty() || named == "0"))
}

/// A `breakpoint()` runs, which calls an `other` debugger than Python's own, or not.
fn hook_starts(py: Python<'_>, other: bool) -> PyResult<()> {
    let called = if other {
        stops(py);
        whence::running(py).map(|frame| place(&frame)).transpose()?
    } else {
        None
    };
    *CALLED.lock().unwrap_or_else(PoisonError::into_inner) = called;
    Ok(())
}

/// The code that `frame` runs, and the place in it.
fn place(frame: &Bound<'_, PyAny>) -> PyResult<(Py<PyAny>, i32)> {
    Ok((
        frame.getattr("f_code")?.unbind(),
        frame.getattr("f_lasti")?.extract()?,
    ))
}

/// Whether the debugger that a `breakpoint()` called runs now. That call named the stop.
fn in_called(py: Python<'_>) -> bool {
    let called = CALLED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map(|(code, at)| (code.clone_ref(py), *at));
    called.is_some_and(|(code, at)| {
        runs(py, |frame| {
            let (running, now) = place(frame)?;
            Ok(running.is(&code) && now == at)
        })
    })
}

/// Whether `is_one` holds for a frame that runs in this thread, or that waits for one.
fn runs(py: Python<'_>, is_one: impl Fn(&Bound<'_, PyAny>) -> PyResult<bool>) -> bool {
    let mut frame = whence::running(py);
    while let Some(now) = frame {
        if is_one(&now).unwrap_or(false) {
            return true;
        }
        frame = now.getattr("f_back").ok().filter(|back| !back.is_none());
    }
    false
}

/// The locals of the `Pdb.__init__` that runs, unless its caller gives it a stream of its own,
/// as `doctest` does.
fn pdb_locals(py: Python<'_>) -> PyResult<Option<Bound<'_, PyAny>>> {
    let Some(frame) = whence::running(py) else {
        return Ok(None);
    };
    let locals = frame.getattr("f_locals")?;
    let own = locals.get_item("stdin")?.is_none() && locals.get_item("stdout")?.is_none();
    Ok(own.then_some(locals))
}

/// `Pdb.__init__` runs, with `locals`. The start gives it the terminal, since `runcall` then
/// stops with no `set_trace`:
/// <https://github.com/python/cpython/blob/v3.14.4/Lib/bdb.py#L947>
fn pdb_starts(locals: &Bound<'_, PyAny>) -> PyResult<()> {
    let py = locals.py();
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
    // Such a function of `pdb`, or of `ipdb`, makes a `Pdb` and then stops in it.
    let stops_now = runs(py, |frame| {
        let name = frame.getattr("f_code")?.getattr("co_name")?;
        Ok(["set_trace", "set_trace_async", "post_mortem"].contains(&name.extract()?))
    });
    locals
        .get_item("self")?
        .setattr(NAMED, if stops_now { pid() } else { 0 })?;
    if stops_now && !in_called(py) {
        stops(py);
    } else {
        give(py);
    }
    Ok(())
}

/// On a `Pdb` that reads the stdin of the process: the pid of the process where its next
/// `set_trace` writes no line, because its start or a `breakpoint()` named that stop, or 0.
const NAMED: &str = "_purba_named";

/// In the place of `pdb.Pdb.set_trace`. From 3.14 on, `pdb.set_trace()` starts its last `Pdb`
/// again, which gives no event:
/// <https://github.com/python/cpython/blob/v3.14.4/Lib/pdb.py#L2694>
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
            wait_for_turn(py)?;
            pdb.setattr(NAMED, 0)?;
            if !named.eq(pid())? && !in_called(py) {
                stops(py);
            }
        }
        self.real.call(py, args, kwargs)
    }
}

/// The code of the tester calls a debugger: gives it the terminal, and writes there the line
/// that names the case. Where this call gives the terminal, the line comes before what the
/// process wrote so far.
fn stops(py: Python<'_>) {
    let Some(mut terminal) = terminal() else {
        return;
    };
    let line = LINE.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let first = !OWN_STREAMS.load(Ordering::SeqCst) && !GIVEN.load(Ordering::SeqCst);
    if first {
        drop(terminal.write_all(line.as_bytes()));
    }
    give(py);
    if !first {
        drop(terminal.write_all(line.as_bytes()));
    }
}

/// The terminal that a debugger can have. There is none where purba's own stdin is none.
fn terminal() -> Option<File> {
    if reads_again() || !TERMINAL.load(Ordering::SeqCst) {
        return None;
    }
    let mut open = OpenOptions::new();
    open.read(true).write(true).open("/dev/tty").ok()
}

/// Puts the terminal in place of the streams of the process, and shows there what it wrote
/// so far.
fn give(py: Python<'_>) {
    let Some(mut terminal) = terminal() else {
        return;
    };
    flush(py);
    // After a stop, the code can have put back a stream itself.
    if OWN_STREAMS.load(Ordering::SeqCst) || STREAMS.into_iter().all(given) {
        return;
    }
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
}
