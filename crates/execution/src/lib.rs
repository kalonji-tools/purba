//! Execution: loads a module, runs a test, and makes its outcome. It keeps the
//! first interrupt of the process.

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
compile_error!("purba runs on Linux and macOS. On Windows, run it under WSL2.");

mod fork;
mod frame;
mod interrupt;
mod order;
mod paths;
mod step;
mod thread;
mod whence;
mod zygote;

use std::any::Any;
use std::cell::RefCell;
use std::ops::ControlFlow;
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};

use order::{Called, Facts};
/// Assertion's rewrite of a module, which a [`Module`] holds.
pub use purba_assertion::Rewrite;
use purba_assertion::{Loaded, Readings, Watched};
use purba_config::FromRoot;
use purba_errors::{Error, ErrorKind, Kind, Outcome, Quote, Suppressed, Warning, panic};
use pyo3::exceptions::PyAssertionError;
use pyo3::types::PyAnyMethods;
use pyo3::{Bound, Py, PyAny, PyErr, Python};
use step::{Gives, Met};
pub use zygote::{Changed, End, Gave, Marks, Ran, Started, Stop, Thread, Zygote};

/// A module that dispatch hands [`Purba::zygote`].
pub struct Module {
    path: FromRoot,
    rewrite: Rewrite,
}

impl Module {
    /// Makes a module from the `path` of its file from the root, and its
    /// rewrite.
    #[must_use]
    pub const fn new(path: FromRoot, rewrite: Rewrite) -> Self {
        Self { path, rewrite }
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

/// Names what a case replaced since the filters were last held: a hook of the
/// process or the warning filters, as the hook names them, or else the events
/// of the watch of the paths. Gives `None` when it replaced none.
fn replaced(py: Python<'_>) -> Option<purba_assertion::Replaced> {
    thread::replaced(py).or_else(paths::replaced)
}

/// The step that a thread's exception charges: the load of the module, or the
/// test that a test's process ran. It is the step that left the thread alive,
/// or else the step that ran last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Load,
    Test,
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

/// Loads a module in a zygote, and runs a test in each child of the zygote.
///
/// It loads at most one module, the one of its process, and keeps it and its
/// path, or keeps only its path when its load failed. It keeps the step that
/// left each thread alive, and what the undo of the test's stocks gave.
pub(crate) struct Worker<'py> {
    py: Python<'py>,
    loaded: Option<Loaded<'py>>,
    path: Option<PathBuf>,
    hook: &'static Py<thread::Hook>,
    folders: &'py whence::Folders,
    owners: Vec<(Py<PyAny>, Step)>,
    last: Option<Step>,
    undone: RefCell<purba_fixtures::Undone>,
}

/// What `call` gives: the facts of the case, or `None` when the first interrupt
/// landed before the call, or an error; and whether the first interrupt landed
/// in the step.
type Given = (Result<Option<Facts>, Error>, bool);

/// What a load or a call meets, from before its first line of Python: the
/// window of the first interrupt, and the threads other than the main one that
/// were alive then.
struct Window {
    interrupt: interrupt::Window,
    alive: Vec<Py<PyAny>>,
}

impl<'py> Worker<'py> {
    /// A worker that has loaded nothing, and charges each thread through
    /// `hook`, which purba took. It reads each module under the root of
    /// `folders`.
    pub(crate) const fn new(
        py: Python<'py>,
        hook: &'static Py<thread::Hook>,
        folders: &'py whence::Folders,
    ) -> Self {
        Self {
            py,
            loaded: None,
            path: None,
            hook,
            folders,
            owners: Vec::new(),
            last: None,
            undone: RefCell::new(purba_fixtures::Undone {
                errors: Vec::new(),
                changed: Vec::new(),
            }),
        }
    }

