//! Command: reads the arguments, finds the root, lends the parse of each test
//! file under the path they name to selection and assertion, starts a run, and
//! returns reporting's exit code.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{self, Write};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use purba_config::{CommandLine, FromRoot, Level, MachineFile, Resolved, Seconds, Walk};
use purba_execution::{CASES_AT_ONCE, Dials, Handed, Module, RANDOM_SEED, TIMEOUT, Test};
use purba_reporting::{
    PASSED_OUTPUT, PASSED_OUTPUT_OF_THE_MACHINE, PASSED_OUTPUT_OF_THE_PROJECT, Rerun,
};
use purba_selection::{Query, Reached, Selected, Stop, TestId, Unnamed, Unparsed};

/// Each module of a run, beside the tests that execution runs in it.
type ToRun = Vec<(Module, Vec<Test<TestId>>)>;

/// Why a run did not finish.
#[derive(Debug)]
pub enum Error {
    /// The arguments are more than one query, or name one flag twice.
    Usage,
    /// The query does not parse, its aliases do not expand, or a file of `@`
    /// cannot be read or holds no query.
    Query(Unparsed),
    /// The words of each error of the flags and of the `PURBA_*` variables,
    /// sorted by the name of each.
    Environment(Vec<String>),
    /// The tester gave a seed, and the query reads `.purba/failed.q`, which a
    /// run with another seed wrote.
    Replaced { holds: u32, given: u32 },
    /// The working folder cannot be read.
    Folder(io::Error),
    /// No `pyproject.toml` on the walk up from the working folder holds
    /// `[tool.purba]`. It names where to add it.
    NoRoot(Place),
    /// A term of the query names nothing that purba read.
    Unnamed(Unnamed),
    /// stdout takes no write, so no report exists.
    Write(io::Error),
    /// stdout refused a write of the report. `code` is the exit code of what
    /// the run met by then: 125 after an internal error, and 3 otherwise.
    Refused { error: io::Error, code: u8 },
    /// An interrupt came before selection ended, so no count exists.
    Interrupted,
    /// `.purba/failed.q` cannot be written after a run with a failure. `code`
    /// is the exit code of what the run met: 125 after an internal error, and
    /// 3 otherwise.
    Unwritten { error: io::Error, code: u8 },
    /// `.purba/failed.q` cannot be removed after a run with no failure. `code`
    /// is that of [`Error::Unwritten`].
    Unremoved { error: io::Error, code: u8 },
}

/// The file of the failures of the last run, from the root.
const FAILED: &str = ".purba/failed.q";

/// The seed of the run that wrote [`FAILED`], if it had one. Below it stands the
/// seed of each interrupted run that read that file under a seed of its own.
const SEEDS: &str = ".purba/failed.seed";

/// Where the walk up from the working folder says to add `[tool.purba]`, by
/// its path from the working folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// The nearest `pyproject.toml` that holds `[project]`.
    Project(PathBuf),
    /// The folder that holds `.git`, or the working folder when the walk met
    /// neither.
    Folder(PathBuf),
}

impl From<purba_reporting::Refused> for Error {
    fn from(purba_reporting::Refused { error, code }: purba_reporting::Refused) -> Self {
        Self::Refused { error, code }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage => write!(
                formatter,
                "usage: purba [{} <number>] [{} <number>s] [{} <number>] [{}] [<query>]",
                RANDOM_SEED.name(),
                TIMEOUT.name(),
                CASES_AT_ONCE.name(),
                PASSED_OUTPUT.name()
            ),
            Self::Replaced { holds, given } => write!(
                formatter,
                "{FAILED} holds the failures of another run, with --random-seed {holds}, not \
                 {given}: pass --random-seed {holds} to run those, or give the id of a test in \
                 place of @{FAILED} to keep {given}"
            ),
            Self::Query(why) => write!(formatter, "{why}"),
            Self::Environment(lines) => write!(formatter, "{}", lines.join("; ")),
            Self::Folder(error) => write!(formatter, "cannot read the working folder: {error}"),
            Self::NoRoot(place) => {
                write!(formatter, "no pyproject.toml holds [tool.purba]; ")?;
                match place {
                    Place::Project(file) => write!(formatter, "add it to {}", file.display()),
                    Place::Folder(folder) => {
                        write!(formatter, "add one with it to {}", folder.display())
                    }
                }
            }
            Self::Unnamed(why) => write!(formatter, "{why}"),
            Self::Write(error) | Self::Refused { error, .. } => {
                write!(formatter, "cannot write to stdout: {error}")
            }
            Self::Interrupted => write!(
                formatter,
                "an interrupt stopped the run before selection ended"
            ),
            Self::Unwritten { error, .. } => write!(formatter, "cannot write {FAILED}: {error}"),
            Self::Unremoved { error, .. } => write!(formatter, "cannot remove {FAILED}: {error}"),
        }
    }
}

impl Error {
    /// The exit code of the run that the error stops: 130 after an interrupt,
    /// the `code` of a refused write of stdout, or of a refused write or
    /// removal of `.purba/failed.q`, and 3 for each other error. `die` ends
    /// purba by the signal of an interrupt at exit, whatever the code.
    #[must_use]
    pub const fn code(&self) -> u8 {
        match self {
            Self::Interrupted => 130,
            Self::Refused { code, .. }
            | Self::Unwritten { code, .. }
            | Self::Unremoved { code, .. } => *code,
            _ => 3,
        }
    }

    /// The lines that purba writes to stderr for the error, each as an
    /// invocation error: one for each error of the flags and of the `PURBA_*`
    /// variables, none after an interrupt, and one otherwise.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        let line = |words: &dyn fmt::Display| format!("purba: invocation error: {words}");
        match self {
            Self::Interrupted => Vec::new(),
            Self::Environment(lines) => lines.iter().map(|words| line(words)).collect(),
            other => vec![line(other)],
        }
    }
}

