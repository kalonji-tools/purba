//! The watch of the steps of a load and of a case: which checks look at each
//! step, and in which order.

mod children;
mod descriptors;
mod filters;
mod ignored;
mod mappings;
mod paths;
mod tasks;
mod thread;
mod warning;

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use purba_assertion::{Loaded, Replaced};
use purba_errors::panic;
use pyo3::types::PyAnyMethods;
use pyo3::{Bound, Py, PyAny, PyResult, Python};

use crate::facts::{Facts, Line, Step};
use crate::step::Met;
use crate::{Error, LoadLets, error, interrupt, process, whence};

#[cfg(target_os = "linux")]
pub use children::adopted;
pub use children::{alive as living_children, end as end_children, mark};
pub use tasks::Tasks;
pub use thread::{Hook, hook};

/// A step of a case. [`Case::around`] runs one.
#[derive(Clone, Copy)]
pub enum CaseStep<'a, 'py> {
    /// The build of the inputs of the test whose `def` is at line `def`.
    Build { def: usize },
    /// The call of `test`, whose first expectation is at the line `before`.
    Call {
        test: &'a Bound<'py, PyAny>,
        before: usize,
    },
    /// purba reads what the call raised, which runs the `__str__` of a raise.
    Read,
    /// purba lets go of what the call raised.
    LetGo,
    /// The undo of the stocks.
    Undo,
}

/// The watch of the one module that a process loads, and of its test. It
/// decides no outcome. It keeps whether the load or the test left each thread
/// alive, the words of each warning and of what `CPython` ignored in the load, when
/// a suppression let them through, and the file of the load beside the pid of each
/// process that the load left alive.
pub struct Watch<'py> {
    py: Python<'py>,
    hook: &'static Py<Hook>,
    folders: &'py whence::Folders,
    owners: RefCell<Vec<(Py<PyAny>, Step)>>,
    last: Cell<Option<Step>>,
    warned_as_it_loaded: RefCell<Vec<String>>,
    ignored_as_it_loaded: RefCell<Option<String>>,
    left_by_load: RefCell<(String, Vec<libc::pid_t>)>,
}

impl<'py> Watch<'py> {
    /// A watch that saw nothing yet, and charges each thread through `hook`,
    /// which purba took. It names each file from the root of `folders`.
    pub const fn new(
        py: Python<'py>,
        hook: &'static Py<Hook>,
        folders: &'py whence::Folders,
    ) -> Self {
        Self {
            py,
            hook,
            folders,
            owners: RefCell::new(Vec::new()),
            last: Cell::new(None),
            warned_as_it_loaded: RefCell::new(Vec::new()),
            ignored_as_it_loaded: RefCell::new(None),
            left_by_load: RefCell::new((String::new(), Vec::new())),
        }
    }