    /// Calls `function` of the module that `load` loaded, with the inputs of
    /// its case `named` when it has one, and gathers the
    /// facts of its case, when the call ran. Also gives the step's own error,
    /// and what the step met: a panic that the hook noted, and whether the
    /// first interrupt landed in the step. When it landed before the test's
    /// call, the call does not run. It decides nothing from them. Each thread
    /// that the step leaves alive gets the test as its step, unless it has
    /// one. A stock of `blocked` blocks the test. `suppressed` names each check
    /// of fixtures that a suppression of the test reaches.
    fn gather(
        &mut self,
        function: &str,
        named: Option<&str>,
        blocked: &[(String, String)],
        suppressed: &[String],
    ) -> (Option<Facts>, Result<(), Error>, Met) {
        let window = self.open();
        let (own, interrupted) = self.call(&window, function, named, blocked, suppressed);
        let met = self.close(&window, Step::Test, interrupted);
        match own {
            Ok(facts) => (facts, Ok(()), met),
            Err(error) => (None, Err(error), met),
        }
    }

    /// Loads `module`, the one module of its process, and keeps it, or keeps
    /// no module when its load fails. The load takes the note of a panic, so
    /// no later test takes it. Each thread that the load leaves alive gets the
    /// load as its step. When the first interrupt landed in the load, it gives
    /// no project error, and keeps no module.
    ///
    /// # Errors
    ///
    /// The load raised. An internal error when the module caught a panic and the
    /// panic hook noted it. A later call names the module that did not load.
    pub(crate) fn load(&mut self, module: &Module) -> Result<(), Error> {
        let read = module.path.at(&self.folders.root);
        self.path = Some(read.clone());
        let window = self.open();
        let py = self.py;
        let (own, interrupted) = if window.interrupt.kept() {
            (Ok(None), true)
        } else {
            thread::hold_filters(py);
            let (own, landed) = interrupt::calling(py, || {
                paths::load(py, || {
                    let shown = module.path.as_path();
                    let loaded = purba_assertion::load_shown(py, &read, shown, &module.rewrite)
                        .map_err(|err| error(&err))?;
                    if let Some(replaced) = thread::replaced(py) {
                        return Err(Error::project(format!(
                            "[hook-replaced] the module replaced {} as it loaded, and {}",
                            replaced.what(),
                            replaced.rule()
                        )));
                    }
                    Ok(loaded)
                })
            });
            (own.map(Some), landed)
        };
        let met = self.close(&window, Step::Load, interrupted);
        let (kept, result) = match step::decide(own, met) {
            Ok(Gives::Own(loaded)) => (loaded, Ok(())),
            Ok(Gives::Interrupted) => (None, Ok(())),
            Err(error) => (None, Err(error)),
        };
        self.loaded = kept;
        result
    }

    /// The module that `load` loaded.
    fn module(&self) -> Result<&Loaded<'py>, Error> {
        self.loaded.as_ref().ok_or_else(|| {
            let path = self
                .path
                .as_deref()
                .unwrap_or_else(|| "the module".as_ref());
            Error::project(format!("{} did not load", path.display()))
        })
    }

