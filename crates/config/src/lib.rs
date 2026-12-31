//! The crate of the configuration concern: walks to the project's file, reads
//! the user's file and the system's, resolves each dial from its levels, keeps
//! the level of each value, and names each key that no dial owns and each
//! variable whose name is near a dial's. It also holds the type of a path from
//! the root.
//!
//! [`Gather`] gives command each value without its level.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::ErrorKind::{NotADirectory, NotFound};
use std::path::{Path, PathBuf};

mod seconds;

pub use seconds::Seconds;

/// A setting that a part declares: its key under `[tool.purba]`, the function
/// of the part that reads a value, and its default.
pub struct Dial<T> {
    key: &'static str,
    read: fn(&toml::Value) -> Result<T, Vec<String>>,
    default: fn() -> T,
}

impl<T> Dial<T> {
    /// The dial under `key`, whose value `read` reads, and which takes
    /// `default` when no level sets it. `read` gives the words of each error of
    /// a value it refuses.
    pub const fn new(
        key: &'static str,
        read: fn(&toml::Value) -> Result<T, Vec<String>>,
        default: fn() -> T,
    ) -> Self {
        Self { key, read, default }
    }

    /// The key of the dial under `[tool.purba]`.
    #[must_use]
    pub const fn key(&self) -> &'static str {
        self.key
    }
}

/// A setting that a part declares on the level of the environment: the name
/// of its `PURBA_*` variable, the function of the part that reads a value, and
/// its default.
pub struct Variable<T> {
    name: &'static str,
    read: fn(&OsStr) -> Result<T, Vec<String>>,
    default: fn() -> T,
}

impl<T> Variable<T> {
    /// The dial of the variable `name`, whose value `read` reads, and which
    /// takes `default` when the variable is not set. `read` gives the words of
    /// each error of a value it refuses.
    pub const fn new(
        name: &'static str,
        read: fn(&OsStr) -> Result<T, Vec<String>>,
        default: fn() -> T,
    ) -> Self {
        Self {
            name,
            read,
            default,
        }
    }

    /// The name of the variable.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

/// A setting that a part declares on the level of the command line, and on
/// that of the environment below it: the name of its flag, the function of the
/// part that reads a value, and its variable.
pub struct Flag<T> {
    name: &'static str,
    read: fn(Option<&str>) -> Result<T, Vec<String>>,
    variable: Variable<T>,
}

impl<T> Flag<T> {
    /// The dial of the flag `name`, whose value `read` reads, and which takes the
    /// value of `variable` when the tester types no flag. `read` gives the words
    /// of each error of a value it refuses. It gets `None` for a flag with no
    /// value.
    pub const fn new(
        name: &'static str,
        read: fn(Option<&str>) -> Result<T, Vec<String>>,
        variable: Variable<T>,
    ) -> Self {
        Self {
            name,
            read,
            variable,
        }
    }

    /// The name of the flag, such as `--workers`.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The variable of the environment below the flag.
    #[must_use]
    pub const fn variable(&self) -> &Variable<T> {
        &self.variable
    }
}

/// The level that a value came from.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Level {
    /// No level sets the dial, so it takes its default.
    Default,
    /// A flag of the command line.
    CommandLine,
    /// A `PURBA_*` variable of the environment.
    Environment,
    /// The project's file, under `[tool.purba]`.
    Project,
    /// The user's file.
    User,
    /// The system's file.
    System,
}

/// The level of the environment: each variable whose name starts with
/// `PURBA_`, sorted by name.
#[derive(Debug, Clone, Default)]
pub struct Environment {
    variables: BTreeMap<String, OsString>,
}

impl Environment {
    /// The level that the pairs of `variables`, a name and a value, set. It
    /// keeps a variable only when its name is UTF-8 and starts with `PURBA_`.
    pub fn new(variables: impl IntoIterator<Item = (OsString, OsString)>) -> Self {
        Self {
            variables: variables
                .into_iter()
                .filter_map(|(name, value)| {
                    let name = name.into_string().ok()?;
                    name.starts_with("PURBA_").then_some((name, value))
                })
                .collect(),
        }
    }

    /// The value of `variable`, and its level.
    ///
    /// # Errors
    ///
    /// The words of each error of the value that the environment sets.
    pub fn resolve<T>(&self, variable: &Variable<T>) -> Result<Resolved<T>, Vec<String>> {
        self.variables.get(variable.name).map_or_else(
            || {
                Ok(Resolved {
                    value: (variable.default)(),
                    level: Level::Default,
                })
            },
            |value| {
                (variable.read)(value).map(|value| Resolved {
                    value,
                    level: Level::Environment,
                })
            },
        )
    }

