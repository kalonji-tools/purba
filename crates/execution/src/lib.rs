//! Execution: runs the modules of a run, loads a module, runs a test, and makes
//! its outcome. It keeps the first interrupt of the process.

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
compile_error!("purba runs on Linux and macOS. On Windows, run it under WSL2.");

mod cases;
mod facts;
mod frame;
mod interrupt;
mod limit;
mod outcome;
mod process;
mod run;
mod seed;
mod step;
mod timeout;
mod watch;
mod whence;
mod worker;

use std::any::Any;
use std::path::{Path, PathBuf};

pub use cases::{CASES_AT_ONCE, PROJECT_CASES_AT_ONCE};
pub use process::Wrote;
use purba_assertion::Rewrite;
use purba_config::{FromRoot, Seconds};
use purba_errors::{Error, ErrorKind, Kind, Outcome, Quote, Suppressed, Warning, panic};
use pyo3::types::PyAnyMethods;
use pyo3::{Py, PyErr, PyResult, Python};
pub use run::{Handed, Test, hand};
pub use seed::{NO_RANDOM_SEED, RANDOM_SEED};
pub use timeout::{PROJECT_TIMEOUT, TIMEOUT};

/// A module that [`hand`] loads.
pub struct Module {
    path: FromRoot,
    rewrite: Rewrite,
    lets: LoadLets,
}

/// What lets a module load, by a suppression for the whole module.
#[derive(Clone, Copy)]
struct LoadLets {
    warnings: bool,
    ignored_exceptions: bool,
}

impl Module {
    /// Makes a module from the `path` of its file from the root, and its
    /// rewrite. A warning as it loads stops it, and so does an exception that
    /// `CPython` ignores.
    #[must_use]
    pub const fn new(path: FromRoot, rewrite: Rewrite) -> Self {
        Self {
            path,
            rewrite,
            lets: LoadLets {
                warnings: false,
                ignored_exceptions: false,
            },
        }
    }

    /// The module, with a suppression of `unexpected-warning` for the whole
    /// module: a warning as it loads lets it load, and each case shows it.
    #[must_use]
    pub const fn suppressing_load_warnings(mut self) -> Self {
        self.lets.warnings = true;
        self
    }

    /// [`Module::suppressing_load_warnings`], for `ignored-exception`.
    #[must_use]
    pub const fn suppressing_load_exceptions(mut self) -> Self {
        self.lets.ignored_exceptions = true;
        self
    }
}

/// The internal error of `caught`. Execution is the one part that builds one.
#[expect(
    clippy::disallowed_methods,
    reason = "execution is the one part that builds an internal error"
)]
const fn internal(caught: panic::Caught) -> Error {
    Error::internal(caught)
}

/// The internal error of a panic's `payload`, which execution caught.
fn caught(payload: &(dyn Any + Send)) -> Error {
    internal(panic::caught(payload, "execution"))
}

/// The outcome of `kind`. Execution is the one part that makes one.
#[expect(
    clippy::disallowed_methods,
    reason = "execution is the one part that makes an outcome"
)]
const fn outcome(kind: Kind) -> Outcome {
    Outcome::new(kind)
}

fn error(err: &PyErr) -> Error {
    let told = purba_kit::told(err);
    Error::project(told.text).raised_in(purba_kit::under(&told.notes, None))
}

/// What the dials of execution set for a run.
#[derive(Clone, Copy)]
pub struct Dials {
    /// The seed, which each generator that a test leaves unseeded follows.
    pub seed: u32,
    /// The time limit of each load, of each end, of each call of a shared stock, and of each
    /// case that sets none.
    pub limit: Seconds,
    /// How many cases of a module can run at once.
    pub cases: usize,
}

/// purba's own process, which forks a zygote for each module.
pub struct Purba<'py> {
    py: Python<'py>,
    hook: &'static Py<watch::Hook>,
    folders: whence::Folders,
    seed: u32,
    /// The time limit of a load, of an end, and of a case that sets none.
    limit: Seconds,
}