    /// The name `named` beside the object that the loaded module binds to it,
    /// or `None` for a test with no case.
    ///
    /// # Errors
    ///
    /// The module did not load, or binds no `named`.
    fn case<'n>(
        &self,
        named: Option<&'n str>,
    ) -> Result<Option<(&'n str, Bound<'py, PyAny>)>, Error> {
        let Some(name) = named else {
            return Ok(None);
        };
        let object = self
            .module()?
            .module()
            .getattr(name)
            .map_err(|err| error(&err))?;
        Ok(Some((name, object)))
    }

    /// Opens the window of a step, before its first line of Python.
    fn open(&self) -> Window {
        let interrupt = interrupt::Window::open();
        Window {
            interrupt,
            alive: self.hook.get().others(self.py).unwrap_or_default(),
        }
    }

    /// Closes the window of `step`. Gives `step` each thread that the step left
    /// alive, and takes the note of a panic.
    fn close(&mut self, window: &Window, step: Step, interrupted: bool) -> Met {
        self.own(&window.alive, step);
        Met {
            panic: panic::take(),
            interrupted,
        }
    }

    /// Takes each exception that a thread raised since the last take, in the
    /// order threads raised them, as a project error with its step. A thread
    /// with no step charges the load or the test that ran last. Before any
    /// load or test, it takes nothing.
    pub(crate) fn threads(&self) -> Vec<(Step, Error)> {
        let Some(last) = self.last else {
            return Vec::new();
        };
        self.hook
            .get()
            .take()
            .into_iter()
            .map(|raised| {
                let step = raised
                    .thread
                    .and_then(|thread| {
                        self.owners
                            .iter()
                            .find(|(owned, _)| owned.is(&thread))
                            .map(|&(_, step)| step)
                    })
                    .unwrap_or(last);
                (step, Error::project(raised.text))
            })
            .collect()
    }

    /// Gives `step` each thread that is alive now and was not in `before`, and
    /// has no step yet. `step` then ran last.
    fn own(&mut self, before: &[Py<PyAny>], step: Step) {
        let new: Vec<Py<PyAny>> = self
            .hook
            .get()
            .others(self.py)
            .unwrap_or_default()
            .into_iter()
            .filter(|thread| {
                !before
                    .iter()
                    .chain(self.owners.iter().map(|(owned, _)| owned))
                    .any(|known| known.is(thread))
            })
            .collect();
        self.owners
            .extend(new.into_iter().map(|thread| (thread, step)));
        self.last = Some(step);
    }

    /// Looks `function` up in the module that `load` loaded. A function whose
    /// attribute of the kit holds the reason of `skip_if` is never called, and
    /// its facts hold that reason. Builds the inputs of any other through
    /// fixtures, from the object that the module binds to `named` when the
    /// test has cases, and calls it with them, unless
    /// the first interrupt landed since `window` opened, and watches the paths
    /// of the call. An input that fixtures refused, and a fixture that raised,
    /// give a project error. A stock of `blocked` gives facts that hold the
    /// words that block the test. Each fault of fixtures that a check of
    /// `suppressed` names goes into the facts as a fault of the form. After
    /// the call, or after a build that stopped, it undoes each stock that
    /// fixtures built. Also says whether the first interrupt landed in the
    /// step.
    /// Gives the facts of the case, or `None` when the first interrupt landed
    /// before the call. When a thread was alive at the first expectation, the
    /// facts hold each later expectation for a replay.
    fn call(
        &self,
        window: &Window,
        function: &str,
        named: Option<&str>,
        blocked: &[(String, String)],
        suppressed: &[String],
    ) -> Given {
        let py = self.py;
        let loaded = match self.module() {
            Ok(loaded) => loaded,
            Err(error) => return (Err(error), window.interrupt.kept()),
        };
        let test = match loaded.module().getattr(function) {
            Ok(test) => test,
            Err(err) => return (Err(error(&err)), window.interrupt.kept()),
        };
        if let Some(reason) = purba_kit::skipped(&test) {
            let facts = Facts {
                called: Called::Skipped(reason),
                ..Facts::default()
            };
            return (Ok(Some(facts)), window.interrupt.kept());
        }
        // A call of an object that is not callable runs no code, and gives
        // CPython's own `TypeError`.
        if !test.is_callable()
            && let Err(err) = test.call0()
        {
            return (Err(error(&err)), window.interrupt.kept());
        }
        let (inputs, stocks) = match self.build(window, &test, named, blocked, suppressed) {
            ControlFlow::Continue(built) => built,
            ControlFlow::Break(given) => return given,
        };
        let tested = loaded.test(function);
        let before = tested.first_expectation().unwrap_or(usize::MAX);
        thread::hold_filters(py);
        let watch = paths::Watch::start(py, test.getattr("__code__").ok().as_ref(), before);
        let mut landed = false;
        let watched = loaded.watch(&zygote::READERS, || {
            let (called, inside) = interrupt::calling(py, || {
                std::panic::catch_unwind(AssertUnwindSafe(|| {
                    test.call(&inputs.args, Some(&inputs.kwargs))
                }))
            });
            landed = inside;
            Ok(called)
        });
        let path = watch.finish(py);
        landed |= self.undo(stocks);
        let Watched {
            result,
            mark,
            readings,
            form,
            raised,
            swallowed,
            missed,
        } = watched;
        let result = match result {
            Ok(Ok(called)) => called.map(drop),
            Ok(Err(payload)) => {
                return (Err(caught(payload.as_ref())), landed);
            }
            Err(err) => Err(err),
        };
        let (called, with) = match result {
            Ok(()) => (Called::Returned, None),
            Err(err) => raised_by(py, self.folders, &err, &raised, &test),
        };
        let Readings {
            in_order,
            shown,
            alone,
            refused,
            replay,
        } = readings;
        let texts = tested.texts(
            in_order
                .iter()
                .map(|(index, _)| *index)
                .chain(alone.iter().map(|(index, _)| *index))
                .chain(replay.iter().copied()),
        );
        let owned = |faults: Vec<(&'static str, String)>| {
            faults
                .into_iter()
                .map(|(check, words)| (check.to_owned(), words))
                .collect()
        };
        let facts = Facts {
            form: owned(inputs.suppressed.into_iter().chain(form).collect()),
            called,
            with,
            mark: mark.map(|(assert, held)| (assert.to_owned(), held)),
            path,
            swallowed,
            tries: tested.tries().to_vec(),
            refused,
            in_order,
            shown,
            alone,
            later: replay,
            texts,
            missed,
            stated: tested.states_expectation(),
        };
        (Ok(Some(facts)), landed)
    }

    /// The inputs of `test` and its stocks, which fixtures builds in an
    /// interrupt window, as its case `named` gives them when it has one, or
    /// what `call` gives in their place: `None` when the first interrupt landed
    /// since `window` opened, the project error of an input that fixtures
    /// refused or of a fixture that raised, or the facts of a test that a stock
    /// of `blocked` blocks. In their place, it undoes each stock that fixtures
    /// built before it stopped.
    fn build(
        &self,
        window: &Window,
        test: &Bound<'py, PyAny>,
        named: Option<&str>,
        blocked: &[(String, String)],
        suppressed: &[String],
    ) -> ControlFlow<Given, (purba_fixtures::Inputs<'py>, purba_fixtures::Stocks)> {
        let case = match self.case(named) {
            Ok(case) => case,
            Err(error) => return ControlFlow::Break((Err(error), window.interrupt.kept())),
        };
        let undoing = self.undoing();
        let suppressed: Vec<&str> = suppressed.iter().map(String::as_str).collect();
        let ((built, stocks), _) = interrupt::calling(self.py, || {
            let case = case.as_ref().map(|(name, object)| (*name, object));
            purba_fixtures::inputs(test, case, blocked, &suppressed, &undoing)
        });
        let given = if window.interrupt.kept() {
            (Ok(None), true)
        } else {
            match built {
                Ok(inputs) => return ControlFlow::Continue((inputs, stocks)),
                Err(purba_fixtures::Unbuilt::Refused(words)) => (Err(Error::project(words)), false),
                Err(purba_fixtures::Unbuilt::Raised(words, frame)) => {
                    (Err(Error::project(words).raised_in(frame)), false)
                }
                Err(purba_fixtures::Unbuilt::Blocked(words)) => {
                    let facts = Facts {
                        called: Called::Blocked(words),
                        ..Facts::default()
                    };
                    (Ok(Some(facts)), false)
                }
            }
        };
        self.undo(stocks);
        ControlFlow::Break(given)
    }

    /// Undoes `stocks` in an interrupt window, so that the first interrupt
    /// stops the method that it lands in alone. Keeps what the undo gives for
    /// [`Worker::undone`], and says whether the first interrupt landed in it.
    fn undo(&self, stocks: purba_fixtures::Stocks) -> bool {
        let undoing = self.undoing();
        let (undone, landed) = interrupt::calling(self.py, || stocks.undo(self.py, true, &undoing));
        let mut kept = self.undone.borrow_mut();
        kept.errors.extend(undone.errors);
        kept.changed.extend(undone.changed);
        landed
    }

    /// What fixtures reads from this process: each file from the root, the
    /// line of the frame that a raise came from, and whether purba's signal
    /// handler kept the first interrupt.
    fn undoing(&self) -> purba_fixtures::Undoing<'py> {
        let (py, folders) = (self.py, self.folders);
        purba_fixtures::Undoing {
            shown: Box::new(move |file: &str| whence::from_root(folders, file)),
            frame: Box::new(move |err: &PyErr| whence::of(py, folders, err, None)),
            kept: Box::new(interrupt::kept_now),
        }
    }

    /// What the undo of the test's stocks gave, once.
    pub(crate) fn undone(&self) -> purba_fixtures::Undone {
        std::mem::take(&mut self.undone.borrow_mut())
    }

    /// Runs `function` of the module that `load` loaded again, with the
    /// inputs of its case `named` when it has one, as a replay that reads only
    /// the expectation at `index`. It builds the stocks again, and `REPLAYS`
    /// keeps them. At that expectation, `REPLAYS` undoes them, sends the
    /// verdict and ends the process. It returns when the call returned before
    /// it reached that expectation, or when the first interrupt landed as the
    /// inputs built.
    ///
    /// # Errors
    ///
    /// The module did not load, or has no `function`, or binds no `named`. Or
    /// the build of the inputs stopped, and the error is the one that
    /// [`Worker::build`] gives.
    pub(crate) fn replay(
        &self,
        function: &str,
        named: Option<&str>,
        index: usize,
    ) -> Result<(), Error> {
        let py = self.py;
        let loaded = self.module()?;
        let test = loaded
            .module()
            .getattr(function)
            .map_err(|err| error(&err))?;
        let case = self.case(named)?;
        let undoing = self.undoing();
        let (built, landed) = interrupt::calling(py, || {
            let case = case.as_ref().map(|(name, object)| (*name, object));
            // The case that a replay repeats ran with each fault that a
            // suppression let through, so the replay lets each through too.
            let (built, stocks) =
                purba_fixtures::inputs(&test, case, &[], &purba_fixtures::SUPPRESSIBLE, &undoing);
            zygote::REPLAYS.keep(stocks);
            built.map(|inputs| {
                loaded.replay(&zygote::REPLAYS, index, || {
                    test.call(&inputs.args, Some(&inputs.kwargs))
                })
            })
        });
        match built {
            Ok(_) => Ok(()),
            Err(_) if landed => Ok(()),
            Err(purba_fixtures::Unbuilt::Raised(words, frame)) => {
                Err(Error::project(words).raised_in(frame))
            }
            // A replay gives fixtures no blocked stock, so no `Blocked` comes back.
            Err(
                purba_fixtures::Unbuilt::Refused(words) | purba_fixtures::Unbuilt::Blocked(words),
            ) => Err(Error::project(words)),
        }
    }
}

