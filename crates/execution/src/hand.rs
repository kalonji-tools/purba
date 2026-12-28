//! The run of each module: asks for a loaded zygote for each module, and runs
//! each selected test in a process that the zygote forks. It hands on what each
//! test's process gives, each module that stopped before its tests, the tests
//! that the end of their module's process blocked, and the error of a thread.
//! It also hands on each test that an interrupt left unreached.

use std::fmt::Display;
use std::ops::ControlFlow;
use std::path::Path;

use purba_config::FromRoot;
use purba_errors::{Error, Outcome, Suppressed};
use purba_fixtures::Changed;

use crate::{Asked, End, Gave, Marks, Module, Purba, Ran, Started, Stop, Thread, Zygote};

/// A selected test, as its caller hands it: its identity, which comes back
/// beside what the test gave, the name of its function, and what it carries
/// into its run beside each stock that blocks it.
pub struct Test<T> {
    pub id: T,
    pub function: String,
    pub suppressions: Vec<(&'static str, String)>,
    pub known_failure: Option<String>,
    pub case: Option<String>,
}

impl<T> Test<T> {
    /// The test `id`, whose function is `function`, and which carries nothing.
    #[must_use]
    pub fn new(id: T, function: impl Into<String>) -> Self {
        Self {
            id,
            function: function.into(),
            suppressions: Vec::new(),
            known_failure: None,
            case: None,
        }
    }

