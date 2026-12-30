//! The tests that a query names: stage one keeps the test files that a query
//! can reach by their paths, and selection picks the tests of each file that
//! stage two parses.

use std::fs;
use std::path::Path;

use purba_config::FromRoot;
use purba_parsing::Facts;
pub use purba_query::Aliases;

use crate::ledger::Ledger;
use crate::pattern::Patterns;
use crate::platform::Platform;
use crate::query::{Query, Unparsed};
use crate::stage_one::{TestFiles, test_files};
use crate::tag::Tags;
use crate::term::{Reach, Term, matches};
use crate::unnamed::{Kind, Unnamed, ids, nearest_parts};
use crate::{Selected, TestId, TestNames};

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

/// The path of each file of `@` that `query` reads, once its aliases expand.
#[must_use]
pub fn files_read(query: &Query, dials: &Dials) -> Vec<String> {
    let mut files = Vec::new();
    // `reach` gives the error of a query that does not expand.
    drop(query.expand(&dials.aliases, |path| {
        files.push(path.to_owned());
        Ok("a.py".to_owned())
    }));
    files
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