    /// Runs `act` as the load of `file` in an interrupt window, and gives the
    /// module that it loaded, or `None` when the first interrupt landed before
    /// it. Also gives what the load met. The load takes the note of a panic, so
    /// no later test takes it. Each thread that the load leaves alive gets the
    /// load as its step. `lets` says which checks the module suppresses: that of a
    /// warning that no test expects, and that of an exception that `CPython`
    /// ignores. The watch keeps the words of what such a suppression let through.
    /// It always keeps the pid of each process that the load left alive.
    ///
    /// # Errors
    ///
    /// The error of `act`, of `sys.monitoring`, or of the comparison of the
    /// warning filters. A project error when `sys.monitoring` has no free id for the
    /// watch, before the load or after it. Also one when the module replaced a
    /// hook or the filters. Also one when the module, or the `__init__.py` of a
    /// package around it, led to a warning that the module does not suppress, and
    /// when `CPython` ignored an exception that the module does not suppress.
    ///
    /// # Panics
    ///
    /// Python lacks a function that the watch of the filters needs.
    pub fn load(
        &self,
        file: &Path,
        lets: LoadLets,
        act: impl FnOnce() -> Result<Loaded<'py>, Error>,
    ) -> (Result<Option<Loaded<'py>>, Error>, Met) {
        let py = self.py;
        let alive = self.alive();
        let recorder = warning::recorder(py);
        filters::begin(py, &file.to_string_lossy()).expect("purba watches the warning filters");
        let packages = file
            .ancestors()
            .skip(1)
            .map(|above| above.join("__init__.py"));
        let files = std::iter::once(file.to_path_buf()).chain(packages);
        recorder.set(warning::Stage::Load(
            files
                .map(|file| file.to_string_lossy().into_owned())
                .collect(),
        ));
        let (loaded, interrupted) = interrupt::starting(py, || {
            let loaded = paths::load(py, || {
                let loaded = act()?;
                recorder.collects(py).map_err(|err| error(&err))?;
                if let Some(replaced) = thread::replaced(py) {
                    return Err(Error::project(format!(
                        "[hook-replaced] the module replaced {} as it loaded, and {}",
                        replaced.what(),
                        Replaced::RULE
                    )));
                }
                if filters::load_ended(py).map_err(|err| error(&err))? {
                    return Err(Error::project(format!(
                        "[hook-replaced] the module replaced the warning filters as it loaded, \
                         and {}",
                        filters::RULE
                    )));
                }
                // Else what the load left in a cycle goes away in each test, and charges it.
                py.import("gc")
                    .and_then(|gc| gc.call_method0("collect"))
                    .map_err(|err| error(&err))?;
                Ok(loaded)
            })?;
            let warned: Vec<String> = warning::said(self.folders, &recorder.take())
                .into_iter()
                .map(|(_, words)| words)
                .collect();
            let ignored = ignored::take(py, self.folders, Some("as the file loaded"));
            let mut faults = Vec::new();
            if !warned.is_empty() && !lets.warnings {
                faults.push(format!("[unexpected-warning] {}", warned.join("; ")));
            }
            if let Some((_, words)) = &ignored
                && !lets.ignored_exceptions
            {
                faults.push(format!("[{}] {words}", ignored::CHECK));
            }
            if !faults.is_empty() {
                return Err(Error::project(faults.join("; ")));
            }
            self.warned_as_it_loaded.replace(warned);
            self.ignored_as_it_loaded
                .replace(ignored.map(|(_, words)| words));
            Ok(loaded)
        });
        let met = self.close(&alive, Step::Load, interrupted);
        let file = whence::from_root(self.folders, &file.to_string_lossy());
        self.left_by_load.replace((file, children::alive()));
        (loaded.transpose(), met)
    }

    pub fn load_left_a_process(&self) -> bool {
        !self.left_by_load.borrow().1.is_empty()
    }

    /// Ends each process that this one left alive and that outlives the wait, and gives
    /// their one line. It says which of them the load left.
    pub fn children(&self) -> Option<Line> {
        let left = children::end(self.py);
        let (file, by_load) = &*self.left_by_load.borrow();
        (!left.is_empty()).then(|| Line {
            check: Some("process-left-alive".to_owned()),
            words: children::words(&left, file, by_load),
            rows: None,
            charges: Step::Test,
            ends_replays: false,
        })
    }

    /// Takes the line of each task that the case left on its loop.
    pub fn tasks(&self) -> Vec<Line> {
        tasks::lines(self.py, self.folders)
    }

    /// Runs `act` as a case. `act` runs each step through [`Case::around`], and
    /// gives its result and whether the first interrupt landed before the call,
    /// in the call or in the undo after the call. Gives that result, and what
    /// the case met. Each thread that the case leaves alive gets the test as its
    /// step, unless it has one.
    pub fn case<T>(&self, act: impl FnOnce(&Case<'_, 'py>) -> (T, bool)) -> (T, Met) {
        let interrupt = interrupt::Window::open();
        let alive = self.alive();
        // Such as an exception of a fork hook, as this process started.
        drop(ignored::take(self.py, self.folders, None));
        let (gave, interrupted) = act(&Case {
            watch: self,
            interrupt,
            saw: RefCell::default(),
        });
        (gave, self.close(&alive, Step::Test, interrupted))
    }

