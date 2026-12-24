//! A term of a query, and its id resolved from the root.

use std::path::Path;

use purba_config::FromRoot;
pub use purba_query::Aliases;

use crate::TestId;
use crate::pattern::Patterns;
use crate::stage_one::{NoTestFile, named};
use crate::tag::Tags;
use crate::unnamed::{Kind, Unnamed, nearest_path};

/// A term whose id stage one resolved from the root.
#[derive(Debug, Clone)]
pub enum Term {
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
pub enum Reach {
    Every,
    Some,
    None,
}

impl Term {
    /// The term of `tree`, with each id resolved from `root`. `aliases` holds
    /// each alias that a bare word may name. `tags` holds each tag that a term
    /// may name.
    pub fn of(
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
    pub fn reach(&self, file: &FromRoot) -> Reach {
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
    pub fn picks(&self, candidate: &TestId) -> bool {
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
    pub fn leaves<'t>(&'t self, into: &mut Vec<&'t Self>) {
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

/// Whether the glob `glob` matches the path `file`, from the root. `*` and `?`
/// stay inside one part, and `**` crosses parts.
pub fn matches(glob: &str, file: &FromRoot) -> bool {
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
