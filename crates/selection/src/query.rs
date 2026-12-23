//! The tests that a query names: stage one keeps the test files that a query
//! can reach by their paths, and selection picks the tests of each file that
//! stage two parses.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Component, Path};

use purba_config::{Dial, FromRoot, kind};
use purba_parsing::Facts;
pub use purba_query::{Aliases, any_of};

use crate::pattern::Patterns;
use crate::purba_comment::Ledger;
use crate::stage_one::{NoTestFile, TestFiles, named, test_files};
use crate::tag::{Tags, Unheld};
use crate::{Selected, TestId, TestNames};

/// A query that parses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    tree: purba_query::Query,
}

impl Query {
    /// The query with each alias of `aliases` expanded, and each `@` replaced
    /// by the query of its file, whose text `read` gives.
    ///
    /// # Errors
    ///
    /// A call names no alias, hands an alias the wrong count of arguments, or
    /// the expansion nests deeper than 255 levels. A file of `@` cannot be
    /// read, its text does not parse, or its text holds `@`.
    fn expand(
        &self,
        aliases: &Aliases,
        read: impl FnMut(&str) -> io::Result<String>,
    ) -> Result<Self, Unparsed> {
        let tree = aliases.expand(&self.tree, read).map_err(Unparsed)?;
        Ok(Self { tree })
    }
}

/// Why the text of a query is no query, or why its aliases do not expand, in
/// the words of query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unparsed(purba_query::Refused);

impl fmt::Display for Unparsed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// The query that `text` holds. Each call of an alias and each `@` stay until
/// [`reach`] expands them.
///
/// # Errors
///
/// Why the text is no query.
pub fn query(text: &str) -> Result<Query, Unparsed> {
    purba_query::parse(text)
        .map(|tree| Query { tree })
        .map_err(Unparsed)
}

/// `[tool.purba.queries]`: the aliases of the project's file.
pub static QUERIES: Dial<Aliases> = Dial::new("queries", read_aliases, Aliases::default);