    /// Ends the watch of a load or of a case, which began with the threads
    /// `before`, and gives what it met. Each later warning counts in no stage
    /// until the next step sets one. Gives `step` each thread that is alive now,
    /// was not in `before`, and has no step yet. `step` then ran last. Takes the
    /// note of a panic.
    fn close(&self, before: &[Py<PyAny>], step: Step, interrupted: bool) -> Met {
        // A load that stopped before the take of its warnings, and a case whose
        // build stopped, leave a stage set, and can leave warnings and ignored
        // exceptions kept.
        drop(warning::recorder(self.py).take());
        ignored::forget(step);
        let alive = self.alive();
        let mut owners = self.owners.borrow_mut();
        for thread in alive {
            let known = before.iter().any(|known| known.is(&thread))
                || owners.iter().any(|(owned, _)| owned.is(&thread));
            if !known {
                owners.push((thread, step));
            }
        }
        self.last.set(Some(step));
        Met {
            panic: panic::take(),
            interrupted,
        }
    }

    /// The threads other than the main one that are alive now, or none when
    /// Python could not list them.
    fn alive(&self) -> Vec<Py<PyAny>> {
        self.hook.get().others(self.py).unwrap_or_default()
    }

    /// Takes each line beside the outcome that the watch found since the last
    /// take: each exception that a thread raised, in the order threads raised
    /// them, as a line that charges the step that left the thread alive. A
    /// thread with no step charges the load or the test that ran last. Before
    /// any load or test, it takes nothing.
    pub fn lines(&self) -> Vec<Line> {
        let Some(last) = self.last.get() else {
            return Vec::new();
        };
        let owners = self.owners.borrow();
        self.hook
            .get()
            .take()
            .into_iter()
            .map(|raised| {
                let step = raised
                    .thread
                    .and_then(|thread| {
                        owners
                            .iter()
                            .find(|(owned, _)| owned.is(&thread))
                            .map(|&(_, step)| step)
                    })
                    .unwrap_or(last);
                of_a_thread(raised.text, step)
            })
            .collect()
    }

    /// Gives the line of each exception that `CPython` ignored since the undo of the case. An
    /// input that purba let go of gives one, and so does an `atexit` function that raised.
    pub fn ignored(&self) -> Option<Line> {
        let (_, words) = ignored::take(self.py, self.folders, Some("as its process ended"))?;
        Some(Line {
            check: Some(ignored::CHECK.to_owned()),
            words,
            rows: None,
            charges: Step::Test,
            ends_replays: false,
        })
    }

    /// Joins each thread of the test in an interrupt window, as [`Hook::join`]
    /// says. Gives the line of a test whose threads Python could not list.
    pub fn join(&self) -> Option<Line> {
        let (joined, landed) = interrupt::calling(self.py, || self.hook.get().join(self.py));
        match joined {
            Ok(Some(err)) if !landed => Some(of_a_thread(
                format!(
                    "purba cannot list the threads of the test: {}",
                    purba_kit::told(&err).text
                ),
                Step::Test,
            )),
            _ => None,
        }
    }
}

/// The watch of a case that runs, from before its first line of Python.
pub struct Case<'w, 'py> {
    watch: &'w Watch<'py>,
    interrupt: interrupt::Window,
    saw: RefCell<Facts>,
}

