//! A term of a query that names nothing, and the ids nearest to it.

use std::fmt;
use std::path::{Component, Path};

use purba_config::FromRoot;

use crate::stage_one::NoTestFile;
use crate::tag::Unheld;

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

/// Each id nearest to the path `typed`, among the test files `found`, part by
/// part: the first part that no test file has there takes each nearest part
/// that one has.
pub fn nearest_path(typed: &str, root: &Path, found: &[FromRoot]) -> Vec<String> {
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
pub fn nearest_parts(parts: &[String], candidates: &[Vec<String>]) -> (Vec<String>, Vec<String>) {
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
pub fn ids(shared: &[String], tied: &[String], separator: &str) -> Vec<String> {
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