/// Gives `work` purba's process for as long as it runs.
///
/// The path of each module starts at `root`, and so does the path in the line
/// of each raise. A relative file name in that line resolves against
/// `folder`, the folder that the run started in. Each load puts the folders of
/// `pythonpath` on `sys.path`. `seed` is the seed of the run, and `limit` its time limit.
///
/// Before `work`, it hooks `threading.excepthook` and `sys.unraisablehook`,
/// for the life of the process. So each run imports `threading`. Each zygote
/// inherits both. It also makes one callback of `ctypes`, where Python has it.
///
/// # Panics
///
/// The hook could not take the place of `threading.excepthook` or
/// `sys.unraisablehook`.
pub fn attach<R>(
    root: &Path,
    folder: &Path,
    pythonpath: Vec<PathBuf>,
    seed: u32,
    limit: Seconds,
    work: impl for<'py> FnOnce(&Purba<'py>) -> R,
) -> R {
    Python::initialize();
    Python::attach(|py| {
        let hook = watch::hook(py)
            .expect("the hook takes the place of threading.excepthook and sys.unraisablehook");
        drop(call_back(py));
        proto_hold(py, "purba");
        let folders = whence::Folders {
            root: root.to_path_buf(),
            run: folder.to_path_buf(),
            pythonpath,
        };
        limit::shows(&folders);
        work(&Purba {
            py,
            hook,
            folders,
            seed,
            limit,
        })
    })
}

/// Makes one callback of `ctypes`. For the first one, libffi can open a file on
/// Linux, and keep it open:
/// <https://github.com/libffi/libffi/blob/v3.5.2/src/tramp.c#L207-L250>
/// On macOS, it can map a page that each child shares:
/// <https://github.com/libffi/libffi/blob/v3.5.2/src/closures.c#L236-L238>
/// So each zygote holds that file or that page before its module loads.
fn call_back(py: Python<'_>) -> PyResult<()> {
    let prototype = py
        .import("ctypes")?
        .getattr("CFUNCTYPE")?
        .call1((py.None(),))?;
    prototype.call1((py.import("builtins")?.getattr("int")?,))?;
    Ok(())
}

/// The checks that execution sees, of those that a suppression turns into a
/// warning. Selection's table names the same checks, and a test of command
/// compares the two.
pub const SUPPRESSIBLE: [&str; 17] = [
    "second-path",
    "assert-before-expectation",
    "swallowed-raise",
    "iterator-read",
    "act-after-piece",
    "unexpected-warning",
    "ignored-exception",
    "immutable-input",
    "piece-in-helper",
    "process-left-alive",
    "task-left-pending",
    "task-raised",
    "temporary-directory-left",
    "file-changed-in-tree",
    "not-repeatable",
    purba_fixtures::SUPPRESSIBLE[0],
    purba_fixtures::SUPPRESSIBLE[1],
];

/// Sets each hook of the process that a run needs.
///
/// It wraps Rust's panic hook first, then gives each interrupt signal purba's
/// signal handler. A test of the signal handler makes this call, so it runs
/// the process that a run has.
///
/// # Errors
///
/// `signal` refused the signal handler, or `os.register_at_fork` refused the
/// function that gives a forked child back the signal handlers. Or `gc` gave an error.
pub fn set_hooks() -> pyo3::PyResult<()> {
    panic::wrap_hook();
    interrupt::install()?;
    // Else the garbage of Python's own start, as of a `sitecustomize`, charges each module.
    Python::attach(|py| py.import("gc")?.call_method0("collect").map(drop))
}

/// Says that the run ended, so that no timer of the run ends the process later, and so
/// that the process adopts no process later. After a second interrupt, this call ends the
/// process by that signal.
pub fn run_ended() {
    interrupt::run_ended();
}

/// Whether purba's signal handler kept an interrupt.
///
/// A signal that waits runs the signal handler before this check. Before Python
/// starts, no signal handler of purba's exists, so none kept one.
#[must_use]
pub fn interrupted() -> bool {
    Python::try_attach(interrupt::kept).unwrap_or(false)
}

/// PROTOTYPE (#1799): imports the modules of `PURBA_PROTO_HOLD`, where `PURBA_PROTO_AT` is `at`.
/// `module:function` also calls the function.
pub fn proto_hold(py: Python<'_>, at: &str) {
    if std::env::var("PURBA_PROTO_AT").is_ok_and(|now| now == at) {
        let names = std::env::var("PURBA_PROTO_HOLD").unwrap_or_else(|_| "inspect".to_owned());
        for name in names.split(',') {
            let (module, function) = name.split_once(':').unwrap_or((name, ""));
            // An error comes again in the case that imports it, which hands it on.
            let Ok(held) = py.import(module) else {
                continue;
            };
            if !function.is_empty() {
                drop(held.call_method0(function));
            }
        }
    }
}
