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
use std::fmt::Display;
use std::io::{self, Write};
use std::panic;

use pyo3::types::{PyAnyMethods, PyModule, PyModuleMethods};
use pyo3::{Bound, PyResult, Python, pyfunction, pymodule, wrap_pyfunction};

/// The console script `purba`. Under `python -O`, `-OO` or a `PYTHONOPTIMIZE`
/// above 0, it first writes one warning to stderr.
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
#[pyfunction]
#[pyo3(name = "_main")]
fn main(py: Python<'_>) -> u8 {
    let sys = match py.import("sys") {
        Ok(sys) => sys,
        Err(error) => return stop(&error),
    };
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
        Err(error) => return stop(&error),
    }
    let argv = match sys
        .getattr("argv")
        .and_then(|argv| argv.extract::<Vec<String>>())
    {
        Ok(argv) => argv,
        Err(error) => return stop(&error),
    };
    if let Err(error) = purba_execution::set_hooks() {
        return stop(&error);
    }
    let code = match panic::catch_unwind(|| {
        purba_command::run(&argv, writable_stdout().map(|()| io::stdout()))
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
    if code == 125 {
        ask_for_report(py);
    }
    code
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

fn stop(error: &impl Display) -> u8 {
    // stderr may refuse the write too. `stop` returns 3 either way.
    let _ = writeln!(io::stderr(), "purba: invocation error: {error}");
    3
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
    // A throwaway prototype of a blind rating: the two switches, in Python.
    module.py().run(
        cr#"
class PurbaSkip(Exception):
    pass

def known_failure(reason, /):
    def mark(test):
        return test
    return mark

def skip_if(condition, reason, /):
    if not isinstance(condition, bool):
        raise TypeError(f"the condition of skip_if is a {type(condition).__name__}, not a bool")
    if not isinstance(reason, str):
        kind = type(reason).__name__
        article = "an" if kind[0] in "aeiou" else "a"
        raise TypeError(f"the reason of skip_if is {article} {kind}, not a str")
    if not reason.strip():
        raise ValueError("the reason of skip_if is empty")
    def mark(test):
        if not condition:
            return test
        def skipped(*args, **kwargs):
            raise PurbaSkip(reason)
        skipped.__name__ = test.__name__
        skipped.__qualname__ = test.__qualname__
        return skipped
    return mark
"#,
        Some(&module.dict()),
        None,
    )?;
    for name in ["known_failure", "skip_if"] {
        module.add(name, module.getattr(name)?)?;
    }
    Ok(())
}