    /// The words of each variable whose name is [`purba_errors::near`] a name
    /// of `names`, the variables of the dials, and is none of them, sorted by
    /// name, with each nearest.
    #[must_use]
    pub fn near(&self, names: &[&str]) -> Vec<String> {
        self.variables
            .keys()
            .filter(|name| !names.contains(&name.as_str()))
            .filter_map(|name| {
                let dials = purba_errors::either(&purba_errors::near(name, names))?;
                Some(format!(
                    "{name} is no variable of purba; the nearest is {dials}"
                ))
            })
            .collect()
    }
}

/// The level of the command line: each flag that the tester typed.
#[derive(Debug, Clone, Default)]
pub struct CommandLine {
    flags: Vec<(&'static str, Option<String>)>,
}

impl CommandLine {
    /// Reads each flag of `names` in `arguments`, with its value from after a
    /// `=` or from the next argument, and each flag of `switches`, which takes no
    /// value from the next argument. Gives the level, and each other argument in
    /// turn.
    #[must_use]
    pub fn new(
        arguments: &[String],
        names: &[&'static str],
        switches: &[&'static str],
    ) -> (Self, Vec<String>) {
        let (mut flags, mut rest) = (Vec::new(), Vec::new());
        let mut arguments = arguments.iter();
        while let Some(argument) = arguments.next() {
            let (typed, value) = match argument.split_once('=') {
                Some((typed, value)) => (typed, Some(value.to_owned())),
                None => (argument.as_str(), None),
            };
            if let Some(name) = switches.iter().find(|&&name| name == typed) {
                flags.push((*name, value));
                continue;
            }
            match names.iter().find(|&&name| name == typed) {
                Some(name) => flags.push((*name, value.or_else(|| arguments.next().cloned()))),
                None => rest.push(argument.clone()),
            }
        }
        (Self { flags }, rest)
    }

    /// Whether the tester typed one flag twice.
    #[must_use]
    pub fn repeats(&self) -> bool {
        let mut names: Vec<_> = self.flags.iter().map(|(name, _)| name).collect();
        names.sort_unstable();
        names.windows(2).any(|pair| pair[0] == pair[1])
    }

    /// The value of `flag`, or else of its variable in `environment`, and its
    /// level.
    ///
    /// # Errors
    ///
    /// The words of each error of the value that the command line sets, and
    /// then of the one that the environment sets.
    pub fn resolve<T>(
        &self,
        flag: &Flag<T>,
        environment: &Environment,
    ) -> Result<Resolved<T>, Vec<String>> {
        let below = environment.resolve(&flag.variable);
        let Some((_, value)) = self.flags.iter().find(|(name, _)| *name == flag.name) else {
            return below;
        };
        match ((flag.read)(value.as_deref()), below) {
            (Ok(value), Ok(_)) => Ok(Resolved {
                value,
                level: Level::CommandLine,
            }),
            (Ok(_), Err(words)) => Err(words),
            (Err(mut words), below) => {
                words.extend(below.err().unwrap_or_default());
                Err(words)
            }
        }
    }
}

/// The value of a dial, and the level that it came from.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Resolved<T> {
    /// The value.
    pub value: T,
    /// The level that it came from.
    pub level: Level,
}

/// The project's level: the table under `[tool.purba]` of the project's file.
#[derive(Debug, Clone, Default)]
pub struct Project {
    table: toml::Table,
}

impl Project {
    /// The project's level that `table`, the table under `[tool.purba]`, holds.
    #[must_use]
    pub const fn new(table: toml::Table) -> Self {
        Self { table }
    }

    /// The value of `dial`, and its level.
    ///
    /// # Errors
    ///
    /// The words of each error of the value that the project's file sets.
    pub fn resolve<T>(&self, dial: &Dial<T>) -> Result<Resolved<T>, Vec<String>> {
        self.table.get(dial.key).map_or_else(
            || {
                Ok(Resolved {
                    value: (dial.default)(),
                    level: Level::Default,
                })
            },
            |value| {
                (dial.read)(value).map(|value| Resolved {
                    value,
                    level: Level::Project,
                })
            },
        )
    }

    /// The words of each key of the table that none of `dials`, the keys of
    /// the dials, owns, sorted by key, with each dial [`purba_errors::near`]
    /// it.
    #[must_use]
    pub fn unknown(&self, dials: &[&str]) -> Vec<String> {
        self.table
            .keys()
            .filter(|key| !dials.contains(&key.as_str()))
            .map(|key| {
                let line = format!("{key} under [tool.purba] is no setting of purba");
                match purba_errors::either(&purba_errors::near(key, dials)) {
                    Some(near) => format!("{line}; the nearest is {near}"),
                    None => line,
                }
            })
            .collect()
    }
}

/// The dials that command takes from the project's level: the key of each,
/// and the words of each value that a dial refuses.
#[derive(Debug)]
pub struct Gather {
    project: Project,
    keys: Vec<&'static str>,
    words: Vec<String>,
}

impl Gather {
    /// A gather over `project` that has taken no dial.
    #[must_use]
    pub const fn new(project: Project) -> Self {
        Self {
            project,
            keys: Vec::new(),
            words: Vec::new(),
        }
    }

