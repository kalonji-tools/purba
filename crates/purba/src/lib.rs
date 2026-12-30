//! purba — a Python test framework written in Rust.
//!
//! This crate is the extension module, and holds `_main`, the entry of the
//! console script.
//!
//! Rust examples in these docs are verified by `cargo test --doc`, which is
//! only possible because `[lib] crate-type` carries `rlib` alongside `cdylib`.
//! Note the bound: a verified example can cover the Rust core, never the
//! bridge — `extension-module` omits libpython, so anything touching `Py*`
//! needs that feature off.

use std::any::Any;
use std::env;
use std::io::{self, Write};
use std::panic;

use pyo3::exceptions::PyKeyboardInterrupt;
use pyo3::types::{PyAnyMethods, PyModule, PyModuleMethods};
use pyo3::{Bound, PyAny, PyErr, PyResult, Python, pyfunction, pymodule, wrap_pyfunction};

/// The console script `purba`. It first starts purba again, once, where the
/// order of a set does not follow the seed of the run yet. Under `python -O`,
/// `-OO` or a `PYTHONOPTIMIZE` above 0, it then writes one warning to stderr.
///
/// It copies `sys.argv` into a list of strings,
/// runs command on the list, and returns the exit code. For the error that
/// stops the run, it writes to stderr the lines that command gives, and
/// returns the code that command gives. For a panic, it writes one line and
/// returns 125. For an error before command runs, it writes one line and
/// returns 3. A run that exits 125 then asks for a report, in two lines on
/// stderr.
///
/// Before command runs, it gives each interrupt signal purba's signal handler.
/// purba dies by the signal that it kept once Python finalizes.
///
/// # Errors
///
/// A Ctrl-C landed before purba set its own signal handler. It ends Python, as
/// one during an import does.
#[pyfunction]
#[pyo3(name = "_main")]
fn main(py: Python<'_>) -> PyResult<u8> {
    let sys = match py.import("sys") {
        Ok(sys) => sys,
        Err(error) => return stop(py, error),
    };
    let argv = sys
        .getattr("argv")
        .and_then(|argv| argv.extract::<Vec<String>>());
    let drawn = match &argv {
        Ok(argv) => start_again(&sys, argv)?,
        Err(_) => None,
    };
    run(&sys, argv, drawn)
}

/// Runs command on `argv` in this process, for `main`. `drawn` is the seed that
/// purba drew before it started again.
///
/// # Errors
///
/// A Ctrl-C landed before purba set its own signal handler.
fn run(sys: &Bound<'_, PyAny>, argv: PyResult<Vec<String>>, drawn: Option<u32>) -> PyResult<u8> {
    match sys
        .getattr("flags")
        .and_then(|flags| flags.getattr("optimize")?.extract::<i64>())
    {
        Ok(0) => {}
        // stderr may refuse the write. The run goes on either way.
        Ok(_) => {
            let _ = writeln!(
                io::stderr(),
                "purba: warning: Python runs with -O, \
                 so an assert outside a test module does not run"
            );
        }
        Err(error) => return stop(sys.py(), error),
    }
    let argv = match argv {
        Ok(argv) => argv,
        Err(error) => return stop(sys.py(), error),
    };
    if let Err(error) = purba_execution::set_hooks() {
        return stop(sys.py(), error);
    }
    let code = match panic::catch_unwind(|| {
        purba_command::run(&argv, drawn, writable_stdout().map(|()| io::stdout()))
    }) {
        Ok(Ok(code)) => code,
        Ok(Err(error)) => {
            for line in error.lines() {
                // stderr may refuse the write. The run keeps the error's code either way.
                let _ = writeln!(io::stderr(), "{line}");
            }
            error.code()
        }
        // Rust's panic hook already wrote the panic's text to stderr, unless
        // `resume_unwind` started the panic.
        Err(payload) => internal(payload.as_ref()),
    };
    purba_execution::run_ended();
    if code == 125 {
        ask_for_report(sys.py());
    }
    Ok(code)
}

/// Holds the seed that the first start of purba drew, for the second one alone.
const DRAWN: &str = "_PURBA_DRAWN_SEED";

/// Starts purba again in place of this process, where command asks for it.
/// Python fixes the order of a set of strings as it starts. Gives the seed that
/// this start of purba drew, or the one before it.
///
/// # Errors
///
/// A Ctrl-C landed here.
fn start_again(sys: &Bound<'_, PyAny>, argv: &[String]) -> PyResult<Option<u32>> {
    let py = sys.py();
    if let Some(drawn) = unless_interrupted(py, taken(py))? {
        return Ok(Some(drawn));
    }
    let variables: Vec<_> = env::vars_os().collect();
    let Some(again) = purba_command::second_start(argv, &variables) else {
        return Ok(None);
    };
    // The run goes on where Python or the system refuses the second start.
    unless_interrupted(py, replace_process(sys, &again))?;
    Ok(again.drawn)
}

/// The value of `result`, or none where it holds an error.
///
/// # Errors
///
/// The error is a Ctrl-C.
fn unless_interrupted<T>(py: Python<'_>, result: PyResult<T>) -> PyResult<Option<T>> {
    match result {
        Err(error) if error.is_instance_of::<PyKeyboardInterrupt>(py) => Err(error),
        result => Ok(result.ok()),
    }
}

/// The seed that the first start drew, which leaves the environment here, so
/// that no test reads it.
///
/// # Errors
///
/// The environment has no such seed, or a Ctrl-C landed here.
fn taken(py: Python<'_>) -> PyResult<u32> {
    let environ = py.import("os")?.getattr("environ")?;
    let drawn = environ.call_method1("pop", (DRAWN, py.None()))?;
    Ok(drawn.extract::<String>()?.parse()?)
}