/// The aliases that the value of `queries` declares, or the words of each
/// error of the value.
fn read_aliases(value: &toml::Value) -> Result<Aliases, Vec<String>> {
    let toml::Value::Table(table) = value else {
        return Err(vec![format!(
            "queries under [tool.purba] is {}; write a table, such as [tool.purba.queries]",
            kind(value)
        )]);
    };
    let mut errors = Vec::new();
    let mut declared = Vec::new();
    for (key, value) in table {
        match value {
            toml::Value::String(text) => declared.push((key.as_str(), text.as_str())),
            _ => errors.push(format!(
                "{key} under [tool.purba.queries] is {}; write a query in a string, \
                 such as fast = \"!path(tests/slow/**)\"",
                kind(value)
            )),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    Aliases::new(declared, purba_errors::nearest)
}

/// The keys of `[tool.purba.platform]`: each system whose query it may hold.
const SYSTEMS: [&str; 2] = ["linux", "macos"];

/// The query of each system that `[tool.purba.platform]` names, by its key.
#[derive(Debug, Clone, Default)]
pub struct Platform {
    queries: Vec<(&'static str, purba_query::Query)>,
}

/// `[tool.purba.platform]`: the query of each system, which leaves out each
/// test file that it does not name when that system runs the tests.
pub static PLATFORM: Dial<Platform> = Dial::new("platform", read_platform, Platform::default);

/// The query of each system that the value of `platform` holds, or the words
/// of each error of the value.
fn read_platform(value: &toml::Value) -> Result<Platform, Vec<String>> {
    let toml::Value::Table(table) = value else {
        return Err(vec![format!(
            "platform under [tool.purba] is {}; write a table, such as [tool.purba.platform]",
            kind(value)
        )]);
    };
    let mut errors = Vec::new();
    let mut queries = Vec::new();
    for (key, value) in table {
        let under = format!("{key} under [tool.purba.platform]");
        let Some(system) = SYSTEMS.into_iter().find(|system| system == key) else {
            let line = format!("{under} is no system");
            errors.push(
                match purba_errors::either(&purba_errors::near(key, &SYSTEMS)) {
                    Some(system) => format!("{line}; the nearest is {system}"),
                    None => line,
                },
            );
            continue;
        };
        let toml::Value::String(text) = value else {
            errors.push(format!(
                "{under} is {}; write a query in a string, \
                 such as linux = \"!path(tests/macos/**)\"",
                kind(value)
            ));
            continue;
        };
        match purba_query::parse(text) {
            Err(refusal) => errors.push(format!("{under} is no query: {refusal}")),
            Ok(tree) => {
                let mut picking = Vec::new();
                tests_inside_a_file(&tree, &mut picking);
                queries.push((system, tree));
                errors.extend(picking.into_iter().map(|term| {
                    format!("{under} holds {term}; a platform's query takes ids of files and path(")
                }));
            }
        }
    }
    if errors.is_empty() {
        Ok(Platform { queries })
    } else {
        Err(errors)
    }
}

/// Pushes onto `into` each term of `tree` that picks tests inside a file, as
/// the tester typed it: a name, a call, the id of a test, or a file of `@`,
/// whose query can name any test.
fn tests_inside_a_file(tree: &purba_query::Query, into: &mut Vec<String>) {
    match tree {
        purba_query::Query::Id(text) if text.contains("::") => into.push(text.clone()),
        purba_query::Query::Id(_) | purba_query::Query::Path(_) => {}
        purba_query::Query::Name(text) => into.push(format!("name({text})")),
        purba_query::Query::Tag(text) => into.push(format!("tag({text})")),
        purba_query::Query::Call { name, .. } => into.push(format!("{name}(")),
        purba_query::Query::At(path) => into.push(format!("@{path}")),
        purba_query::Query::Not(term) => tests_inside_a_file(term, into),
        purba_query::Query::And(terms) | purba_query::Query::Or(terms) => {
            for term in terms {
                tests_inside_a_file(term, into);
            }
        }
    }
}

/// A term of a query that names nothing that purba read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unnamed {
    /// The path of an id, as the tester typed it, names no test file, for the
    /// reason of stage one.
    File(String, NoTestFile),
    /// The term, as the tester typed it, names nothing.
    Nothing {
        /// The term as the tester typed it.
        term: String,
        /// What kind of thing the term names.
        kind: Kind,
        /// The nearest thing of that kind that purba read, if any.
        nearest: Option<String>,
        /// How many test files the query reaches, of how many stage one found,
        /// where a file left out could hold what the term names.
        reached: Option<(usize, usize)>,
    },
    /// The tag of `tag(…)` is one that `[tool.purba.tags]` does not hold.
    Tag(Unheld),
}

/// The kind of thing that a term names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A folder, a file or a test.
    Id,
    /// A folder, a file or a test, or an alias, where an id is nearer than an
    /// alias.
    IdOrAlias,
    /// A folder, a file or a test, or an alias, where an alias is nearer.
    Alias,
    /// The name of a test.
    Name,
    /// A test file, by a glob.
    Path,
}

impl fmt::Display for Unnamed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(term, why) => write!(formatter, "{term} names no test file: {why}"),
            Self::Tag(unheld) => unheld.fmt(formatter),
            Self::Nothing {
                term,
                kind,
                nearest,
                reached,
            } => {
                let (what, near) = match kind {
                    Kind::Id => ("test", "the nearest is"),
                    Kind::IdOrAlias => ("test or alias", "the nearest is"),
                    Kind::Alias => ("test or alias", "the nearest alias is"),
                    Kind::Name => ("test", "the nearest name is"),
                    Kind::Path => ("test file", "the nearest is"),
                };
                write!(formatter, "{term} names no {what}")?;
                if let Some(nearest) = nearest {
                    write!(formatter, "; {near} {nearest}")?;
                }
                if let Some((reached, found)) = reached {
                    write!(
                        formatter,
                        "; the query reaches {reached} of {found} test files"
                    )?;
                }
                Ok(())
            }
        }
    }
}