    /// The value of `dial`, without its level. A value that the dial refuses
    /// keeps its words and gives the dial's default, which [`Gather::finish`]
    /// never gives.
    pub fn take<T>(&mut self, dial: &Dial<T>) -> T {
        self.keys.push(dial.key);
        match self.project.resolve(dial) {
            Ok(resolved) => resolved.value,
            Err(mut words) => {
                self.words.append(&mut words);
                (dial.default)()
            }
        }
    }

    /// `value`, which holds the value of each dial taken.
    ///
    /// # Errors
    ///
    /// The words of each refusal, in the order taken, then the words of each
    /// key that no dial taken owns.
    pub fn finish<V>(mut self, value: V) -> Result<V, Vec<String>> {
        self.words.extend(self.project.unknown(&self.keys));
        if self.words.is_empty() {
            Ok(value)
        } else {
            Err(self.words)
        }
    }
}

/// The kind of `value`, in the words of an error of the configuration.
#[must_use]
pub const fn kind(value: &toml::Value) -> &'static str {
    match value {
        toml::Value::Array(_) => "a list",
        toml::Value::String(_) => "a string",
        toml::Value::Integer(_) | toml::Value::Float(_) => "a number",
        toml::Value::Boolean(_) => "a boolean",
        toml::Value::Datetime(_) => "a date",
        toml::Value::Table(_) => "a table",
    }
}

/// What the walk up from the working folder to the project's file finds.
#[derive(Debug, Clone, PartialEq)]
pub enum Walk {
    /// The nearest `pyproject.toml` that holds `[tool.purba]`, and the table
    /// under `[tool.purba]`.
    Found {
        /// The file, and its folder, the root.
        file: Met,
        /// The table under `[tool.purba]`.
        settings: toml::Table,
    },
    /// A `pyproject.toml` on the walk that is not TOML, or whose `tool.purba`
    /// is not a table.
    Unread {
        /// The file, by its path from the working folder.
        file: PathBuf,
        /// The words of its error.
        words: String,
    },
    /// No `pyproject.toml` on the walk holds `[tool.purba]`.
    Missing {
        /// The nearest `pyproject.toml` that holds `[project]`.
        project: Option<Met>,
        /// The folder that holds `.git`, where the walk stopped.
        git: Option<Met>,
        /// The working folder, canonical.
        start: PathBuf,
    },
}

/// A file or a folder that the walk met.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Met {
    /// Its path from the working folder: `.` for the working folder itself.
    pub path: PathBuf,
    /// Its folder, canonical: the folder itself, or the folder of the file.
    pub folder: PathBuf,
}

/// Walks up from `folder`, the working folder, to the first `pyproject.toml`
/// that holds `[tool.purba]`, and stops after the folder that holds `.git`, a
/// folder or a file.
#[must_use]
pub fn walk(folder: &Path) -> Walk {
    let start = folder.canonicalize().unwrap_or_else(|_| folder.to_owned());
    let mut up = PathBuf::new();
    let mut project: Option<Met> = None;
    for current in start.ancestors() {
        let file = current.join("pyproject.toml");
        if file.is_file() {
            let table = match read(&file) {
                Ok(table) => table,
                Err(words) => {
                    return Walk::Unread {
                        file: up.join("pyproject.toml"),
                        words,
                    };
                }
            };
            let met = || Met {
                path: up.join("pyproject.toml"),
                folder: current.to_owned(),
            };
            match inner(&table, &["tool"]).and_then(|tool| tool.get("purba")) {
                Some(toml::Value::Table(settings)) => {
                    return Walk::Found {
                        file: met(),
                        settings: settings.clone(),
                    };
                }
                Some(value) => {
                    return Walk::Unread {
                        file: up.join("pyproject.toml"),
                        words: format!(
                            "purba under [tool] is {}; write a table, such as [tool.purba]",
                            kind(value)
                        ),
                    };
                }
                None => {}
            }
            if project.is_none() && inner(&table, &["project"]).is_some() {
                project = Some(met());
            }
        }
        if current.join(".git").symlink_metadata().is_ok() {
            return Walk::Missing {
                project,
                git: Some(Met {
                    path: shown(&up),
                    folder: current.to_owned(),
                }),
                start,
            };
        }
        up.push("..");
    }
    Walk::Missing {
        project,
        git: None,
        start,
    }
}

/// `up` as a folder: `.` for the working folder.
fn shown(up: &Path) -> PathBuf {
    if up.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        up.to_owned()
    }
}

/// The table that the TOML file at `file` holds, or the words of its error.
fn read(file: &Path) -> Result<toml::Table, String> {
    parsed(&fs::read_to_string(file).map_err(|error| error.to_string())?)
}

