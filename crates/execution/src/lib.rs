//! Execution: runs the modules of a run, loads a module, runs a test, and makes
//! its outcome. It keeps the first interrupt of the process.

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
compile_error!("purba runs on Linux and macOS. On Windows, run it under WSL2.");

mod death;
mod descriptors;
mod facts;
mod filters;
mod fork;
mod forked;
mod frame;
mod hand;
mod held;
mod holder;
mod interrupt;
mod mappings;
mod order;
mod paths;
mod seeds;
mod step;
mod thread;
mod turn;
mod warning;
mod whence;
mod zygote;

use std::any::Any;
use std::path::Path;

pub use hand::{Handed, Test, hand};
use purba_assertion::Rewrite;
use purba_config::FromRoot;
use purba_errors::{Error, ErrorKind, Kind, Outcome, Quote, Suppressed, Warning, panic};
use pyo3::{Py, PyErr, Python};
pub use zygote::{Asked, End, Gave, Marks, Ran, Started, Stop, Thread, Zygote};

/// A module that [`hand`] loads, through [`Purba::zygote`].
pub struct Module {
    path: FromRoot,
    rewrite: Rewrite,
    suppressing_load_warnings: bool,
}

impl Module {
    /// Makes a module from the `path` of its file from the root, and its
    /// rewrite. A warning as it loads stops it.
    #[must_use]
    pub const fn new(path: FromRoot, rewrite: Rewrite) -> Self {
        Self {
            path,
            rewrite,
            suppressing_load_warnings: false,
        }
    }

    /// The module, with a suppression of `unexpected-warning` for the whole
    /// module: a warning as it loads lets it load, and each case shows it.
    #[must_use]
    pub const fn suppressing_load_warnings(mut self) -> Self {
        self.suppressing_load_warnings = true;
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

/// purba's own process, which forks a zygote for each module.
pub struct Purba<'py> {
    py: Python<'py>,
    hook: &'static Py<thread::Hook>,
    folders: whence::Folders,
}

/// Gives `work` purba's process for as long as it runs.
///
/// The path of each module starts at `root`, and so does the path in the line
/// of each raise. A relative file name in that line resolves against
/// `folder`, the folder that the run started in.
///
/// Before `work`, it hooks `threading.excepthook` and `sys.unraisablehook`,
/// for the life of the process. So each run imports `threading`. Each zygote
/// inherits both.
///
/// # Panics
///
/// The hook could not take the place of `threading.excepthook` or
/// `sys.unraisablehook`.
pub fn attach<R>(root: &Path, folder: &Path, work: impl for<'py> FnOnce(&Purba<'py>) -> R) -> R {
    Python::initialize();
    Python::attach(|py| {
        let hook = thread::hook(py)
            .expect("the hook takes the place of threading.excepthook and sys.unraisablehook");
        work(&Purba {
            py,
            hook,
            folders: whence::Folders {
                root: root.to_path_buf(),
                run: folder.to_path_buf(),
            },
        })
    })
}

/// The checks that execution sees, of those that a suppression turns into a
/// warning. Selection's table names the same checks, and a test of command
/// compares the two.
pub const SUPPRESSIBLE: [&str; 10] = [
    "second-path",
    "assert-before-expectation",
    "swallowed-raise",
    "iterator-read",
    "act-after-piece",
    "unexpected-warning",
    "immutable-input",
    "piece-in-helper",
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
/// function that gives a forked child back the signal handlers.
pub fn set_hooks() -> pyo3::PyResult<()> {
    panic::wrap_hook();
    interrupt::install()
}

/// PROTOTYPE (#1808): ends purba by the second interrupt's signal, if one came.
pub fn end_if_killed() {
    turn::end_if_killed();
}

pub use fork::{give_seed, run_seed};

/// Whether purba's signal handler kept an interrupt.
///
/// A signal that waits runs the signal handler before this check. Before Python
/// starts, no signal handler of purba's exists, so none kept one.
#[must_use]
pub fn interrupted() -> bool {
    Python::try_attach(interrupt::kept).unwrap_or(false)
}