/// What purba starts itself again with, so that the order of a set follows the
/// seed of the run.
#[derive(Debug, PartialEq, Eq)]
pub struct SecondStart {
    /// `PYTHONHASHSEED`, by which Python orders a set of strings.
    pub hash_seed: u32,
    /// The seed that purba drew, where the tester gave none.
    pub drawn: Option<u32>,
}

/// The second start of the run of `arguments` under `variables`.
///
/// Gives `None` where `PYTHONHASHSEED` already fixes the order of a set, and
/// where [`run`] refuses a flag or a variable.
/// <https://docs.python.org/3.12/using/cmdline.html#envvar-PYTHONHASHSEED>
#[must_use]
pub fn second_start(
    arguments: &[String],
    variables: &[(OsString, OsString)],
) -> Option<SecondStart> {
    let fixed = variables
        .iter()
        .any(|(name, value)| name == "PYTHONHASHSEED" && !value.is_empty() && value != "random");
    if fixed {
        return None;
    }
    let given = given(arguments, variables).ok()?.seed;
    let drawn = given.is_none().then(draw);
    Some(SecondStart {
        hash_seed: given.or(drawn)?,
        drawn,
    })
}

/// A new seed. Rust takes the keys of a hasher from the operating system:
/// <https://github.com/rust-lang/rust/blob/69d1f356e/library/std/src/hash/random.rs#L67-L75>
fn draw() -> u32 {
    let [a, b, c, d, ..] = RandomState::new().build_hasher().finish().to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}

/// Runs the tests that the query of `arguments` names, and returns the exit
/// code that reporting renders.
///
/// With no query, it runs each test file under the root. `arguments` is
/// `sys.argv`, so it starts with the name of the script. The working folder is
/// the folder of the process. `drawn` is the seed that the first start of purba
/// drew, if any.
///
/// The line of each error found before the run, such as a folder that stage
/// one cannot read, a module that does not parse or a test that selection
/// refuses, prints before any test runs, in the order of the paths.
///
/// # Errors
///
/// Each stops the run. In the order the run meets them:
///
/// - The working folder cannot be read.
/// - The arguments are more than one query, or name one flag twice.
/// - The query does not parse.
/// - A `PURBA_*` variable is near one that purba reads, or
///   `PURBA_IMPLICIT_ROOT` holds a value other than `1`, `0` or nothing, or
///   `--random-seed` or `PURBA_RANDOM_SEED` gives no seed.
/// - `out` is an error.
/// - No `pyproject.toml` on the walk up from the working folder holds
///   `[tool.purba]`, and `PURBA_IMPLICIT_ROOT` is not `1`.
/// - The query reads `.purba/failed.q`, and a run with another seed than the one
///   that the tester gives wrote it.
/// - A call of the query names no alias, hands an alias the wrong count of
///   arguments, or nests deeper than 255 levels as the aliases expand.
/// - A file of `@` cannot be read from the root, its text does not parse, or
///   its text holds `@`.
/// - An id of the query names no test file.
/// - An interrupt comes before selection ends.
/// - A term of the query names nothing that purba read.
/// - `out` refuses a write.
/// - After the last test, `.purba/failed.q` cannot be written or removed.
///
/// Only a refused write and the last error come once the tests start, and no
/// test runs after a refused write. The last error prints no count, but the
/// command that repeats the run.
///
/// # Panics
///
/// In a build with the feature `fault`, when `PURBA_FAULT` is `command`.
pub fn run(
    arguments: &[String],
    drawn: Option<u32>,
    out: io::Result<impl Write>,
) -> Result<u8, Error> {
    let folder = std::env::current_dir().map_err(Error::Folder)?;
    let variables: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    run_with(
        arguments,
        &folder,
        &variables,
        drawn,
        out,
        purba_assertion::rewrite,
    )
}