impl Case<'_, '_> {
    /// Runs `act` as `step`, with each check that looks at that step around it.
    pub fn around<R>(&self, step: CaseStep<'_, '_>, act: impl FnOnce() -> R) -> R {
        let py = self.watch.py;
        let recorder = warning::recorder(py);
        let mut paths = None;
        match step {
            CaseStep::Build { def } => {
                filters::case(def);
                recorder.set(warning::Stage::Build);
            }
            CaseStep::Call { test, before } => {
                let code = test.getattr("__code__").ok();
                filters::runs(code.as_ref().map(|code| code.clone().unbind()));
                recorder.set(warning::Stage::Call(
                    code.as_ref().map(|code| code.clone().unbind()),
                ));
                paths = Some(paths::Watch::start(py, code.as_ref(), before));
            }
            // The warning of a `__str__` is not the test's.
            CaseStep::Read => recorder.set(warning::Stage::Off),
            // A file that the frames of a raise left open still warns.
            CaseStep::LetGo => recorder.set(warning::Stage::Call(None)),
            CaseStep::Undo => recorder.set(warning::Stage::Undo),
        }
        let gave = act();
        if let Some(paths) = paths {
            filters::runs(None);
            self.saw.borrow_mut().path = paths.finish(py);
        }
        let by_fixtures = matches!(step, CaseStep::Build { .. } | CaseStep::Undo);
        if let Some(words) = filters::end_step(py, by_fixtures) {
            self.keeps(vec![("hook-replaced", words)]);
        }
        if matches!(step, CaseStep::Undo) {
            let ignored = ignored::take(py, self.watch.folders, None);
            let mut saw = self.saw.borrow_mut();
            saw.warned = warning::said(self.watch.folders, &recorder.take());
            saw.ignored = ignored.into_iter().collect();
        }
        gave
    }

    /// Keeps `faults` as faults of the form of the case, each by the name of its
    /// check, after those that it holds. The first fault of a case gives its line.
    pub fn keeps(&self, faults: Vec<(&'static str, String)>) {
        let faults = faults
            .into_iter()
            .map(|(check, words)| (check.to_owned(), words));
        self.saw.borrow_mut().form.extend(faults);
    }

    /// Whether the first interrupt landed since the case began.
    pub fn interrupted(&self) -> bool {
        self.interrupt.kept()
    }

    /// Takes each fact that the watch saw of the case: the faults of the form and of
    /// the paths, the words of each warning and of what `CPython` ignored in the case,
    /// and those of the load that a suppression let through. Each other fact is empty.
    pub fn saw(&self) -> Facts {
        let mut saw = self.saw.take();
        saw.loaded
            .clone_from(&self.watch.warned_as_it_loaded.borrow());
        if let Some(words) = &*self.watch.ignored_as_it_loaded.borrow() {
            saw.ignored.insert(0, (0, words.clone()));
        }
        saw
    }
}

/// Says that fixtures calls `function` next, which a line names as `name`. Each
/// warning of the build or of the undo names it, until fixtures calls the next one
/// or the stage changes. The code of a class is the code of its `__init__`. An
/// `__init__` that `dataclass` wrote has no line in a file, so its class gives no code.
/// An edit by hand of the warning filters names the function that fixtures called
/// before.
///
/// # Errors
///
/// A signal handler raised, or Python could not compare the warning filters.
pub fn calls(py: Python<'_>, name: String, function: &Bound<'_, PyAny>) -> PyResult<()> {
    let code = code_of(function);
    filters::calls(py, code.as_ref())?;
    warning::recorder(py).calls(name, code.map(Bound::unbind), Vec::new());
    Ok(())
}

/// Says that fixtures calls the fingerprint `function` next, or compares two that it
/// gave, around a reading. A line names it as `name`. Until [`printed`], each warning
/// names it, but in a thread that runs already. A change of the warning filters still
/// names the test.
///
/// # Errors
///
/// Python could not list the threads, or a signal handler raised meanwhile.
pub fn prints(py: Python<'_>, name: String, function: &Bound<'_, PyAny>) -> PyResult<()> {
    let beside = hook(py)?.get().others(py)?;
    warning::recorder(py).calls(name, code_of(function).map(Bound::unbind), beside);
    Ok(())
}

/// Says that the test goes on, after the fingerprints before or after a reading.
pub fn printed(py: Python<'_>) {
    warning::recorder(py).returned();
}

/// The code of `function` when it has a line in a file, or of the `__init__` of a
/// class.
fn code_of<'py>(function: &Bound<'py, PyAny>) -> Option<Bound<'py, PyAny>> {
    function
        .getattr("__code__")
        .or_else(|_| function.getattr("__init__")?.getattr("__code__"))
        .ok()
        .filter(|code| {
            code.getattr("co_filename")
                .and_then(|file| file.extract::<String>())
                .is_ok_and(|file| !file.starts_with('<'))
        })
}