/// Replaces this process with the same command line, under the variables of
/// `again`. It does nothing under `python -E`, where Python ignores the
/// variable, and where no argument is the file of the program, as for `-c`.
///
/// # Errors
///
/// The system refused the program of Python, or a Ctrl-C landed here.
fn replace_process(sys: &Bound<'_, PyAny>, again: &purba_command::SecondStart) -> PyResult<()> {
    let py = sys.py();
    let flags = sys.getattr("flags")?;
    if flags.getattr("ignore_environment")?.is_truthy()? {
        return Ok(());
    }
    let os = py.import("os")?;
    let program = py.import("__main__")?.getattr("__file__")?;
    let arguments: Vec<Bound<'_, PyAny>> = sys.getattr("orig_argv")?.extract()?;
    let same = os.getattr("path")?.getattr("samefile")?;
    let mut is_program = false;
    for argument in arguments.iter().skip(1) {
        // An argument that names no file raises.
        let same = same.call1((argument, &program));
        is_program |= unless_interrupted(py, same.and_then(|same| same.is_truthy()))? == Some(true);
    }
    if !is_program {
        return Ok(());
    }
    let variables = os.getattr("environ")?.call_method0("copy")?;
    variables.set_item("PYTHONHASHSEED", again.hash_seed.to_string())?;
    if let Some(drawn) = again.drawn {
        variables.set_item(DRAWN, drawn.to_string())?;
    }
    let python = sys.getattr("executable")?;
    let line: Vec<_> = std::iter::once(python.clone())
        .chain(arguments.into_iter().skip(1))
        .collect();
    // A debugger that follows each new program puts its own function in `os`:
    // https://github.com/fabioz/PyDev.Debugger/blob/319fed77/_pydev_bundle/pydev_monkey.py#L1777
    let execve = os.getattr("execve")?;
    // Python keeps a Ctrl-C for later, and `execve` drops what Python keeps. So the
    // system ends the process at one that lands from here on. `signal` first raises
    // for one that Python keeps already. A project can hide `signal`, a file of
    // Python, and not `_signal`:
    // https://github.com/python/cpython/blob/v3.14.4/Modules/signalmodule.c#L531-L534
    let signal = py.import("_signal")?;
    let sigint = signal.getattr("SIGINT")?;
    let handler = signal.call_method1("getsignal", (&sigint,))?;
    let keeps = handler.is(&signal.getattr("default_int_handler")?);
    if keeps {
        signal.call_method1("signal", (&sigint, signal.getattr("SIG_DFL")?))?;
    }
    let refused = execve.call1((python, line, variables));
    if keeps {
        signal.call_method1("signal", (sigint, handler))?;
    }
    refused.map(drop)
}

/// Whether stdout takes a write. `io::stdout()` reports a write that fails
/// with `EBADF` as done, so purba writes zero bytes to a copy of fd 1:
/// <https://github.com/rust-lang/rust/blob/b6eeb93c99/library/std/src/io/stdio.rs#L203>
/// `write_all` makes no call for an empty buffer, and `write` makes one.
fn writable_stdout() -> io::Result<()> {
    use std::os::fd::AsFd;
    let copy = std::fs::File::from(io::stdout().as_fd().try_clone_to_owned()?);
    (&copy).write(&[]).map(drop)
}

/// Writes the line of `error`, which stopped purba before the run, and gives 3.
///
/// # Errors
///
/// `error` is a Ctrl-C.
fn stop(py: Python<'_>, error: PyErr) -> PyResult<u8> {
    if error.is_instance_of::<PyKeyboardInterrupt>(py) {
        return Err(error);
    }
    // stderr may refuse the write too. `stop` gives 3 either way.
    let _ = writeln!(io::stderr(), "purba: invocation error: {error}");
    Ok(3)
}

/// Writes the line of the panic that stopped the run, and returns 125. A
/// panic outside the source of a part names `command`, the part `_main` runs.
fn internal(payload: &(dyn Any + Send)) -> u8 {
    let caught = purba_errors::panic::caught(payload, "command");
    // stderr may refuse the write. The run exits 125 either way.
    let _ = writeln!(
        io::stderr(),
        "purba: internal error: {}: {}",
        caught.part,
        caught.message
    );
    125
}

/// Writes the two lines that ask for a report of an internal error.
fn ask_for_report(py: Python<'_>) {
    let version = py.version_info();
    let flags = free_threaded_flag();
    let mut stderr = io::stderr();
    // Each wheel of purba carries a `cp` tag, and pip gives it to CPython alone:
    // https://github.com/pypa/packaging/blob/26.2/src/packaging/tags.py#L875-L878
    let _ = writeln!(
        stderr,
        "purba: an internal error is a bug in purba {}, on CPython {}.{}.{}{}{flags}, {} {}.",
        env!("CARGO_PKG_VERSION"),
        version.major,
        version.minor,
        version.patch,
        version.suffix.unwrap_or(""),
        env::consts::OS,
        env::consts::ARCH,
    );
    let _ = writeln!(
        stderr,
        "purba: report it at https://github.com/kalonji-tools/purba/issues/new?template=defect.md"
    );
}

/// The ABI flag that the report names: `t` for a free-threaded build, and
/// nothing otherwise. A test cannot change the version text it reads.
fn free_threaded_flag() -> &'static str {
    // https://github.com/python/cpython/blob/v3.15.2/Python/getversion.c#L17-L23
    if Python::version_str().contains(" free-threading build ") {
        "t"
    } else {
        ""
    }
}

/// The extension module Python imports as `purba`.
#[pymodule]
fn purba(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(main, module)?)?;
    purba_kit::add(module)
}