/// What the call of `test` gave when it raised `err`, and the text of the
/// `with` whose entry or cleanup raised `err`, when one of `raised` did.
fn raised_by(
    py: Python<'_>,
    folders: &whence::Folders,
    err: &PyErr,
    raised: &[(Py<PyAny>, String)],
    test: &Bound<'_, PyAny>,
) -> (Called, Option<String>) {
    let value = err.value(py);
    let told = purba_kit::told(err);
    let with = raised
        .iter()
        .find(|(exception, _)| exception.bind(py).is(value))
        .map(|(_, text)| format!("{text} {}", told.text));
    let called = Called::Raised {
        exception: told.text,
        notes: told.notes,
        whence: whence::of(py, folders, err, Some(test)),
        assertion: err.is_instance_of::<PyAssertionError>(py),
    };
    (called, with)
}

/// The checks that execution sees, of those that a suppression turns into a
/// warning. Selection's table names the same checks, and a test of dispatch
/// compares the two.
pub const SUPPRESSIBLE: [&str; 6] = [
    "second-path",
    "assert-before-expectation",
    "swallowed-raise",
    "iterator-read",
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

/// Whether purba's signal handler kept an interrupt.
///
/// A signal that waits runs the signal handler before this check. Before Python
/// starts, no signal handler of purba's exists, so none kept one.
#[must_use]
pub fn interrupted() -> bool {
    Python::try_attach(interrupt::kept).unwrap_or(false)
}