/// Says that the statement, the entry of a `with` or the reading at `line` of the
/// test ended, and puts back the warning filters that a library changed in it. Gives
/// the words of the first change of the filters that it refuses.
///
/// # Errors
///
/// A signal handler raised, or Python could not compare the warning filters.
pub fn passed(py: Python<'_>, line: usize) -> PyResult<Option<String>> {
    filters::passed(py, line)
}

/// The line of `words` about a thread, which charges `step`.
const fn of_a_thread(words: String, step: Step) -> Line {
    Line {
        check: None,
        words,
        rows: None,
        charges: step,
        ends_replays: false,
    }
}

/// What this process held as it started: before it loaded the module, and
/// before it built the inputs of its test when it runs one.
static STARTED: Mutex<Held> = Mutex::new(Held {
    descriptors: None,
    mappings: None,
});

/// In a first holder: each library then meets the filters that it meets in a load, and a
/// warning that it shows is a write.
pub fn holds(py: Python<'_>) -> PyResult<()> {
    warning::recorder(py);
    filters::begin(py, "")
}

/// Whether a thread of this process raised since the last look.
pub fn a_thread_raised(py: Python<'_>) -> bool {
    thread::taken(py).is_some_and(|hook| !hook.get().take().is_empty())
}

/// Notes what this process holds as it starts, which [`shares`] compares with
/// what it holds later. It also marks this process, as [`mark`] says.
pub fn start() {
    mark(true);
    filters::start();
    let now = Held::now();
    *STARTED.lock().unwrap_or_else(PoisonError::into_inner) = now;
}

/// Whether a process that this one forks cannot stand for it: a Python thread
/// other than the main one is alive, and a fork keeps only the thread that
/// called it; or this one holds a file descriptor or a shared mapping that it
/// lacked at [`start`], and a fork shares it.
///
/// # Errors
///
/// Python could not list the threads.
pub fn shares(py: Python<'_>) -> PyResult<bool> {
    let threaded = match thread::taken(py) {
        Some(hook) => !hook.get().others(py)?.is_empty(),
        None => false,
    };
    Ok(threaded
        || STARTED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .grew(&Held::now()))
}

/// Says that the case on this thread reached its first expectation, which ends
/// the watch of its paths. Gives what [`shares`] gives.
///
/// # Errors
///
/// Python could not list the threads.
pub fn reached_expectation(py: Python<'_>) -> PyResult<bool> {
    paths::stop();
    shares(py)
}

/// Names the first that a case replaced of these: a hook of the process, and the
/// events of the watch of the paths. A hook counts also when a fixture replaced it.
/// The events count since the call began. Gives `None` when the case replaced none.
pub fn replaced(py: Python<'_>) -> Option<Replaced> {
    thread::replaced(py).or_else(paths::replaced)
}

/// What a process holds that each process it forks shares: its file
/// descriptors and its shared mappings. A list is `None` when it did not read.
struct Held {
    descriptors: Option<Vec<descriptors::Descriptor>>,
    mappings: Option<Vec<mappings::Mapping>>,
}