/// [`run`] from the working folder `folder`, with `variables` in place of the
/// variables of the process, and `rewrite` in place of assertion's rewrite of
/// the facts of each module, so that a test can run in its own folder, set its
/// own variables, and put a signal inside the rewrite.
///
/// # Errors
///
/// Those of [`run`], save the working folder's.
///
/// # Panics
///
/// Where [`run`] panics.
#[doc(hidden)]
pub fn run_with(
    arguments: &[String],
    folder: &Path,
    variables: &[(OsString, OsString)],
    drawn: Option<u32>,
    out: io::Result<impl Write>,
    rewrite: impl Fn(&purba_parsing::Facts<'_>, &[&str]) -> purba_assertion::Rewrite,
) -> Result<u8, Error> {
    if cfg!(feature = "fault")
        && std::env::var_os("PURBA_FAULT").is_some_and(|setting| setting == "command")
    {
        panic!("PURBA_FAULT=command");
    }
    let asked = given(arguments, variables)?;
    let typed = asked.repeated();
    let (query, given) = (asked.query.as_ref(), asked.seed);
    let seed = given.or(drawn).unwrap_or_else(draw);
    let mut report = purba_reporting::Report::new(out.map_err(Error::Write)?);
    // An implicit root has no project's file, so its table of dials is empty
    // and no dial refuses it. Its notice prints once selection ends.
    let mut notice = None;
    let (root, (file, settings)) = match purba_config::walk(folder) {
        Walk::Found { file, settings } => (file.folder, (file.path, settings)),
        Walk::Unread { file, words } => return refused(vec![(file, vec![words])], report),
        Walk::Missing {
            project,
            git,
            start,
        } => {
            let (place, step) = match (project, git) {
                (Some(project), _) => (Place::Project(project.path), Step::Project(project.folder)),
                (None, Some(git)) => (Place::Folder(git.path), Step::Git(git.folder)),
                (None, None) => (Place::Folder(PathBuf::from(".")), Step::Working(start)),
            };
            if !asked.implicit {
                return Err(Error::NoRoot(place));
            }
            notice = Some(step.line(home(variables).as_deref()));
            (step.into_folder(), Default::default())
        }
    };
    let settled = match settled(&root, &file, settings, variables) {
        Ok(settled) => settled,
        Err(errors) => return refused(errors, report),
    };
    report.show_hidden(
        asked
            .passed_output
            .value
            .or(settled.passed)
            .unwrap_or(false),
    );
    let reruns = query.is_some_and(|query| {
        purba_selection::files_read(query, &settled.dials)
            .iter()
            .any(|file| is_failed(&root, file))
    });
    let seeds = if reruns { seeds(&root) } else { Vec::new() };
    if let (Some(given), Some(&holds)) = (given, seeds.first())
        && !seeds.contains(&given)
    {
        return Err(Error::Replaced { holds, given });
    }
    let mut reached = match purba_selection::reach(&root, query, &settled.dials) {
        Ok(reached) => reached,
        Err(Stop::Query(why)) => return Err(Error::Query(why)),
        Err(Stop::Unnamed(why)) => return Err(Error::Unnamed(why)),
        Err(Stop::Platform(errors)) => return refused(vec![(file, errors)], report),
    };
    let modules = before_the_run(
        &root,
        &mut reached,
        notice.as_deref(),
        &mut report,
        &rewrite,
    )?;
    let ran = hand(
        &root,
        folder,
        settled.pythonpath.clone(),
        asked.dials(seed, &settled),
        modules,
        &mut reached,
        &mut report,
    )?;
    for (path, error) in reached.unused() {
        report.error_beside(&path.display(), &path.display(), &error)?;
    }
    for error in reached.unused_tags() {
        report.error(&file.display(), &error)?;
    }
    let mut rerun = Rerun {
        file: Some(FAILED),
        typed: &typed,
        seed: ran.then_some(seed),
    };
    // An interrupted run leaves the failures of the run before it.
    if purba_execution::interrupted() {
        if ran && !seeds.is_empty() && !seeds.contains(&seed) {
            // The command that this run prints reads the file under this seed.
            // Where the file takes no write, purba refuses that command, and
            // its line says how to go on.
            drop(add_seed(&root, seed));
        }
        rerun.file = None;
        return Ok(report.finish_with_rerun(&rerun)?);
    }
    if let Err(error) = record(&root, report.failures(), rerun.seed, report.stopped_code()) {
        report.rerun_typed(&rerun)?;
        return Err(error);
    }
    Ok(report.finish_with_rerun(&rerun)?)
}

/// Whether `file`, a path from `root`, is `.purba/failed.q`.
fn is_failed(root: &Path, file: &str) -> bool {
    let real = |path: &str| root.join(path).canonicalize().ok();
    real(file).is_some_and(|file| Some(file) == real(FAILED))
}

/// The seeds of the failures under `root`, first that of the run that wrote
/// them. Gives none where that run had no seed, or a tester wrote the file.
fn seeds(root: &Path) -> Vec<u32> {
    fs::read_to_string(root.join(SEEDS))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| line.parse().ok())
        .collect()
}

/// Adds `seed` to the seeds of the failures under `root`.
///
/// # Errors
///
/// The file cannot be written.
fn add_seed(root: &Path, seed: u32) -> io::Result<()> {
    let mut file = fs::OpenOptions::new().append(true).open(root.join(SEEDS))?;
    writeln!(file, "{seed}")
}

/// `argument` as a shell reads it back. The characters that need no quotes are
/// those of Python's `shlex.quote`:
/// <https://github.com/python/cpython/blob/v3.14.4/Lib/shlex.py#L320-L337>
fn quoted(argument: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "@%+=:,./-_".contains(c);
    if !argument.is_empty() && argument.chars().all(plain) {
        argument.to_owned()
    } else {
        format!("'{}'", argument.replace('\'', r"'\''"))
    }
}

/// Writes `failures` under `root` as one query to `.purba/failed.q`, beside a
/// `.gitignore` of `*`, and the `seed` of the run beside it, or removes both
/// files when there is no failure. `code` is the exit code of a run that the
/// error of either stops.
///
/// The old seed goes first and the new one comes last, so a run that ends in
/// between leaves failures with no seed, which purba runs under each seed.
///
/// # Errors
///
/// A file, or its folder, cannot be written or removed.
fn record(root: &Path, failures: &[String], seed: Option<u32>, code: u8) -> Result<(), Error> {
    let (file, seeds) = (root.join(FAILED), root.join(SEEDS));
    if failures.is_empty() {
        return remove(&seeds)
            .and_then(|()| remove(&file))
            .map_err(|error| Error::Unremoved { error, code });
    }
    let folder = root.join(".purba");
    fs::create_dir_all(&folder)
        .and_then(|()| fs::write(folder.join(".gitignore"), "*\n"))
        .and_then(|()| remove(&seeds))
        .and_then(|()| fs::write(&file, format!("{}\n", purba_selection::any_of(failures))))
        .and_then(|()| seed.map_or(Ok(()), |seed| fs::write(&seeds, format!("{seed}\n"))))
        .map_err(|error| Error::Unwritten { error, code })
}

