//! Dispatch: asks execution for a loaded zygote for each module, and runs each
//! selected test in a process that the zygote forks. It hands on what each test's
//! process gives, each module that stopped before its tests, the tests that the
//! end of their module's process blocked, and the error of a thread. It also
//! hands on each test that an interrupt left unreached.

use std::fmt::Display;
use std::ops::ControlFlow;
use std::path::Path;

use purba_config::FromRoot;
use purba_errors::{Error, Outcome, Suppressed};
use purba_execution::{
    Changed, End, Gave, Marks, Purba, Ran, Rewrite, Started, Stop, Thread, Zygote,
};
use purba_selection::TestId;

/// What dispatch reads of a selected test.
pub trait Test {
    /// The name of the test's function.
    fn function(&self) -> &str;

    /// What the test carries into its run, beside `blocked`: each stock that
    /// an earlier case left changed or unchecked. A test carries nothing else
    /// unless it says so. An impl that overrides this passes `blocked` on, or
    /// no stock blocks its test.
    fn marks<'a>(&'a self, blocked: &'a [Changed]) -> Marks<'a> {
        Marks {
            blocked,
            ..Marks::default()
        }
    }

    /// Whether a suppression of the whole module reaches the check of a
    /// warning that no test expects, which lets the module warn as it loads.
    /// None does unless an impl says so.
    fn module_suppresses_warnings(&self) -> bool {
        false
    }
}

impl Test for TestId {
    fn function(&self) -> &str {
        Self::function(self)
    }

    fn marks<'a>(&'a self, blocked: &'a [Changed]) -> Marks<'a> {
        Marks {
            suppressions: self
                .suppressions()
                .iter()
                .map(|suppression| (suppression.check, suppression.reason.as_str()))
                .collect(),
            known_failure: self.known_failure(),
            case: self.case(),
            blocked,
        }
    }

    fn module_suppresses_warnings(&self) -> bool {
        self.suppressions().iter().any(|suppression| {
            suppression.test.is_none() && suppression.check == "unexpected-warning"
        })
    }
}

/// A module that command hands dispatch, with its selected tests.
pub struct Module<T> {
    path: FromRoot,
    rewrite: Rewrite,
    tests: Vec<T>,
}

impl<T> Module<T> {
    /// Makes a module from the `path` of its file from the root, its rewrite,
    /// and its selected tests.
    #[must_use]
    pub const fn new(path: FromRoot, rewrite: Rewrite, tests: Vec<T>) -> Self {
        Self {
            path,
            rewrite,
            tests,
        }
    }
}

/// What dispatch hands on: a test with what it gave, a module that stopped
/// before its tests, the error of a thread, or an unreached test.
pub enum Handed<T> {
    /// A test that ran, beside its outcome, or the error that it gave in
    /// place of one, and what the suppressions of its case gave.
    Test(T, Result<Outcome, Error>, Suppressed),
    /// A module that stopped before any test of it ran, by its path: the error
    /// that stopped it, the error of each thread that its load took, and each
    /// of its tests, which no call reached.
    Stopped {
        path: FromRoot,
        error: Error,
        threads: Vec<Error>,
        tests: Vec<T>,
    },
    /// The tests of a module that no call reached, because the module's process
    /// ended after a test of it ran, by its path: the error of that end,
    /// whether the line of that test named it, and each test left.
    Ended {
        path: FromRoot,
        error: Error,
        named: bool,
        tests: Vec<T>,
    },
    /// The error of a thread's exception that charges a test, beside the test.
    /// It blocks no test.
    TestThread(T, Error),
    /// The error of a thread's exception that charges the load of a module,
    /// beside the module's path. It blocks no test.
    LoadThread(FromRoot, Error),
    /// A test that the run never reached, because an interrupt stopped the run.
    Unreached(T),
    /// A test that takes a stock that an earlier case left changed or
    /// unchecked, beside the words that block it. It never ran.
    Blocked(T, String),
}