impl Held {
    /// What this process holds now, but for the terminal of a debugger, which purba opened.
    fn now() -> Self {
        let descriptors = descriptors::listed().map(|mut listed| {
            listed.retain(|&(fd, ..)| !process::given(fd));
            listed
        });
        Self {
            descriptors,
            mappings: mappings::listed(),
        }
    }

    /// Whether `now` holds a descriptor or a mapping that `self` lacks.
    fn grew(&self, now: &Self) -> bool {
        grew(self.descriptors.as_deref(), now.descriptors.as_deref())
            || grew(self.mappings.as_deref(), now.mappings.as_deref())
    }
}

/// Whether `now` holds an item that `before` lacks: for a descriptor, a new
/// number or a number that reaches another file; for a mapping, new addresses
/// or addresses that map another file. A list that did not read counts as one
/// that holds a new item.
fn grew<T: PartialEq>(before: Option<&[T]>, now: Option<&[T]>) -> bool {
    match (before, now) {
        (Some(before), Some(now)) => now.iter().any(|held| !before.contains(held)),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::descriptors::Descriptor;
    use super::mappings::Mapping;
    use super::{Held, grew};

    /// Whether `now` holds an item that `before` lacks, where both lists read.
    fn new<T: PartialEq>(before: &[T], now: &[T]) -> bool {
        grew(Some(before), Some(now))
    }

    #[test]
    fn a_list_that_did_not_read_counts_as_one_that_holds_a_new_item() {
        let read = || Held {
            descriptors: Some(Vec::new()),
            mappings: Some(Vec::new()),
        };
        let no_descriptors = || Held {
            descriptors: None,
            ..read()
        };
        let no_mappings = || Held {
            mappings: None,
            ..read()
        };
        assert!(
            no_descriptors().grew(&read()),
            "a first list of descriptors that did not read counts as one that holds a new one"
        );
        assert!(
            read().grew(&no_descriptors()),
            "a later list of descriptors that did not read counts as one that holds a new one"
        );
        assert!(
            no_mappings().grew(&read()),
            "a first list of mappings that did not read counts as one that holds a new one"
        );
        assert!(
            read().grew(&no_mappings()),
            "a later list of mappings that did not read counts as one that holds a new one"
        );
        assert!(
            !read().grew(&read()),
            "lists that read and hold the same items hold no new one"
        );
    }

    #[test]
    fn a_descriptor_that_the_first_list_lacks_was_opened() {
        let before: [Descriptor; 1] = [(3, 1, 10)];
        assert!(
            new(&before, &[(3, 1, 10), (4, 1, 11)]),
            "descriptor 4 is new"
        );
        assert!(
            new(&before, &[(3, 1, 10), (5, 1, 10)]),
            "descriptor 5 opens the same file again, with an offset of its own"
        );
        assert!(
            new(&before, &[(3, 1, 12)]),
            "descriptor 3 now reaches another file, so it was opened again"
        );
        assert!(
            new(&before, &[(3, 2, 10)]),
            "descriptor 3 now reaches a file on another device, so it was opened again"
        );
        assert!(
            new(&[(3, 1, 10), (4, 1, 11)], &[(5, 1, 12)]),
            "descriptor 5 is new, though the later list is shorter"
        );
        assert!(
            !new(&before, &[(3, 1, 10)]),
            "the same list holds nothing new"
        );
        assert!(!new(&before, &[]), "a closed descriptor is nothing new");
    }

    #[test]
    fn a_mapping_that_the_first_list_lacks_was_made() {
        let first: [Mapping; 1] = [(0x1000, 0x2000, 1, 7)];
        assert!(
            new(&first, &[(0x1000, 0x3000, 1, 7)]),
            "a mapping that grew counts"
        );
        let two: [Mapping; 2] = [(0x1000, 0x2000, 1, 7), (0x5000, 0x6000, 1, 8)];
        assert!(
            !new(&two, &[(0x5000, 0x6000, 1, 8)]),
            "a list that lost one mapping and kept another holds no new mapping"
        );
    }
}