/// A term whose id stage one resolved from the root.
#[derive(Debug, Clone)]
enum Term {
    /// A folder or a file, by its path from the root, or a test of a file,
    /// by the classes and the function after the file, joined by `::`.
    Id {
        text: String,
        path: FromRoot,
        test: Option<String>,
    },
    Name(String),
    Path(String),
    Tag(String),
    Not(Box<Self>),
    And(Vec<Self>),
    Or(Vec<Self>),
}

/// Whether a term picks a test of a file, judged from the file's path alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reach {
    Every,
    Some,
    None,
}

impl Term {
    /// The term of `tree`, with each id resolved from `root`. `aliases` holds
    /// each alias that a bare word may name. `tags` holds each tag that a term
    /// may name.
    fn of(
        tree: &purba_query::Query,
        root: &Path,
        patterns: &Patterns,
        found: &[FromRoot],
        aliases: &Aliases,
        tags: &Tags,
    ) -> Result<Self, Unnamed> {
        let each = |trees: &[purba_query::Query]| -> Result<Vec<Self>, Unnamed> {
            trees
                .iter()
                .map(|tree| Self::of(tree, root, patterns, found, aliases, tags))
                .collect()
        };
        Ok(match tree {
            purba_query::Query::Id(text) => resolve(text, root, patterns, found, aliases)?,
            purba_query::Query::Name(text) => Self::Name(text.clone()),
            purba_query::Query::Path(glob) => Self::Path(glob.clone()),
            purba_query::Query::Tag(tag) => {
                tags.hold(tag).map_err(Unnamed::Tag)?;
                Self::Tag(tag.clone())
            }
            purba_query::Query::Not(term) => Self::Not(Box::new(Self::of(
                term, root, patterns, found, aliases, tags,
            )?)),
            purba_query::Query::And(terms) => Self::And(each(terms)?),
            purba_query::Query::Or(terms) => Self::Or(each(terms)?),
            // A query that no alias expanded names no alias, and one that no
            // file expanded names no file.
            purba_query::Query::Call { name, .. } => {
                return Err(Unnamed::Nothing {
                    term: format!("{name}("),
                    kind: Kind::Id,
                    nearest: None,
                    reached: None,
                });
            }
            purba_query::Query::At(path) => {
                return Err(Unnamed::Nothing {
                    term: format!("@{path}"),
                    kind: Kind::Id,
                    nearest: None,
                    reached: None,
                });
            }
        })
    }

    /// Whether the term picks a test of the file at `file`, from the root.
    fn reach(&self, file: &FromRoot) -> Reach {
        match self {
            Self::Id { path, test, .. } => match test {
                _ if !file.as_path().starts_with(path.as_path()) => Reach::None,
                None => Reach::Every,
                Some(_) if file == path => Reach::Some,
                Some(_) => Reach::None,
            },
            Self::Name(_) | Self::Tag(_) => Reach::Some,
            Self::Path(glob) => {
                if matches(glob, file) {
                    Reach::Every
                } else {
                    Reach::None
                }
            }
            Self::Not(term) => match term.reach(file) {
                Reach::Every => Reach::None,
                Reach::Some => Reach::Some,
                Reach::None => Reach::Every,
            },
            Self::And(terms) => {
                let each: Vec<Reach> = terms.iter().map(|term| term.reach(file)).collect();
                if each.contains(&Reach::None) {
                    Reach::None
                } else if each.iter().all(|reach| *reach == Reach::Every) {
                    Reach::Every
                } else {
                    Reach::Some
                }
            }
            Self::Or(terms) => {
                let each: Vec<Reach> = terms.iter().map(|term| term.reach(file)).collect();
                if each.contains(&Reach::Every) {
                    Reach::Every
                } else if each.iter().all(|reach| *reach == Reach::None) {
                    Reach::None
                } else {
                    Reach::Some
                }
            }
        }
    }

    /// Whether the term picks `test`.
    fn picks(&self, candidate: &TestId) -> bool {
        match self {
            Self::Id { path, test, .. } => test.as_ref().map_or_else(
                || candidate.path.as_path().starts_with(path.as_path()),
                |test| {
                    candidate.path == *path
                        && (*test == after_the_file(candidate) || *test == of_the_test(candidate))
                },
            ),
            Self::Name(part) => candidate.function.contains(part.as_str()),
            Self::Tag(tag) => candidate.tags.contains(tag),
            Self::Path(glob) => matches(glob, &candidate.path),
            Self::Not(term) => !term.picks(candidate),
            Self::And(terms) => terms.iter().all(|term| term.picks(candidate)),
            Self::Or(terms) => terms.iter().any(|term| term.picks(candidate)),
        }
    }