/// Asks execution for a loaded zygote for each module of `modules` that has a
/// test. Runs each of its tests, in order, in a process that the zygote forks.
///
/// The path of each module starts at `root`. `folder` is the folder that the
/// run started in. Execution takes both: see [`purba_execution::attach`].
///
/// The zygote loads the module once. When the load leaves a Python thread
/// alive, a file descriptor or a shared mapping, each test's process loads the
/// module again. `each` takes what each test's process gives.
///
/// When a module stops before its tests, `each` takes it once, with its error,
/// the error of each thread that its load took, and its tests, and no test of
/// it runs. A module stops when execution gives `Started::Stopped` for it: see
/// [`Purba::zygote`]. Once `each` breaks, nothing further runs, and `hand`
/// returns the break.
///
/// When the module's process ends after a test of it ran, `each` takes the
/// tests left once, with that end, and no test left runs. See
/// [`Zygote::run`].
///
/// After each load and each test, `each` takes the error of each thread that
/// the load or the test's process took, beside the test or the module that it
/// charges. After a load, they come before the first test.
///
/// Before each load and each test, execution asks whether purba's signal
/// handler kept an interrupt. Once it did, `each` takes each test left,
/// of each module left, as unreached. Nothing further loads or runs. When the
/// interrupt lands in a load, `each` takes no project error of the load.
///
/// A panic that crosses the load of a module or the run of a test gives that
/// module or that test an internal error.
///
/// A stock that the `restore` of a case left changed or unchecked blocks each
/// later test that takes it, in this module and in each later one. `each`
/// takes such a test as blocked, with words that name the case.
pub fn hand<T: Test + Clone + Display, B>(
    root: &Path,
    folder: &Path,
    modules: Vec<Module<T>>,
    mut each: impl FnMut(Handed<T>) -> ControlFlow<B>,
) -> ControlFlow<B> {
    purba_execution::attach(root, folder, |purba: &Purba<'_>| {
        let mut blocked = Vec::new();
        for module in modules {
            if module.tests.is_empty() {
                continue;
            }
            let path = module.path.clone();
            let mut executable = purba_execution::Module::new(module.path, module.rewrite);
            if module.tests.iter().any(Test::module_suppresses_warnings) {
                executable = executable.suppressing_load_warnings();
            }
            match purba.zygote(&executable) {
                Started::Loaded(mut zygote, threads) => {
                    run(
                        &mut zygote,
                        path,
                        threads,
                        module.tests,
                        &mut blocked,
                        &mut each,
                    )?;
                }
                Started::Stopped(Stop { error, threads }) => each(Handed::Stopped {
                    path,
                    error,
                    threads,
                    tests: module.tests,
                })?,
                Started::Unreached => {
                    for test in module.tests {
                        each(Handed::Unreached(test))?;
                    }
                }
            }
        }
        ControlFlow::Continue(())
    })
}

/// Hands `each` the error of each thread that the load of the module at `path`
/// took. Then runs each of `tests` in a process that `zygote` forks, and hands
/// `each` what it gives. Once the module's process ended, it hands each test
/// left as blocked by that end. `blocked` holds each stock that a case left
/// changed or unchecked, and gains each stock that a test of this module
/// leaves changed or unchecked, which names that test.
fn run<T: Test + Clone + Display, B>(
    zygote: &mut Zygote,
    path: FromRoot,
    threads: Vec<Error>,
    tests: Vec<T>,
    blocked: &mut Vec<Changed>,
    each: &mut impl FnMut(Handed<T>) -> ControlFlow<B>,
) -> ControlFlow<B> {
    for error in threads {
        each(Handed::LoadThread(path.clone(), error))?;
    }
    let mut tests = tests.into_iter();
    while let Some(test) = tests.next() {
        match zygote.run(test.function(), &test.marks(blocked)) {
            Gave::Ran(Ran {
                result,
                suppressed,
                threads,
                changed,
            }) => {
                blocked.extend(changed.into_iter().map(|stock| stock.left_by(&test)));
                each(Handed::Test(test.clone(), result, suppressed))?;
                for thread in threads {
                    each(match thread {
                        Thread::Test(error) => Handed::TestThread(test.clone(), error),
                        Thread::Load(error) => Handed::LoadThread(path.clone(), error),
                    })?;
                }
            }
            Gave::Blocked(words) => each(Handed::Blocked(test, words))?,
            Gave::Unreached => each(Handed::Unreached(test))?,
            Gave::Ended(End { error, named }) => {
                return each(Handed::Ended {
                    path,
                    error,
                    named,
                    tests: std::iter::once(test).chain(tests).collect(),
                });
            }
        }
    }
    ControlFlow::Continue(())
}
