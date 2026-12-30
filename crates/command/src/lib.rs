//! Command: reads the arguments, finds the root, lends the parse of each test
//! file under the path they name to selection and assertion, starts a run, and
//! returns reporting's exit code.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use purba_config::{FromRoot, Walk};
use purba_execution::{Handed, Module, Test};
use purba_selection::{Reached, Selected, Stop, TestId, Unnamed, Unparsed};

/// Each module of a run, beside the tests that execution runs in it.
type ToRun = Vec<(Module, Vec<Test<TestId>>)>;

/// Why a run did not finish.
#[derive(Debug)]
pub enum Error {
    /// The arguments are more than one query.
    Usage,
    /// The query does not parse, its aliases do not expand, or a file of `@`
    /// cannot be read or holds no query.
    Query(Unparsed),
    /// The words of each error of the `PURBA_*` variables, sorted by the name
    /// of the variable.
    Environment(Vec<String>),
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
            Self::Usage => write!(formatter, "usage: purba [<query>]"),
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
    /// invocation error: one for each error of the `PURBA_*` variables, none
    /// after an interrupt, and one otherwise.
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

/// Runs the tests that the query of `arguments` names, and returns the exit
/// code that reporting renders.
///
/// With no query, it runs each test file under the root. `arguments` is
/// `sys.argv`, so it starts with the name of the script. The working folder is
/// the folder of the process.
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
/// - The arguments are more than one query.
/// - The query does not parse.
/// - A `PURBA_*` variable is near `PURBA_IMPLICIT_ROOT`, or
///   `PURBA_IMPLICIT_ROOT` holds a value other than `1`, `0` or nothing.
/// - `out` is an error.
/// - No `pyproject.toml` on the walk up from the working folder holds
///   `[tool.purba]`, and `PURBA_IMPLICIT_ROOT` is not `1`.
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
/// test runs after a refused write. The last error prints no count.
///
/// # Panics
///
/// In a build with the feature `fault`, when `PURBA_FAULT` is `command`.
pub fn run(arguments: &[String], out: io::Result<impl Write>) -> Result<u8, Error> {
    let folder = std::env::current_dir().map_err(Error::Folder)?;
    let variables: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    run_with(
        &seeded(arguments)?,
        &folder,
        &variables,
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
    out: io::Result<impl Write>,
    rewrite: impl Fn(&purba_parsing::Facts<'_>, &[&str]) -> purba_assertion::Rewrite,
) -> Result<u8, Error> {
    if cfg!(feature = "fault")
        && std::env::var_os("PURBA_FAULT").is_some_and(|setting| setting == "command")
    {
        panic!("PURBA_FAULT=command");
    }
    let query = typed(arguments)?
        .as_deref()
        .map(purba_selection::query)
        .transpose()
        .map_err(Error::Query)?;
    let implicit = implicit_root(variables)?;
    let out = out.map_err(Error::Write)?;
    let mut report = purba_reporting::Report::new(out);
    // An implicit root has no project's file, so its table of dials is empty
    // and no dial refuses it. Its notice prints once selection ends.
    let mut notice = None;
    let (root, (file, settings)) = match purba_config::walk(folder) {
        Walk::Found { file, settings } => (file.folder, (file.path, settings)),
        Walk::Unread { file, words } => return refused(&file, vec![words], report),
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
            if !implicit {
                return Err(Error::NoRoot(place));
            }
            notice = Some(step.line(home(variables).as_deref()));
            (step.into_folder(), Default::default())
        }
    };
    same_seed(&root, arguments)?; // PROTOTYPE (#1912)
    let dials = match dials(settings) {
        Ok(dials) => dials,
        Err(errors) => return refused(&file, errors, report),
    };
    let mut reached = match purba_selection::reach(&root, query.as_ref(), &dials) {
        Ok(reached) => reached,
        Err(Stop::Query(why)) => return Err(Error::Query(why)),
        Err(Stop::Unnamed(why)) => return Err(Error::Unnamed(why)),
        Err(Stop::Platform(errors)) => return refused(&file, errors, report),
    };
    let modules = before_the_run(
        &root,
        &mut reached,
        notice.as_deref(),
        &mut report,
        &rewrite,
    )?;
    hand(&root, folder, modules, &mut reached, &mut report)?;
    let _ = purba_reporting::SEED.set(purba_execution::run_seed()); // PROTOTYPE (#1911)
    for (path, error) in reached.unused() {
        report.error(&path.display(), &error)?;
    }
    for error in reached.unused_tags() {
        report.error(&file.display(), &error)?;
    }
    // An interrupted run leaves the failures of the run before it.
    if purba_execution::interrupted() {
        let finished = report.finish();
        purba_execution::end_if_killed(); // PROTOTYPE (#1808)
        return Ok(finished?);
    }
    record(&root, report.failures(), report.stopped_code())?;
    Ok(report.finish_with_rerun(FAILED)?)
}

/// PROTOTYPE (#1912): refuses `@.purba/failed.q` with a seed other than the one of the run
/// that wrote the file. `PURBA_PROTO_STALE` picks the words, and without it nothing is refused.
fn same_seed(root: &Path, arguments: &[String]) -> Result<(), Error> {
    let Ok(form) = std::env::var("PURBA_PROTO_STALE") else {
        return Ok(());
    };
    let kept = fs::read_to_string(root.join(".purba/failed.seed"));
    let (Some(given), Ok(kept)) = (GIVEN.get(), kept) else {
        return Ok(());
    };
    let names = arguments.iter().skip(1).any(|query| query.contains("@.purba/failed.q"));
    if !names || kept.trim() == given.to_string() {
        return Ok(());
    }
    let then = match form.as_str() {
        "newer" => format!(": pass --random-seed {kept} to run those"),
        "both" => format!(
            ": pass --random-seed {kept} to run those, or give the id of a test in place of @{FAILED} to keep {given}"
        ),
        _ => String::new(),
    };
    Err(Error::Environment(vec![format!(
        "{FAILED} holds the failures of another run, with --random-seed {kept}, not {given}{then}"
    )]))
}

/// PROTOTYPE (#1912): the seed that the tester gave.
static GIVEN: std::sync::OnceLock<u32> = std::sync::OnceLock::new();

/// Writes `failures` under `root` as one query to `.purba/failed.q`, beside a
/// `.gitignore` of `*`, or removes the file when there is no failure. `code`
/// is the exit code of a run that the error of either stops.
///
/// # Errors
///
/// The file, or its folder, cannot be written or removed.
fn record(root: &Path, failures: &[String], code: u8) -> Result<(), Error> {
    let file = root.join(FAILED);
    if failures.is_empty() {
        return match fs::remove_file(&file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                Err(Error::Unremoved { error, code })
            }
            _ => Ok(()),
        };
    }
    let folder = root.join(".purba");
    fs::create_dir_all(&folder)
        .and_then(|()| fs::write(folder.join(".gitignore"), "*\n"))
        .and_then(|()| fs::write(&file, format!("{}\n", purba_selection::any_of(failures))))
        // PROTOTYPE (#1912): the file and its seed are two writes.
        .and_then(|()| fs::write(folder.join("failed.seed"), purba_execution::run_seed().to_string()))
        .map_err(|error| Error::Unwritten { error, code })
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
                report.error(&shown, &error)?;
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
                    report.error(
                        &format_args!("{}::{}", near.path().display(), near.name()),
                        &near.error(),
                    )?;
                }
                purba_selection::Before::Stray(stray) => {
                    report.error(&stray.path().display(), &stray.error())?;
                }
            }
        }
        match rewritten {
            Found::Modules(found) => modules.extend(found),
            Found::NotRewritten(error, tests) => {
                report.stopped(&shown, &error, &[], &tests)?;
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
/// is the folder that the run started in. `reached` judges the suppressions of
/// each test that ran.
///
/// # Errors
///
/// `report` refused a write.
fn hand(
    root: &Path,
    folder: &Path,
    modules: ToRun,
    reached: &mut Reached,
    report: &mut purba_reporting::Report<impl Write>,
) -> Result<(), Error> {
    let flow = purba_execution::hand(root, folder, modules, |handed| {
        match handed {
            Handed::Wrote(text, under) => report.wrote(text, under),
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
                tests,
            } => report.stopped(&path.display(), &error, &threads, &tests),
            Handed::Ended {
                path,
                error,
                named,
                tests,
            } => report.ended(&path.display(), &error, named, &tests),
            Handed::LoadThread(path, error) => report.error(&path.display(), &error),
            Handed::TestThread(test, error) => report.under_case(&test, &error),
            Handed::Blocked(test, words) => report.blocked(&test, words),
            Handed::Unreached(_) => {
                report.unreached();
                Ok(())
            }
        }
        .map_or_else(ControlFlow::Break, ControlFlow::Continue)
    });
    match flow {
        ControlFlow::Break(refused) => Err(refused.into()),
        ControlFlow::Continue(()) => Ok(()),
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

/// PROTOTYPE (#1913): takes `--random-seed N` or `--random-seed=N` out of
/// `arguments`, and else reads `PURBA_RANDOM_SEED`.
fn seeded(arguments: &[String]) -> Result<Vec<String>, Error> {
    let read = |given: &str, name: &str, then: &str| {
        given.parse().map_err(|_| {
            Error::Environment(vec![format!(
                "{name} must be a whole number from 0 to {}, not {given}: {then}",
                u32::MAX
            )])
        })
    };
    let mut kept = Vec::new();
    let mut seed = None;
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        let given = if argument == "--random-seed" {
            rest.next().map_or("nothing", String::as_str)
        } else if let Some(given) = argument.strip_prefix("--random-seed=") {
            given
        } else {
            kept.push(argument.clone());
            continue;
        };
        let then = "pass the seed that a run printed, or no --random-seed for a new one";
        seed = Some(read(given, "--random-seed", then)?);
    }
    if seed.is_none()
        && let Ok(given) = std::env::var("PURBA_RANDOM_SEED")
        && !given.is_empty()
    {
        let then = "set the seed that a run printed, or unset it for a new one";
        seed = Some(read(&given, "PURBA_RANDOM_SEED", then)?);
    }
    if let Some(seed) = seed {
        let _ = GIVEN.set(seed);
        purba_execution::give_seed(seed);
    }
    let query = kept.iter().skip(1).map(|query| {
        let safe = |letter: char| letter.is_alphanumeric() || "_-./:@".contains(letter);
        if query.chars().all(safe) {
            format!(" {query}")
        } else {
            format!(" '{query}'")
        }
    });
    let _ = purba_reporting::COMMAND.set(format!("purba{}", query.collect::<String>()));
    Ok(kept)
}

/// The query that `arguments` holds after the script's name, if any.
fn typed(arguments: &[String]) -> Result<Option<String>, Error> {
    match arguments {
        [] | [_] => Ok(None),
        [_, argument] => Ok(Some(argument.clone())),
        _ => Err(Error::Usage),
    }
}

/// The dials of selection that the table `settings` under `[tool.purba]` sets,
/// or the words of each error of a dial, and then of each key that no dial
/// owns.
fn dials(settings: toml::Table) -> Result<purba_selection::Dials, Vec<String>> {
    // PROTOTYPE (#1911)
    if let Some(seed) = settings.get("random-seed") {
        return Err(vec![format!(
            "random-seed under [tool.purba] would give each run the same random values: remove \
             it, and pass --random-seed {seed} to repeat one run"
        )]);
    }
    let mut gather = purba_config::Gather::new(purba_config::Project::new(settings));
    let dials = purba_selection::Dials {
        patterns: gather.take(&purba_selection::TEST_FILES),
        aliases: gather.take(&purba_selection::QUERIES),
        platform: gather.take(&purba_selection::PLATFORM),
        tags: gather.take(&purba_selection::TAGS),
    };
    gather.finish(dials)
}

/// Writes each of `errors` as a project error of the project's file at `file`,
/// then the count, and returns the exit code of the run.
///
/// # Errors
///
/// An interrupt came before selection ended, or `report` refused a write.
fn refused(
    file: &Path,
    errors: Vec<String>,
    mut report: purba_reporting::Report<impl Write>,
) -> Result<u8, Error> {
    not_interrupted()?;
    for words in errors {
        report.error(&file.display(), &purba_errors::Error::project(words))?;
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

/// Whether `variables` turn the steps of `PURBA_IMPLICIT_ROOT` on.
///
/// # Errors
///
/// [`Error::Environment`], with the words of each `PURBA_*` variable near
/// `PURBA_IMPLICIT_ROOT` and of a value that it refuses.
fn implicit_root(variables: &[(OsString, OsString)]) -> Result<bool, Error> {
    let environment = purba_config::Environment::new(variables.iter().cloned());
    let mut errors = environment.near(&[IMPLICIT_ROOT.name()]);
    let implicit = match environment.resolve(&IMPLICIT_ROOT) {
        Ok(resolved) => resolved.value,
        Err(words) => {
            errors.extend(words);
            false
        }
    };
    if errors.is_empty() {
        Ok(implicit)
    } else {
        // Each line starts with the name of its variable.
        errors.sort();
        Err(Error::Environment(errors))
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
    match purba_errors::catch("command", || Ok(rewrite(&facts, &names))) {
        Ok(rewrite) => Found::Modules(vec![module(path.to_owned(), rewrite, tests)]),
        Err(error) => Found::NotRewritten(error, tests),
    }
}

/// The module at `path` from the root, with its `rewrite`, beside each of
/// `tests` and what it carries. A suppression of the whole module that reaches
/// the check of a warning that no test expects lets the module warn as it
/// loads.
fn module(
    path: FromRoot,
    rewrite: purba_assertion::Rewrite,
    tests: Vec<TestId>,
) -> (Module, Vec<Test<TestId>>) {
    let mut module = Module::new(path, rewrite);
    if tests
        .iter()
        .flat_map(TestId::suppressions)
        .any(|suppression| suppression.test.is_none() && suppression.check == "unexpected-warning")
    {
        module = module.suppressing_load_warnings();
    }
    (module, tests.into_iter().map(test).collect())
}

/// The test `id`, with what it carries: each suppression that reaches it, the
/// reason of its known failure, and the name of its case.
fn test(id: TestId) -> Test<TestId> {
    Test {
        function: id.function().to_owned(),
        suppressions: id
            .suppressions()
            .iter()
            .map(|suppression| (suppression.check, suppression.reason.clone()))
            .collect(),
        known_failure: id.known_failure().map(ToOwned::to_owned),
        case: id.case().map(ToOwned::to_owned),
        id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query_of(arguments: &[&str]) -> Result<Option<String>, String> {
        let mut argv = vec!["purba".to_owned()];
        argv.extend(arguments.iter().map(|&argument| argument.to_owned()));
        typed(&argv).map_err(|error| error.to_string())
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
    fn two_or_more_arguments_are_the_usage_error() {
        let usage = Err("usage: purba [<query>]".to_owned());
        assert_eq!(query_of(&["a.py", "b.py"]), usage, "two arguments");
        assert_eq!(query_of(&["a", "b", "c"]), usage, "three arguments");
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