    /// Each term of the tree that names a thing, in the order of the text.
    fn leaves<'t>(&'t self, into: &mut Vec<&'t Self>) {
        match self {
            Self::Not(term) => term.leaves(into),
            Self::And(terms) | Self::Or(terms) => {
                for term in terms {
                    term.leaves(into);
                }
            }
            _ => into.push(self),
        }
    }
}

/// The classes, the function and the case of `test`, joined by `::`: its id
/// after the path of its file.
pub fn after_the_file(test: &TestId) -> String {
    let mut parts = test.classes.clone();
    parts.push(test.function.clone());
    parts.extend(test.case.clone());
    parts.join("::")
}

/// The classes and the function of `test`, joined by `::`: the id of its test
/// after the path of its file, which picks each case of the test.
pub fn of_the_test(test: &TestId) -> String {
    let mut parts = test.classes.clone();
    parts.push(test.function.clone());
    parts.join("::")
}

/// The term of the id `text`, its path resolved from `root`.
fn resolve(
    text: &str,
    root: &Path,
    patterns: &Patterns,
    found: &[FromRoot],
    aliases: &Aliases,
) -> Result<Term, Unnamed> {
    let (typed, in_file) = text
        .split_once("::")
        .map_or((text, None), |(before, after)| {
            (before, Some(after.to_owned()))
        });
    let missing = || {
        let ids = nearest_path(typed, root, found);
        let alias = text
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))
            .then(|| aliases.nearest(text))
            .filter(|tied| !tied.is_empty());
        let fewest = |names: &[&str]| {
            names
                .iter()
                .map(|name| purba_errors::edits(text, name))
                .min()
        };
        let id_names: Vec<&str> = ids.iter().map(String::as_str).collect();
        let (kind, nearest) = alias.map_or_else(
            || (Kind::Id, purba_errors::either(&ids)),
            |tied| {
                let names: Vec<&str> = tied.iter().map(|&(name, _)| name).collect();
                match (fewest(&id_names), fewest(&names)) {
                    (Some(id), Some(alias)) if id < alias => {
                        (Kind::IdOrAlias, purba_errors::either(&ids))
                    }
                    _ => {
                        let forms: Vec<&str> = tied.iter().map(|&(_, form)| form).collect();
                        (Kind::Alias, purba_errors::either(&forms))
                    }
                }
            },
        );
        Unnamed::Nothing {
            term: text.to_owned(),
            kind,
            nearest,
            reached: None,
        }
    };
    let path = root
        .join(typed)
        .canonicalize()
        .ok()
        .and_then(|real| FromRoot::under(root, &real));
    let walked = path.as_ref().is_some_and(|path| {
        found
            .iter()
            .any(|file| file.as_path().starts_with(path.as_path()))
    });
    if !walked {
        match named(root, Path::new(typed), patterns) {
            Ok(_) => {}
            Err(NoTestFile::Missing) => return Err(missing()),
            Err(why) => return Err(Unnamed::File(text.to_owned(), why)),
        }
    }
    let path = path.ok_or_else(missing)?;
    if in_file.is_some() && !found.contains(&path) {
        return Err(missing());
    }
    Ok(Term::Id {
        text: text.to_owned(),
        path,
        test: in_file,
    })
}