/// The table that the TOML of `text` holds, or the words of its error.
fn parsed(text: &str) -> Result<toml::Table, String> {
    text.parse::<toml::Table>().map_err(|error| {
        let at = error.span().map_or(0, |span| span.start);
        let before = text.get(..at).unwrap_or_default();
        let line = before.matches('\n').count() + 1;
        let column = before
            .rsplit('\n')
            .next()
            .unwrap_or_default()
            .chars()
            .count()
            + 1;
        format!(
            "TOML parse error at line {line}, column {column}: {}",
            error.message()
        )
    })
}

/// The table that `table` holds at the keys of `keys`, one inside the other.
fn inner<'a>(table: &'a toml::Table, keys: &[&str]) -> Option<&'a toml::Table> {
    let mut table = table;
    for key in keys {
        table = table.get(*key).and_then(toml::Value::as_table)?;
    }
    Some(table)
}

/// A path that starts at the root of the project. Only [`FromRoot::under`]
/// makes one, so no part strips the root from a path that it was handed.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FromRoot(PathBuf);

impl FromRoot {
    /// `path` from `root`, or `None` when `path` does not lie under `root`.
    #[must_use]
    pub fn under(root: &Path, path: &Path) -> Option<Self> {
        path.strip_prefix(root)
            .ok()
            .map(|path| Self(path.to_path_buf()))
    }

    /// The path that its file is read from, in the project at `root`.
    #[must_use]
    pub fn at(&self, root: &Path) -> PathBuf {
        root.join(&self.0)
    }

    /// The path from the root, as a line shows it.
    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }

    /// The path from the root, for a line to display.
    #[must_use]
    pub fn display(&self) -> std::path::Display<'_> {
        self.0.display()
    }
}

/// The path and the level of the user's file, where `variables` name a folder for it, and
/// then of the system's file. An earlier one overwrites a later one.
#[must_use]
pub fn machine_files(variables: &[(OsString, OsString)]) -> Vec<(PathBuf, Level)> {
    let users = users_file(variables).map(|path| (path, Level::User));
    let systems = (PathBuf::from("/etc/purba/purba.toml"), Level::System);
    users.into_iter().chain([systems]).collect()
}

/// The path of the user's file, from `XDG_CONFIG_HOME` or else from `HOME` in `variables`:
/// <https://specifications.freedesktop.org/basedir/0.8/#variables>
fn users_file(variables: &[(OsString, OsString)]) -> Option<PathBuf> {
    let folder = |wanted: &str| {
        let (_, value) = variables.iter().find(|(name, _)| name == wanted)?;
        Some(PathBuf::from(value)).filter(|path| path.is_absolute())
    };
    let config = folder("XDG_CONFIG_HOME").or_else(|| Some(folder("HOME")?.join(".config")))?;
    Some(config.join("purba/purba.toml"))
}

/// The user's file or the system's file. Its dials stand at the top of the file.
#[derive(Debug, Clone)]
pub struct MachineFile {
    level: Level,
    table: toml::Table,
}

impl MachineFile {
    /// The file at `path`, or `None` when no file is there.
    ///
    /// # Errors
    ///
    /// The words of the error of a file that cannot be read, or that is not TOML.
    pub fn read(path: &Path, level: Level) -> Result<Option<Self>, String> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Some(Self {
                level,
                table: parsed(&text)?,
            })),
            // A folder on the path can be a file.
            Err(error) if matches!(error.kind(), NotFound | NotADirectory) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }

    /// The value that the file sets for `dial`, with its level, if it sets one.
    ///
    /// # Errors
    ///
    /// The words of each error of the value.
    pub fn resolve<T>(&self, dial: &Dial<T>) -> Result<Option<Resolved<T>>, Vec<String>> {
        let value = self.table.get(dial.key).map(dial.read).transpose()?;
        Ok(value.map(|value| Resolved {
            value,
            level: self.level,
        }))
    }

    /// The words of each key that the file may not set, sorted by key. `own` holds the keys
    /// that it may set. `others` holds each other key of purba, which can change an outcome,
    /// beside what to do in place of it.
    #[must_use]
    pub fn refused(&self, own: &[&str], others: &[(&str, &str)]) -> Vec<String> {
        self.table
            .keys()
            .filter(|key| !own.contains(&key.as_str()))
            .map(|key| {
                if let Some((_, advice)) = others.iter().find(|(other, _)| other == key) {
                    return format!(
                        "{key} can change an outcome, so this file may not set it: {advice}"
                    );
                }
                let line = format!("{key} is no setting of purba");
                match purba_errors::either(&purba_errors::near(key, own)) {
                    Some(near) => format!("{line}; the nearest is {near}"),
                    None => line,
                }
            })
            .collect()
    }
}