    /// What the test carries into its run, beside each stock of `blocked`.
    fn marks<'a>(&'a self, blocked: &'a [Changed]) -> Marks<'a> {
        Marks {
            suppressions: self
                .suppressions
                .iter()
                .map(|(check, reason)| (*check, reason.as_str()))
                .collect(),
            known_failure: self.known_failure.as_deref(),
            case: self.case.as_deref(),
            blocked,
        }
    }
}

/// What `hand` hands on: a test with what it gave, a module that stopped
/// before its tests, the error of a thread, or an unreached test. Each test
/// is the identity that its caller gave.
pub enum Handed<T> {
    /// PROTOTYPE: what the next test or the next stopped module wrote, and
    /// whether it goes under the line, not before it.
    Wrote(Vec<u8>, bool),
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

/// Asks for a loaded zygote for each module of `modules` that has a test.
/// Runs each of its tests, in order, in a process that the zygote forks.
///
/// The path of each module starts at `root`. `folder` is the folder that the
/// run started in. See [`attach`](crate::attach).
///
/// The zygote loads the module once. When the load leaves a Python thread
/// alive, a file descriptor or a shared mapping, each test's process loads the
/// module again. `each` takes what each test's process gives.
///
/// When a module stops before its tests, `each` takes it once, with its error,
/// the error of each thread that its load took, and its tests, and no test of
/// it runs. A module stops when it gives `Started::Stopped`: see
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
/// Before each load and each test, `hand` asks whether purba's signal handler
/// kept an interrupt. Once it did, `each` takes each test left, of each module
/// left, as unreached. Nothing further loads or runs. When the interrupt lands
/// in a load, `each` takes no project error of the load.
///
/// A panic that crosses the load of a module or the run of a test gives that
/// module or that test an internal error.
///
/// A stock that the `restore` of a case left changed or unchecked blocks each
/// later test that takes it, in this module and in each later one. `each`
/// takes such a test as blocked, with words that name the case.
#[expect(
    clippy::disallowed_methods,
    reason = "hand is the one call of another part for a run, and it steps each zygote"
)]
pub fn hand<T: Clone + Display, B>(
    root: &Path,
    folder: &Path,
    modules: Vec<(Module, Vec<Test<T>>)>,
    mut each: impl FnMut(Handed<T>) -> ControlFlow<B>,
) -> ControlFlow<B> {
    crate::attach(root, folder, |purba: &Purba<'_>| {
        // PROTOTYPE (#1808): see `turn::second`. It covers each load too.
        let _reading = crate::turn::Reading::start();
        let mut blocked = Vec::new();
        // PROTOTYPE (#1903): a holder outlives a load, so the modules live as long as the run.
        let (modules, tests): (Vec<Module>, Vec<Vec<Test<T>>>) = modules
            .into_iter()
            .filter(|(_, tests)| !tests.is_empty())
            .unzip();
        crate::holder::start(purba.py, root, &modules);
        let _holders = crate::holder::Holders;
        for (index, (module, tests)) in modules.iter().zip(tests).enumerate() {
            crate::holder::at(index);
            let path = module.path.clone();
            match purba.zygote(module) {
                Started::Loaded(mut zygote, threads) => {
                    // PROTOTYPE: an interrupted load gives no line, so its text goes alone.
                    if let Some(text) = zygote.wrote_as_it_loaded() {
                        each(Handed::Wrote(text, false))?;
                    }
                    run(&mut zygote, path, threads, tests, &mut blocked, &mut each)?;
                }
                Started::Stopped(Stop {
                    error,
                    threads,
                    text,
                }) => {
                    each(Handed::Wrote(text, true))?;
                    each(Handed::Stopped {
                        path,
                        error,
                        threads,
                        tests: tests.into_iter().map(|test| test.id).collect(),
                    })?;
                }
                Started::Unreached => {
                    for test in tests {
                        each(Handed::Unreached(test.id))?;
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
#[expect(
    clippy::disallowed_methods,
    reason = "hand is the one call of another part for a run, and it steps each zygote"
)]
fn run<T: Clone + Display, B>(
    zygote: &mut Zygote,
    path: FromRoot,
    threads: Vec<Error>,
    tests: Vec<Test<T>>,
    blocked: &mut Vec<Changed>,
    each: &mut impl FnMut(Handed<T>) -> ControlFlow<B>,
) -> ControlFlow<B> {
    for error in threads {
        each(Handed::LoadThread(path.clone(), error))?;
    }
    // PROTOTYPE (#1802): up to N tests are asked ahead. Each is read in the
    // order of the tests, from slot k mod N, where k counts the asks that
    // reached the zygote. A stock that a case leaves blocks no test asked
    // before its outcome came.
    let n = crate::zygote::slots();
    // PROTOTYPE: read, and so remove, the zygote's names of the stock tests at any N.
    let _ = zygote.takes_stock("");
    let ahead = std::env::var("PURBA_PROTO_AHEAD")
        .ok()
        .and_then(|ahead| ahead.parse().ok())
        .unwrap_or(if n == 1 { 1 } else { 64 });
    let mut tests = tests.into_iter().peekable();
    let mut flight: std::collections::VecDeque<(Test<T>, Asked, usize)> =
        std::collections::VecDeque::new();
    let mut sent = 0usize;
    // PROTOTYPE: a crude walk of the run's folder after each case that purba
    // reads. When a file changed, purba lets the cases in flight end, runs each
    // case read since the last clean walk again, alone, between two walks, and
    // charges the case that changes the file again; else each of them.
    let walking = std::env::var_os("PURBA_PROTO_WALK").is_some();
    let mut before = walking.then(walk);
    let mut since: Vec<Rerun> = Vec::new();
    let mut charging = false;
    loop {
        // PROTOTYPE: purba asks ahead past N, so that a place that a case left
        // takes the next test while purba still reads a slow case before it.
        while flight.len() < ahead && !charging {
            // PROTOTYPE: a test that takes a stock runs alone. purba asks it once
            // each case before it is taken, and asks no other until it is taken.
            let alone = |test: &Test<T>| n > 1 && zygote.takes_stock(&test.function);
            if flight.back().is_some_and(|(test, _, _)| alone(test)) {
                break;
            }
            if !flight.is_empty() && tests.peek().is_some_and(|test| alone(test)) {
                break;
            }
            let Some(test) = tests.next() else { break };
            let asked = zygote.ask_test(&test.function, &test.marks(blocked));
            let slot = sent % n;
            if matches!(asked, Asked::Sent(Ok(_))) {
                sent += 1;
            }
            flight.push_back((test, asked, slot));
        }
        let Some((test, asked, slot)) = flight.pop_front() else {
            break;
        };
        if walking {
            since.push(Rerun {
                function: test.function.clone(),
                suppressions: test.suppressions.clone(),
                known_failure: test.known_failure.clone(),
                case: test.case.clone(),
            });
        }
        let gave = zygote.take(slot, asked, &test.function, &test.marks(blocked));
        crate::turn::prints(); // PROTOTYPE (#1808)
        match gave {
            Gave::Ran(Ran {
                result,
                suppressed,
                threads,
                changed,
                text,
            }) => {
                blocked.extend(changed.into_iter().map(|stock| stock.left_by(&test.id)));
                if !text.is_empty() {
                    each(Handed::Wrote(text, true))?;
                }
                each(Handed::Test(test.id.clone(), result, suppressed))?;
                for thread in threads {
                    each(match thread {
                        Thread::Test(error) => Handed::TestThread(test.id.clone(), error),
                        Thread::Load(error) => Handed::LoadThread(path.clone(), error),
                    })?;
                }
            }
            Gave::Blocked(words) => each(Handed::Blocked(test.id, words))?,
            Gave::Unreached => each(Handed::Unreached(test.id))?,
            Gave::Ended(End { error, named }) => {
                return each(Handed::Ended {
                    path,
                    error,
                    named,
                    tests: std::iter::once(test)
                        .chain(flight.into_iter().map(|(test, _, _)| test))
                        .chain(tests)
                        .map(|test| test.id)
                        .collect(),
                });
            }
        }
        if let Some(was) = before.as_ref()
            && !charging
        {
            if walk() == *was {
                since.clear();
            } else {
                charging = true;
            }
        }
        if charging && flight.is_empty() {
            let was = before.take().unwrap_or_default();
            let files = changed(&was, &walk());
            let mut charged = Vec::new();
            if since.len() > 1 {
                crate::zygote::QUIET.store(true, std::sync::atomic::Ordering::SeqCst);
                for rerun in &since {
                    let alone = walk();
                    let marks = crate::zygote::Marks {
                        suppressions: rerun
                            .suppressions
                            .iter()
                            .map(|(check, reason)| (*check, reason.as_str()))
                            .collect(),
                        known_failure: rerun.known_failure.as_deref(),
                        case: rerun.case.as_deref(),
                        blocked: &blocked[..],
                    };
                    let asked = zygote.ask_test(&rerun.function, &marks);
                    drop(zygote.take(0, asked, &rerun.function, &marks));
                    let again = walk();
                    if files.iter().any(|file| alone.get(file) != again.get(file)) {
                        charged.push(rerun.label());
                    }
                }
                crate::zygote::QUIET.store(false, std::sync::atomic::Ordering::SeqCst);
            }
            if charged.is_empty() {
                charged = since.iter().map(Rerun::label).collect();
            }
            eprintln!(
                "purba: PROTOTYPE walk: {} changed; charged: {}; ran again: {}",
                files
                    .iter()
                    .map(|file| file.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", "),
                charged.join(", "),
                if since.len() > 1 { since.len() } else { 0 }
            );
            since.clear();
            charging = false;
            before = Some(walk());
        }
    }
    ControlFlow::Continue(())
}

/// PROTOTYPE: what purba needs to run a case again for the walk.
struct Rerun {
    function: String,
    suppressions: Vec<(&'static str, String)>,
    known_failure: Option<String>,
    case: Option<String>,
}

impl Rerun {
    fn label(&self) -> String {
        self.case.as_ref().map_or_else(
            || self.function.clone(),
            |case| format!("{}[{case}]", self.function),
        )
    }
}

/// PROTOTYPE: each file under the run's folder, with its size and mtime.
fn walk() -> std::collections::BTreeMap<std::path::PathBuf, (u64, std::time::SystemTime)> {
    let mut seen = std::collections::BTreeMap::new();
    let mut folders = vec![std::path::PathBuf::from(".")];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            if [".purba", "__pycache__", ".git"]
                .iter()
                .any(|skip| name == *skip)
            {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                folders.push(entry.path());
            } else if let Ok(modified) = meta.modified() {
                seen.insert(entry.path(), (meta.len(), modified));
            }
        }
    }
    seen
}

/// PROTOTYPE: each file that differs between two walks.
fn changed(
    was: &std::collections::BTreeMap<std::path::PathBuf, (u64, std::time::SystemTime)>,
    now: &std::collections::BTreeMap<std::path::PathBuf, (u64, std::time::SystemTime)>,
) -> Vec<std::path::PathBuf> {
    was.keys()
        .chain(now.keys())
        .filter(|file| was.get(*file) != now.get(*file))
        .cloned()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}