/// Each id nearest to the path `typed`, among the test files `found`, part by
/// part: the first part that no test file has there takes each nearest part
/// that one has.
fn nearest_path(typed: &str, root: &Path, found: &[FromRoot]) -> Vec<String> {
    let typed = Path::new(typed);
    let under = FromRoot::under(root, typed);
    let typed = under.as_ref().map_or(typed, FromRoot::as_path);
    let parts: Vec<String> = typed
        .components()
        .filter_map(|part| match part {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    let candidates: Vec<Vec<String>> = found
        .iter()
        .map(|file| {
            file.as_path()
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect()
        })
        .collect();
    let (shared, tied) = nearest_parts(&parts, &candidates);
    ids(&shared, &tied, "/")
}

/// The parts of the candidates nearest to `parts`, part by part, up to the
/// first part that differs: each part that a candidate shares with `parts`,
/// then each part of a candidate nearest to the first part that none shares.
fn nearest_parts(parts: &[String], candidates: &[Vec<String>]) -> (Vec<String>, Vec<String>) {
    let mut near: Vec<String> = Vec::new();
    for part in parts {
        let mut here: Vec<&str> = Vec::new();
        for candidate in candidates {
            if candidate.starts_with(&near)
                && let Some(next) = candidate.get(near.len())
                && !here.contains(&next.as_str())
            {
                here.push(next);
            }
        }
        if here.contains(&part.as_str()) {
            near.push(part.clone());
            continue;
        }
        let tied = purba_errors::nearest(part, &here)
            .into_iter()
            .map(str::to_owned)
            .collect();
        return (near, tied);
    }
    (near, Vec::new())
}

/// Each id that the parts `shared` and one part of `tied` make, joined by
/// `separator`: `shared` alone where no part ties, and none where both are
/// empty.
fn ids(shared: &[String], tied: &[String], separator: &str) -> Vec<String> {
    if tied.is_empty() {
        return (!shared.is_empty())
            .then(|| shared.join(separator))
            .into_iter()
            .collect();
    }
    tied.iter()
        .map(|part| {
            let mut id = shared.to_vec();
            id.push(part.clone());
            id.join(separator)
        })
        .collect()
}

/// Whether the glob `glob` matches the path `file`, from the root. `*` and `?`
/// stay inside one part, and `**` crosses parts.
fn matches(glob: &str, file: &FromRoot) -> bool {
    let glob: Vec<char> = glob.chars().collect();
    let file: Vec<char> = file
        .as_path()
        .to_string_lossy()
        .replace('\\', "/")
        .chars()
        .collect();
    glob_matches(&glob, &file)
}

fn glob_matches(glob: &[char], text: &[char]) -> bool {
    match glob {
        [] => text.is_empty(),
        ['*', '*', '/', rest @ ..] => {
            glob_matches(rest, text)
                || text
                    .iter()
                    .enumerate()
                    .any(|(at, &c)| c == '/' && glob_matches(rest, &text[at + 1..]))
        }
        ['*', '*', rest @ ..] => (0..=text.len()).any(|at| glob_matches(rest, &text[at..])),
        ['*', rest @ ..] => {
            let end = text.iter().position(|&c| c == '/').unwrap_or(text.len());
            (0..=end).any(|at| glob_matches(rest, &text[at..]))
        }
        ['?', rest @ ..] => text
            .first()
            .is_some_and(|&c| c != '/' && glob_matches(rest, &text[1..])),
        [c, rest @ ..] => text.first() == Some(c) && glob_matches(rest, &text[1..]),
    }
}

/// What stage one kept for a query: the test files that it can reach, and the
/// query with each id resolved from the root.
#[derive(Debug, Clone)]
pub struct Reached {
    files: TestFiles,
    found: Vec<FromRoot>,
    term: Option<Term>,
    left: Option<(&'static str, usize)>,
    /// Each tag that a test may carry.
    tags: Tags,
    /// Each file that [`Reached::select`] read, by its path from the root,
    /// beside the names of its tests and the ledger of its suppressions.
    read: Vec<(FromRoot, TestNames, Ledger)>,
}

/// Why a run stops before stage two reads a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    /// An alias or a file of `@` does not expand.
    Query(Unparsed),
    /// An id of the query names no test file, or a tag names none that the
    /// table holds.
    Unnamed(Unnamed),
    /// The words of each term of a platform's query that names nothing,
    /// beside the key of its system.
    Platform(Vec<String>),
}

/// The value of each dial of selection. Each takes the default of its dial
/// by `Default`.
#[derive(Debug, Clone, Default)]
pub struct Dials {
    /// The patterns of a test file's name, under `test-files`.
    pub patterns: Patterns,
    /// The aliases of a query, under `[tool.purba.queries]`.
    pub aliases: Aliases,
    /// The query of each system, under `[tool.purba.platform]`.
    pub platform: Platform,
    /// Each tag that a test may carry, under `[tool.purba.tags]`.
    pub tags: Tags,
}

/// Stage one for `query`, once the aliases of `dials` and each file of `@`
/// expand it, less each test file that the query of the running system in
/// `dials` leaves out.
///
/// The tags of `dials` hold each tag that a test may carry. It keeps each
/// test file under `root` whose name matches a pattern of `dials`, and that
/// `query` can reach by its path, or each test file when no query is given.
/// Each id of the query starts at `root`, as does the path of each file of
/// `@`.
///
/// # Errors
///
/// In the order the call meets them:
///
/// - [`Stop::Query`]: a call names no alias, hands an alias the wrong count of
///   arguments, or the expansion nests deeper than 255 levels; or a file of
///   `@` cannot be read, its text does not parse, or its text holds `@`.
/// - [`Stop::Unnamed`]: an id names no test file. Stage one skips its path,
///   its file's name is no test file's, or no test file has its path. Or a
///   tag names none that the tags of `dials` hold.
/// - [`Stop::Platform`]: a term of a platform's query names nothing.
pub fn reach(root: &Path, query: Option<&Query>, dials: &Dials) -> Result<Reached, Stop> {
    let Dials {
        patterns,
        aliases,
        platform,
        tags,
    } = dials;
    let query = query
        .map(|query| query.expand(aliases, |path| fs::read_to_string(root.join(path))))
        .transpose()
        .map_err(Stop::Query)?;
    let mut reached =
        stage_one_for(root, query.as_ref(), patterns, aliases, tags).map_err(Stop::Unnamed)?;
    reached.left = reached
        .leave_out(root, patterns, platform)
        .map_err(Stop::Platform)?;
    Ok(reached)
}

/// Stage one for `query`, whose aliases and files of `@` expanded.
///
/// # Errors
///
/// An id names no test file.
fn stage_one_for(
    root: &Path,
    query: Option<&Query>,
    patterns: &Patterns,
    aliases: &Aliases,
    tags: &Tags,
) -> Result<Reached, Unnamed> {
    let all = test_files(root, None, patterns).unwrap_or_default();
    let Some(Query { tree }) = query else {
        return Ok(Reached {
            found: all.files.clone(),
            files: all,
            term: None,
            left: None,
            tags: tags.clone(),
            read: Vec::new(),
        });
    };
    let term = Term::of(tree, root, patterns, &all.files, aliases, tags)?;
    let files = TestFiles {
        files: all
            .files
            .iter()
            .filter(|file| term.reach(file) != Reach::None)
            .cloned()
            .collect(),
        unread: all
            .unread
            .iter()
            .filter(|(folder, _)| reaches_into(&term, folder))
            .cloned()
            .collect(),
    };
    Ok(Reached {
        files,
        found: all.files,
        term: Some(term),
        left: None,
        tags: tags.clone(),
        read: Vec::new(),
    })
}

/// Whether `term` can pick a test of a file at or under `folder`.
fn reaches_into(term: &Term, folder: &FromRoot) -> bool {
    match term {
        Term::Id { path, .. } => {
            let (folder, path) = (folder.as_path(), path.as_path());
            folder.starts_with(path) || path.starts_with(folder)
        }
        Term::Name(_) | Term::Path(_) | Term::Tag(_) | Term::Not(_) => true,
        Term::And(terms) => terms.iter().all(|term| reaches_into(term, folder)),
        Term::Or(terms) => terms.iter().any(|term| reaches_into(term, folder)),
    }
}

impl Reached {
    /// The test files that the query reaches, and each path there that
    /// [`TestFiles::unread`] holds.
    #[must_use]
    pub const fn files(&self) -> &TestFiles {
        &self.files
    }

    /// The running system, and the count of the test files that the run's
    /// query reaches and the system's query under `[tool.purba.platform]`
    /// leaves out, when it leaves out any.
    #[must_use]
    pub const fn left_out(&self) -> Option<(&'static str, usize)> {
        self.left
    }

    /// Each folder that stage one cannot read, and each folder or test file
    /// whose path no id can hold, by its path from the root, beside its project
    /// error, in the order of the paths.
    #[must_use]
    pub fn unread(&self) -> Vec<(FromRoot, purba_errors::Error)> {
        self.files
            .unread
            .iter()
            .map(|(folder, words)| (folder.clone(), purba_errors::Error::project(words.clone())))
            .collect()
    }

    /// What selection makes of the module at `path`, from its `facts`, with
    /// only the tests that the query picks. See [`crate::select`]. It keeps
    /// the names of each test of the module for [`Reached::check`]. It also
    /// keeps the ledger of the module's suppressions, and judges there each
    /// suppression of a check that selection sees.
    pub fn select(&mut self, path: &FromRoot, facts: &Facts<'_>) -> Selected {
        let term = self.term.as_ref();
        let (selected, names, ledger) = crate::select_by(path, facts, &self.tags, &|test| {
            term.is_none_or(|term| term.picks(test))
        });
        self.read.push((path.clone(), names, ledger));
        selected
    }

    /// Judges each suppression of a check that execution sees that reaches
    /// `test`, from what the suppressions of its case gave. Selection judged
    /// each one of a check that it sees as it read the file.
    pub fn judge(&mut self, test: &TestId, suppressed: &purba_errors::Suppressed) {
        if let Some((_, _, ledger)) = self.read.iter_mut().find(|(path, ..)| path == test.path()) {
            ledger.ran(test, suppressed);
        }
    }

    /// The project error of each unused suppression of each file that
    /// [`Reached::select`] read, beside its path. The errors keep the order of
    /// the paths, then source order.
    #[must_use]
    pub fn unused(&self) -> Vec<(FromRoot, purba_errors::Error)> {
        self.read
            .iter()
            .flat_map(|(path, _, ledger)| {
                ledger
                    .unused()
                    .into_iter()
                    .map(move |words| (path.clone(), purba_errors::Error::project(words)))
            })
            .collect()
    }

    /// The project error of each tag that the table registers and that no test
    /// carries, by its name. It judges the table only when
    /// [`Reached::select`] read each test file that stage one found, and no
    /// folder stood unread. Otherwise it gives none.
    #[must_use]
    pub fn unused_tags(&self) -> Vec<purba_errors::Error> {
        let read_each = self.files.unread.is_empty()
            && self
                .found
                .iter()
                .all(|file| self.read.iter().any(|(path, ..)| path == file));
        if !read_each {
            return Vec::new();
        }
        self.tags
            .registered()
            .iter()
            .filter(|tag| {
                !self
                    .read
                    .iter()
                    .any(|(_, names, _)| names.tags.contains(tag))
            })
            .map(|tag| {
                purba_errors::Error::project(format!(
                    "no test carries the tag \"{tag}\" of [tool.purba.tags]"
                ))
            })
            .collect()
    }

    /// The first term of the query, in the order of its text, that names
    /// nothing in the files that [`Reached::select`] read. A file of
    /// [`Reached::files`] that it did not read counts as one that did not
    /// parse.
    ///
    /// # Errors
    ///
    /// That term, and its nearest of the same kind.
    pub fn check(&self) -> Result<(), Unnamed> {
        let Some(term) = &self.term else {
            return Ok(());
        };
        let names_of = |file: &FromRoot| {
            self.read
                .iter()
                .find(|(path, ..)| path == file)
                .map(|(_, names, _)| names)
        };
        let counted = (self.files.files.len() < self.found.len())
            .then_some((self.files.files.len(), self.found.len()));
        let mut leaves = Vec::new();
        term.leaves(&mut leaves);
        for leaf in leaves {
            match leaf {
                Term::Id {
                    text,
                    path,
                    test: Some(test),
                } => {
                    if !self.files.files.contains(path) {
                        return Err(Unnamed::Nothing {
                            term: text.clone(),
                            kind: Kind::Id,
                            nearest: None,
                            reached: counted,
                        });
                    }
                    let Some(names) = names_of(path) else {
                        continue;
                    };
                    if names.ids.contains(test) {
                        continue;
                    }
                    let parts: Vec<String> = test.split("::").map(str::to_owned).collect();
                    let candidates: Vec<Vec<String>> = names
                        .ids
                        .iter()
                        .map(|name| name.split("::").map(str::to_owned).collect())
                        .collect();
                    let (more, tied) = nearest_parts(&parts, &candidates);
                    let mut shared = vec![path.display().to_string()];
                    shared.extend(more);
                    return Err(Unnamed::Nothing {
                        term: text.clone(),
                        kind: Kind::Id,
                        nearest: purba_errors::either(&ids(&shared, &tied, "::")),
                        reached: None,
                    });
                }
                Term::Name(text) => {
                    let names: Vec<&str> = self
                        .read
                        .iter()
                        .flat_map(|(_, names, _)| names.functions.iter().map(String::as_str))
                        .collect();
                    let unparsed = self.files.files.iter().any(|file| names_of(file).is_none());
                    if unparsed || names.iter().any(|name| name.contains(text.as_str())) {
                        continue;
                    }
                    return Err(Unnamed::Nothing {
                        term: format!("name({text})"),
                        kind: Kind::Name,
                        nearest: purba_errors::either(&purba_errors::nearest(text, &names)),
                        reached: counted,
                    });
                }
                Term::Path(glob) => {
                    if let Some(unnamed) = self.unnamed_path(glob) {
                        return Err(unnamed);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// `path(glob)`, with the nearest test file, when no test file that stage
    /// one found matches `glob`.
    fn unnamed_path(&self, glob: &str) -> Option<Unnamed> {
        if self.found.iter().any(|file| matches(glob, file)) {
            return None;
        }
        let fixed = glob.split(['*', '?']).next().unwrap_or_default();
        let shown: Vec<String> = self
            .found
            .iter()
            .map(|file| file.display().to_string())
            .collect();
        let shown: Vec<&str> = shown.iter().map(String::as_str).collect();
        Some(Unnamed::Nothing {
            term: format!("path({glob})"),
            kind: Kind::Path,
            nearest: purba_errors::either(&purba_errors::nearest(fixed, &shown)),
            reached: None,
        })
    }

    /// Checks the query of each system of `platform` against the test files
    /// that stage one found, and keeps only the files that the query of the
    /// running system names. Each id of a query starts at `root`.
    ///
    /// Returns the running system and the count of the files that the query
    /// reached and its query left out, when it left out any.
    ///
    /// # Errors
    ///
    /// The words of each term that names nothing, beside the key of its
    /// system.
    fn leave_out(
        &mut self,
        root: &Path,
        patterns: &Patterns,
        platform: &Platform,
    ) -> Result<Option<(&'static str, usize)>, Vec<String>> {
        let mut errors = Vec::new();
        let mut left = None;
        for &(system, ref tree) in &platform.queries {
            let unnamed =
                |unnamed: Unnamed| format!("{system} under [tool.purba.platform]: {unnamed}");
            let term = match Term::of(
                tree,
                root,
                patterns,
                &self.found,
                &Aliases::default(),
                &Tags::default(),
            ) {
                Ok(term) => term,
                Err(refusal) => {
                    errors.push(unnamed(refusal));
                    continue;
                }
            };
            let mut leaves = Vec::new();
            term.leaves(&mut leaves);
            let before = errors.len();
            for leaf in leaves {
                if let Term::Path(glob) = leaf {
                    errors.extend(self.unnamed_path(glob).map(unnamed));
                }
            }
            if errors.len() > before || system != std::env::consts::OS {
                continue;
            }
            let reached = self.files.files.len();
            self.files
                .files
                .retain(|file| term.reach(file) != Reach::None);
            self.files
                .unread
                .retain(|(folder, _)| reaches_into(&term, folder));
            let count = reached - self.files.files.len();
            left = (count > 0).then_some((system, count));
        }
        if errors.is_empty() {
            Ok(left)
        } else {
            Err(errors)
        }
    }
}