/// Removes `file`, if it is there.
fn remove(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Takes each test file that the query of `reached` reaches in turn, by its
/// path from `root`: parses it, selects its tests and rewrites it, and drops
/// its tree before it reads the next. It gives each rewritten module, which
/// the run hands execution. Once selection ends for every file, it
/// checks that each term of the query names something. Then it prints the
/// `notice` of an implicit root, if any, and the line that counts the files
/// that the platform left out, if any. Then it prints, in the order of the
/// paths, the line of each folder that stage one cannot read, of each folder or
/// test file whose path no id can hold, and of each error that a file met
/// before the run. The error of one file or folder stops only that one.
///
/// # Errors
///
/// An interrupt came before selection ended, a term of the query names
/// nothing, or `report` refused a write.
fn before_the_run(
    root: &Path,
    reached: &mut Reached,
    notice: Option<&str>,
    report: &mut purba_reporting::Report<impl Write>,
    rewrite: &impl Fn(&purba_parsing::Facts<'_>, &[&str]) -> purba_assertion::Rewrite,
) -> Result<ToRun, Error> {
    let files = reached.files().files.clone();
    if files.is_empty() {
        not_interrupted()?;
    }
    let mut before = Vec::with_capacity(files.len());
    for path in files {
        let stage = prepare(root, &path, reached, rewrite)?;
        before.push((path, stage));
    }
    reached.check().map_err(Error::Unnamed)?;
    if let Some(words) = notice {
        report.notice(words)?;
    }
    if let Some((system, files)) = reached.left_out() {
        report.left_out(system, files)?;
    }
    let mut unread = reached.unread().into_iter().peekable();
    let mut modules = Vec::new();
    for (path, stage) in before {
        while let Some((folder, error)) = unread.next_if(|(folder, _)| *folder < path) {
            report.error(&folder.display(), &error)?;
        }
        let shown = path.display();
        let (selected, rewritten) = match stage {
            Before::Stopped(error) => {
                report.error_beside(&shown, &shown, &error)?;
                continue;
            }
            Before::Selected(selected, rewritten) => (*selected, rewritten),
        };
        for line in selected.before_the_run() {
            match line {
                purba_selection::Before::Refused(refused) if !refused.blocked().is_empty() => {
                    report.error(refused.test(), &refused.error())?;
                    for case in refused.blocked() {
                        report.blocked(case, refused.cause())?;
                    }
                }
                purba_selection::Before::Refused(refused) => {
                    let test = refused.test();
                    report.case(
                        test,
                        &Err(refused.error()),
                        test.notices(),
                        test.suppressed(),
                        &[],
                    )?;
                }
                purba_selection::Before::NameNear(near) => {
                    report.error_beside(
                        &format_args!("{}::{}", near.path().display(), near.name()),
                        &near.path().display(),
                        &near.error(),
                    )?;
                }
                purba_selection::Before::Stray(stray) => {
                    let path = stray.path().display();
                    report.error_beside(&path, &path, &stray.error())?;
                }
            }
        }
        match rewritten {
            Found::Modules(found) => modules.extend(found),
            Found::NotRewritten(error, tests) => {
                report.stopped(&shown, &error, &[], None::<io::Empty>, &tests)?;
            }
        }
    }
    for (folder, error) in unread {
        report.error(&folder.display(), &error)?;
    }
    Ok(modules)
}

/// Hands each of `modules` to execution in one call, and reports what
/// execution hands on. The path of each module starts at `root`, and `folder`
/// is the folder that the run started in. Each load puts the folders of
/// `pythonpath` on `sys.path`. `dials` holds what the dials of execution set. `reached` judges
/// the suppressions of each test that ran. Gives whether the code of a module ran.
///
/// # Errors
///
/// `report` refused a write.
fn hand(
    root: &Path,
    folder: &Path,
    pythonpath: Vec<PathBuf>,
    dials: Dials,
    modules: ToRun,
    reached: &mut Reached,
    report: &mut purba_reporting::Report<impl Write>,
) -> Result<bool, Error> {
    let flow = purba_execution::hand(root, folder, pythonpath, dials, modules, |handed| {
        match handed {
            Handed::Test(test, result, suppressed) => {
                reached.judge(&test, &suppressed);
                report.case(
                    &test,
                    &result,
                    test.notices(),
                    test.suppressed(),
                    &suppressed.warnings,
                )
            }
            Handed::Stopped {
                path,
                error,
                threads,
                wrote,
                tests,
            } => report.stopped(&path.display(), &error, &threads, wrote, &tests),
            Handed::Ended {
                path,
                error,
                named,
                tests,
            } => report.ended(&path.display(), &error, named, &tests),
            Handed::ModuleLine(path, error) => {
                report.error_beside(&path.display(), &path.display(), &error)
            }
            Handed::TestLine(test, error) => report.error_beside(&test, &test, &error),
            Handed::Blocked(test, words) => report.blocked(&test, words),
            Handed::Wrote(wrote) => {
                let by_cpython = wrote.by_cpython;
                report.wrote(wrote, by_cpython)
            }
            Handed::LoadWrote {
                wrote,
                lined,
                interrupted,
            } => {
                let shows = wrote.by_cpython || interrupted;
                report.load_wrote(wrote, lined, shows)
            }
            Handed::Unreached(_) => {
                report.unreached();
                Ok(())
            }
        }
        .map_or_else(ControlFlow::Break, ControlFlow::Continue)
    });
    match flow {
        ControlFlow::Break(refused) => Err(refused.into()),
        ControlFlow::Continue(ran) => Ok(ran),
    }
}

/// Gives `Error::Interrupted` when purba's signal handler kept an interrupt.
fn not_interrupted() -> Result<(), Error> {
    if purba_execution::interrupted() {
        Err(Error::Interrupted)
    } else {
        Ok(())
    }
}

/// What the command line and the environment give a run.
#[derive(Debug)]
struct Given {
    /// The query as the tester typed it, and its parse.
    typed: Option<String>,
    query: Option<Query>,
    /// Whether a root may be implicit.
    implicit: bool,
    /// The seed that the tester gives.
    seed: Option<u32>,
    /// The time limit that the tester gives.
    limit: Resolved<Option<Seconds>>,
    /// The count of cases at once that the tester gives.
    cases: Resolved<Option<usize>>,
    /// The value of `passed-output`, where the command line or the environment sets it.
    passed_output: Resolved<Option<bool>>,
}

impl Given {
    /// What the dials of execution set for a run with `seed`, where `below` is what the files
    /// set.
    fn dials(&self, seed: u32, below: &Settled) -> Dials {
        Dials {
            seed,
            limit: self.limit.value.unwrap_or(below.limit),
            cases: self.cases.value.unwrap_or(below.cases),
        }
    }

    /// What the command that repeats an interrupted run repeats beside the seed: the query
    /// and each other flag that the tester typed, as a shell reads them.
    fn repeated(&self) -> String {
        let query = self.typed.as_deref().map(quoted);
        let limit = self
            .limit
            .value
            .filter(|_| self.limit.level == Level::CommandLine)
            .map(|limit| format!("{} {}s", TIMEOUT.name(), limit.get()));
        let cases = self
            .cases
            .value
            .filter(|_| self.cases.level == Level::CommandLine)
            .map(|cases| format!("{} {cases}", CASES_AT_ONCE.name()));
        let passed = (self.passed_output.level == Level::CommandLine)
            .then(|| PASSED_OUTPUT.name().to_owned());
        let parts: Vec<_> = [query, limit, cases, passed]
            .into_iter()
            .flatten()
            .collect();
        parts.join(" ")
    }
}

/// What `arguments`, after the script's name, and `variables` give.
///
/// # Errors
///
/// [`Error::Usage`], [`Error::Query`], or [`Error::Environment`] with the words
/// of each value that a flag or a variable refuses, and of each `PURBA_*`
/// variable near one that purba reads.
fn given(arguments: &[String], variables: &[(OsString, OsString)]) -> Result<Given, Error> {
    let arguments = arguments.get(1..).unwrap_or_default();
    let (line, mut queries) = CommandLine::new(
        arguments,
        &[RANDOM_SEED.name(), TIMEOUT.name(), CASES_AT_ONCE.name()],
        &[PASSED_OUTPUT.name()],
    );
    if line.repeats() || queries.len() > 1 {
        return Err(Error::Usage);
    }
    let typed = queries.pop();
    let query = typed
        .as_deref()
        .map(purba_selection::query)
        .transpose()
        .map_err(Error::Query)?;
    let environment = purba_config::Environment::new(variables.iter().cloned());
    let mut errors = environment.near(&[
        IMPLICIT_ROOT.name(),
        RANDOM_SEED.variable().name(),
        TIMEOUT.variable().name(),
        CASES_AT_ONCE.variable().name(),
        PASSED_OUTPUT.variable().name(),
    ]);
    let mut refuse = |mut words: Vec<String>| errors.append(&mut words);
    let implicit = environment.resolve(&IMPLICIT_ROOT).map_err(&mut refuse);
    let passed = line
        .resolve(&PASSED_OUTPUT, &environment)
        .map_err(&mut refuse);
    let seed = line
        .resolve(&RANDOM_SEED, &environment)
        .map_err(&mut refuse);
    let limit = line.resolve(&TIMEOUT, &environment).map_err(&mut refuse);
    let cases = line.resolve(&CASES_AT_ONCE, &environment).map_err(refuse);
    if let (Ok(implicit), Ok(seed), Ok(limit), Ok(cases), Ok(passed), true) =
        (implicit, seed, limit, cases, passed, errors.is_empty())
    {
        return Ok(Given {
            typed,
            query,
            implicit: implicit.value,
            seed: seed.value,
            limit,
            cases,
            passed_output: passed,
        });
    }
    // Each line starts with the name of its flag or of its variable.
    errors.sort();
    Err(Error::Environment(errors))
}

/// What the table `settings` under `[tool.purba]` sets, or the words of each error: of a dial,
/// then of a key that no dial owns, then of a folder.
fn dials(root: &Path, settings: toml::Table) -> Result<Settled, Vec<String>> {
    let mut gather = purba_config::Gather::new(purba_config::Project::new(settings));
    let dials = purba_selection::Dials {
        patterns: gather.take(&purba_selection::TEST_FILES),
        aliases: gather.take(&purba_selection::QUERIES),
        platform: gather.take(&purba_selection::PLATFORM),
        tags: gather.take(&purba_selection::TAGS),
    };
    gather.take(&purba_execution::NO_RANDOM_SEED);
    let limit = gather.take(&purba_execution::PROJECT_TIMEOUT);
    let cases = gather.take(&purba_execution::PROJECT_CASES_AT_ONCE);
    let passed = gather.take(&PASSED_OUTPUT_OF_THE_PROJECT);
    let folders = purba_assertion::folders(root, &gather.take(&purba_assertion::PYTHONPATH));
    match (gather.finish(dials), folders) {
        (Ok(dials), Ok(pythonpath)) => Ok(Settled {
            dials,
            pythonpath,
            limit,
            cases,
            passed,
        }),
        (dials, folders) => Err([dials.err(), folders.err()]
            .into_iter()
            .flatten()
            .flatten()
            .collect()),
    }
}

/// The dials that the files set.
struct Settled {
    /// Those of selection.
    dials: purba_selection::Dials,
    pythonpath: Vec<PathBuf>,
    limit: Seconds,
    /// `cases-at-once`.
    cases: usize,
    /// `passed-output`, where a file sets it.
    passed: Option<bool>,
}

/// The words of each error of a file, beside the file as a line names it.
type Wrong = Vec<(PathBuf, Vec<String>)>;

/// The [`dials`] of the project, and `passed-output` of the project's `file`, or else of a
/// file of the machine.
///
/// # Errors
///
/// The words of each error of each of these files, beside the file.
fn settled(
    root: &Path,
    file: &Path,
    settings: toml::Table,
    variables: &[(OsString, OsString)],
) -> Result<Settled, Wrong> {
    // The path of the user's file starts with `HOME` as it stands, and `home` resolves its links.
    let home = variables
        .iter()
        .find(|(name, value)| name == "HOME" && !value.is_empty())
        .map(|(_, home)| Path::new(home));
    let files = purba_config::machine_files(variables);
    let (on_the_machine, mut errors) = files_of_the_machine(files, home);
    match (dials(root, settings), errors.is_empty()) {
        (Ok(settled), true) => Ok(Settled {
            passed: settled.passed.or(on_the_machine),
            ..settled
        }),
        (dials, _) => {
            if let Err(words) = dials {
                errors.insert(0, (file.to_owned(), words));
            }
            Err(errors)
        }
    }
}

/// The value of `passed-output` in the first of `files` that sets it, and the words of each
/// error of each file, which a line names from `home`.
fn files_of_the_machine(
    files: Vec<(PathBuf, Level)>,
    home: Option<&Path>,
) -> (Option<bool>, Wrong) {
    const MOVE: &str = "move it to [tool.purba] of pyproject.toml";
    let others = [
        (purba_selection::TEST_FILES.key(), MOVE),
        (purba_selection::QUERIES.key(), MOVE),
        (purba_selection::PLATFORM.key(), MOVE),
        (purba_selection::TAGS.key(), MOVE),
        (purba_assertion::PYTHONPATH.key(), MOVE),
        (purba_execution::PROJECT_TIMEOUT.key(), MOVE),
        (
            purba_execution::PROJECT_CASES_AT_ONCE.key(),
            "move it to [tool.purba] of pyproject.toml, or pass --cases-at-once",
        ),
        (
            purba_execution::NO_RANDOM_SEED.key(),
            "remove it, and pass --random-seed 1 to repeat one run",
        ),
    ];
    let (mut value, mut errors) = (None, Vec::new());
    for (path, level) in files {
        let words = match MachineFile::read(&path, level) {
            Ok(None) => continue,
            Ok(Some(file)) => {
                let mut words = file.refused(&[PASSED_OUTPUT_OF_THE_MACHINE.key()], &others);
                match file.resolve(&PASSED_OUTPUT_OF_THE_MACHINE) {
                    Ok(set) => value = value.or_else(|| set.and_then(|set| set.value)),
                    Err(mut wrong) => words.append(&mut wrong),
                }
                words
            }
            Err(words) => vec![words],
        };
        if !words.is_empty() {
            errors.push((PathBuf::from(tilde(&path, home)), words));
        }
    }
    (value, errors)
}

/// Writes each of `errors`, the words of each error beside its file, as a project error,
/// then the count, and returns the exit code of the run.
///
/// # Errors
///
/// An interrupt came before selection ended, or `report` refused a write.
fn refused(errors: Wrong, mut report: purba_reporting::Report<impl Write>) -> Result<u8, Error> {
    not_interrupted()?;
    for (file, words) in errors {
        for words in words {
            report.error(&file.display(), &purba_errors::Error::project(words))?;
        }
    }
    Ok(report.finish()?)
}

/// The step to a root that `PURBA_IMPLICIT_ROOT` takes when no
/// `pyproject.toml` holds `[tool.purba]`, with the folder it gives.
enum Step {
    /// The folder of the nearest `pyproject.toml` with `[project]`.
    Project(PathBuf),
    /// The folder that holds `.git`.
    Git(PathBuf),
    /// The working folder.
    Working(PathBuf),
}

impl Step {
    /// The folder that the step gives.
    fn into_folder(self) -> PathBuf {
        match self {
            Self::Project(folder) | Self::Git(folder) | Self::Working(folder) => folder,
        }
    }

    /// The words of the notice that names the root and the step, with `~` for
    /// the start of a root under `home`.
    fn line(&self, home: Option<&Path>) -> String {
        let (folder, what) = match self {
            Self::Project(folder) => (
                folder,
                "the folder of the pyproject.toml that holds [project]",
            ),
            Self::Git(folder) => (folder, "the folder that holds .git"),
            Self::Working(folder) => (folder, "the working folder"),
        };
        let mut line = format!(
            "root {} is {what}, because PURBA_IMPLICIT_ROOT is set and no pyproject.toml \
             holds [tool.purba]",
            tilde(folder, home)
        );
        if matches!(self, Self::Working(_)) {
            line.push_str("; the id of each test starts here, and moves with the working folder");
        }
        line
    }
}

/// `folder`, with `~` in place of `home` where `folder` starts there.
fn tilde(folder: &Path, home: Option<&Path>) -> String {
    match home.and_then(|home| folder.strip_prefix(home).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
        Some(rest) => format!("~/{}", rest.display()),
        None => folder.display().to_string(),
    }
}

/// The home folder that `HOME` in `variables` names, as the walk names a
/// folder, or `None` when `HOME` is unset or empty.
fn home(variables: &[(OsString, OsString)]) -> Option<PathBuf> {
    let (_, home) = variables
        .iter()
        .find(|(name, value)| name == "HOME" && !value.is_empty())?;
    let home = PathBuf::from(home);
    Some(home.canonicalize().unwrap_or(home))
}

/// `PURBA_IMPLICIT_ROOT`: whether the walk takes a step to a root when no
/// `pyproject.toml` holds `[tool.purba]`.
static IMPLICIT_ROOT: purba_config::Variable<bool> =
    purba_config::Variable::new("PURBA_IMPLICIT_ROOT", read_implicit_root, || false);

/// `1` takes the steps; `0` and an empty value do not.
fn read_implicit_root(value: &OsStr) -> Result<bool, Vec<String>> {
    match value.to_str() {
        Some("1") => Ok(true),
        Some("0" | "") => Ok(false),
        _ => Err(vec![format!(
            "PURBA_IMPLICIT_ROOT is {}; set 1 or 0",
            value.display()
        )]),
    }
}

/// What one test file leaves before the run, once its tree drops.
enum Before {
    /// The file does not parse, or selection panicked.
    Stopped(purba_errors::Error),
    /// What selection makes of the module, and what the rewrite leaves of it.
    Selected(Box<Selected>, Found),
}

/// Parses the test file at `path` from `root`, selects the tests of it that
/// the query of `reached` picks, and rewrites it. Its tree drops here.
///
/// # Errors
///
/// An interrupt came before its selection ended.
fn prepare(
    root: &Path,
    path: &FromRoot,
    reached: &mut Reached,
    rewrite: &impl Fn(&purba_parsing::Facts<'_>, &[&str]) -> purba_assertion::Rewrite,
) -> Result<Before, Error> {
    let module = match parse(&path.at(root)) {
        Ok(module) => module,
        Err(error) => {
            not_interrupted()?;
            return Ok(Before::Stopped(error));
        }
    };
    let selection = purba_errors::catch("command", || {
        let facts = purba_parsing::Facts::of(&module);
        let selected = reached.select(path, &facts);
        Ok((facts, selected))
    });
    not_interrupted()?;
    let (facts, selected) = match selection {
        Ok(selection) => selection,
        Err(error) => return Ok(Before::Stopped(error)),
    };
    let found = selected.fault().map_or_else(
        || rewritten(path, facts, selected.tests().to_vec(), rewrite),
        |fault| Found::NotRewritten(fault, selected.tests().to_vec()),
    );
    Ok(Before::Selected(Box::new(selected), found))
}

/// The parse of the module at `file`, or the error that stops it.
fn parse(file: &Path) -> Result<purba_parsing::Module, purba_errors::Error> {
    purba_errors::catch("command", || {
        purba_parsing::parse(file).map_err(|error| purba_errors::Error::project(error.to_string()))
    })
}

/// What selection and the rewrite leave of one module.
enum Found {
    /// The rewritten module with the tests that selection hands on, or no
    /// module when selection hands on no test.
    Modules(ToRun),
    /// The error that stops the module before it loads, and each test that
    /// selection hands on, which the error blocks: selection's fault, or the
    /// internal error of a panic in the rewrite.
    NotRewritten(purba_errors::Error, Vec<TestId>),
}

/// What the rewrite leaves of the module at `path` from the root, from its `facts`,
/// with the `tests` that selection hands on. A module with no test to hand on
/// is neither rewritten nor loaded. The facts drop here, before the module
/// drops.
#[expect(
    clippy::needless_pass_by_value,
    reason = "the facts borrow the module, and must drop before it"
)]
fn rewritten(
    path: &FromRoot,
    facts: purba_parsing::Facts<'_>,
    tests: Vec<TestId>,
    rewrite: &impl Fn(&purba_parsing::Facts<'_>, &[&str]) -> purba_assertion::Rewrite,
) -> Found {
    if tests.is_empty() {
        return Found::Modules(Vec::new());
    }
    let names: Vec<&str> = tests.iter().map(TestId::function).collect();
    let top = purba_parsing::top_imports(facts.module());
    match purba_errors::catch("command", || Ok(rewrite(&facts, &names))) {
        Ok(rewrite) => {
            let (module, tests) = module(path.to_owned(), rewrite, tests);
            Found::Modules(vec![(module.importing(top), tests)])
        }
        Err(error) => Found::NotRewritten(error, tests),
    }
}

/// The module at `path` from the root, with its `rewrite`, beside each of
/// `tests` and what it carries. A suppression of the whole module that reaches
/// the check of a warning that no test expects, or of an exception that `CPython`
/// ignores, lets the module load after one.
fn module(
    path: FromRoot,
    rewrite: purba_assertion::Rewrite,
    tests: Vec<TestId>,
) -> (Module, Vec<Test<TestId>>) {
    let mut module = Module::new(path, rewrite);
    let suppresses = |check| {
        tests
            .iter()
            .flat_map(TestId::suppressions)
            .any(|suppression| suppression.test.is_none() && suppression.check == check)
    };
    if suppresses("unexpected-warning") {
        module = module.suppressing_load_warnings();
    }
    if suppresses("ignored-exception") {
        module = module.suppressing_load_exceptions();
    }
    (module, tests.into_iter().map(test).collect())
}

/// The test `id`, with what it carries: each suppression that reaches it, the
/// reason of its known failure, the name of its case, its time limit, and the
/// line of its stops.
fn test(id: TestId) -> Test<TestId> {
    Test {
        stop_line: purba_reporting::in_the_debugger(&id),
        function: id.function().to_owned(),
        suppressions: id
            .suppressions()
            .iter()
            .map(|suppression| (suppression.check, suppression.reason.clone()))
            .collect(),
        known_failure: id.known_failure().map(ToOwned::to_owned),
        case: id.case().map(ToOwned::to_owned),
        limit: id.limit(),
        id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query_of(arguments: &[&str]) -> Result<Option<String>, String> {
        let mut argv = vec!["purba".to_owned()];
        argv.extend(arguments.iter().map(|&argument| argument.to_owned()));
        match given(&argv, &[]) {
            Ok(given) => Ok(given.typed),
            Err(error) => Err(error.to_string()),
        }
    }

    fn start_of(arguments: &[&str], variables: &[(&str, &str)]) -> Option<SecondStart> {
        let mut argv = vec!["purba".to_owned()];
        argv.extend(arguments.iter().map(|&argument| argument.to_owned()));
        let variables: Vec<_> = variables
            .iter()
            .map(|(name, value)| (OsString::from(name), OsString::from(value)))
            .collect();
        second_start(&argv, &variables)
    }

    #[test]
    fn no_argument_or_one_after_the_scripts_name_is_the_query() {
        assert_eq!(query_of(&[]), Ok(None), "no argument names no query");
        assert_eq!(
            query_of(&["tests"]),
            Ok(Some("tests".to_owned())),
            "a folder"
        );
        assert_eq!(
            query_of(&["tests/test_a.py & !name(sub)"]),
            Ok(Some("tests/test_a.py & !name(sub)".to_owned())),
            "a query as the tester typed it"
        );
        assert_eq!(
            query_of(&["--help"]),
            Ok(Some("--help".to_owned())),
            "a flag is a query, which names nothing"
        );
    }

    #[test]
    fn the_first_file_that_sets_passed_output_counts() {
        let folder = std::env::temp_dir().join(format!("purba-files-{}", std::process::id()));
        std::fs::create_dir(&folder).expect("the test makes its folder");
        let [users, systems] = ["user.toml", "system.toml"].map(|name| folder.join(name));
        let on = |user: &str, system: &str| {
            for (path, text) in [(&users, user), (&systems, system)] {
                std::fs::write(path, text).expect("the test writes the file");
            }
            let files = vec![
                (users.clone(), Level::User),
                (systems.clone(), Level::System),
            ];
            files_of_the_machine(files, None)
        };

        assert_eq!(
            on("passed-output = false", "passed-output = true"),
            (Some(false), Vec::new()),
            "the user's file overwrites the system's"
        );
        assert_eq!(
            on("", "passed-output = true"),
            (Some(true), Vec::new()),
            "the system's file counts where the user's sets nothing"
        );
        let wrong = |path: &Path| (path.to_owned(), vec!["a is no setting of purba".to_owned()]);
        assert_eq!(
            on("a = 1", "a = 1"),
            (None, vec![wrong(&users), wrong(&systems)]),
            "each file gives its errors"
        );
        std::fs::remove_dir_all(&folder).expect("the test removes its folder");
    }
    #[test]
    fn two_or_more_arguments_are_the_usage_error() {
        let usage = "usage: purba [--random-seed <number>] [--timeout <number>s] \
                     [--cases-at-once <number>] [--passed-output] [<query>]";
        let usage = Err(usage.to_owned());
        assert_eq!(query_of(&["a.py", "b.py"]), usage, "two arguments");
        assert_eq!(query_of(&["a", "b", "c"]), usage, "three arguments");
        for twice in [
            ["--random-seed", "81", "--random-seed=81"],
            ["--timeout", "1s", "--timeout=1s"],
            ["--cases-at-once", "1", "--cases-at-once=1"],
            ["--passed-output", "a.py", "--passed-output"],
        ] {
            assert_eq!(query_of(&twice), usage, "{twice:?}: one flag twice");
        }
        assert_eq!(
            query_of(&["--passed-output", "a.py"]),
            Ok(Some("a.py".to_owned())),
            "a switch leaves the query"
        );
    }

    #[test]
    fn a_run_whose_time_limit_nobody_sets_has_60_seconds() {
        let given = given(&["purba".to_owned()], &[]).expect("no argument is wrong");
        let Ok(project) = dials(Path::new("."), toml::Table::new()) else {
            panic!("no setting is wrong");
        };
        assert_eq!(given.limit.value.unwrap_or(project.limit).get(), 60);
        assert_eq!(given.cases.value.unwrap_or(project.cases), 1);
    }

    #[test]
    fn a_second_start_takes_the_seed_of_the_run() {
        let given = SecondStart {
            hash_seed: 81,
            drawn: None,
        };
        assert_eq!(
            start_of(&["--random-seed", "81"], &[]).as_ref(),
            Some(&given),
            "the flag gives the seed"
        );
        assert_eq!(
            start_of(&[], &[("PURBA_RANDOM_SEED", "81")]).as_ref(),
            Some(&given),
            "the variable gives the seed"
        );
        for set in ["", "random"] {
            let start =
                start_of(&[], &[("PYTHONHASHSEED", set)]).expect("Python draws the order of a set");
            assert_eq!(
                start.drawn,
                Some(start.hash_seed),
                "the second start learns the seed that this one drew"
            );
        }
    }

    #[test]
    fn a_fixed_order_and_a_wrong_seed_need_no_second_start() {
        assert_eq!(
            start_of(&[], &[("PYTHONHASHSEED", "0")]),
            None,
            "the tester fixed the order of a set"
        );
        assert_eq!(
            start_of(&["--random-seed", "abc"], &[]),
            None,
            "purba refuses the seed, so it runs nothing"
        );
    }

    #[test]
    fn a_shell_reads_a_quoted_argument_back() {
        for (argument, shell) in [
            ("tests/test_a.py::test_one", "tests/test_a.py::test_one"),
            ("@.purba/failed.q", "@.purba/failed.q"),
            ("", "''"),
            ("name(sub)", "'name(sub)'"),
            ("it's", r"'it'\''s'"),
            ("é", "'é'"),
        ] {
            assert_eq!(quoted(argument), shell, "the argument {argument:?}");
        }
    }

    #[test]
    fn each_stop_gives_its_code_and_one_invocation_error_for_each_line() {
        let refused = || io::Error::other("refused");
        for (error, code, lines) in [
            (Error::Usage, 3, 1),
            (
                Error::Query(purba_selection::query("(").expect_err("an open bracket is no query")),
                3,
                1,
            ),
            (
                Error::Environment(vec!["a".to_owned(), "b".to_owned()]),
                3,
                2,
            ),
            (
                Error::Replaced {
                    holds: 97,
                    given: 81,
                },
                3,
                1,
            ),
            (Error::Folder(refused()), 3, 1),
            (Error::NoRoot(Place::Folder(PathBuf::from("."))), 3, 1),
            (Error::Write(refused()), 3, 1),
            (
                Error::Refused {
                    error: refused(),
                    code: 3,
                },
                3,
                1,
            ),
            (
                Error::Refused {
                    error: refused(),
                    code: 125,
                },
                125,
                1,
            ),
            (
                Error::Unwritten {
                    error: refused(),
                    code: 125,
                },
                125,
                1,
            ),
            (
                Error::Unremoved {
                    error: refused(),
                    code: 125,
                },
                125,
                1,
            ),
            (Error::Interrupted, 130, 0),
        ] {
            assert_eq!(error.code(), code, "{error:?}: the code of the stop");
            let written = error.lines();
            assert_eq!(written.len(), lines, "{error:?}: one line for each error");
            assert!(
                written
                    .iter()
                    .all(|line| line.starts_with("purba: invocation error: ")),
                "{error:?}: each line is an invocation error: {written:?}"
            );
        }
    }

    #[test]
    fn each_error_says_why() {
        assert_eq!(
            Error::NoRoot(Place::Project(PathBuf::from("../pyproject.toml"))).to_string(),
            "no pyproject.toml holds [tool.purba]; add it to ../pyproject.toml",
            "the refusal names the pyproject.toml of the project"
        );
        assert_eq!(
            Error::NoRoot(Place::Folder(PathBuf::from(".."))).to_string(),
            "no pyproject.toml holds [tool.purba]; add one with it to ..",
            "the refusal names the folder that holds .git"
        );
        assert_eq!(
            Error::Write(io::Error::other("boom")).to_string(),
            "cannot write to stdout: boom",
            "the write error names stdout"
        );
    }
}
