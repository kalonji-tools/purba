//! Stage one: the test files under the root, read from the paths of the files
//! alone. It reads no file's text.

use std::fmt;
use std::path::{Path, PathBuf};

use ignore::WalkBuilder;
use purba_config::FromRoot;

use crate::pattern::{Patterns, listed};

/// Why a path names no test file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoTestFile {
    /// The path names a file whose name matches no pattern of the list.
    Name(Patterns),
    /// A `.gitignore` of the project ignores this file or folder, by its path
    /// from the root, which is the path or lies on the way to it.
    Ignored(FromRoot),
    /// This file or folder, by its path from the root, is hidden, and is the
    /// path or lies on the way to it.
    Hidden(FromRoot),
    /// No file or folder has the path.
    Missing,
    /// The path lies outside the root.
    Outside,
}

impl fmt::Display for NoTestFile {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(patterns) => match patterns.each().as_slice() {
                [one] => write!(formatter, "its name does not match {one}"),
                each => write!(formatter, "its name matches none of {}", listed(each)),
            },
            Self::Ignored(path) => write!(
                formatter,
                "stage one skips {}, which a .gitignore ignores",
                path.display()
            ),
            Self::Hidden(path) => write!(
                formatter,
                "stage one skips {}, a hidden file or folder",
                path.display()
            ),
            Self::Missing => write!(formatter, "no file or folder has that path"),
            Self::Outside => write!(formatter, "it is outside the root"),
        }
    }
}

/// What stage one found under a path.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TestFiles {
    /// Each test file, by its path from the root, in the order of the paths.
    pub files: Vec<FromRoot>,
    /// Each folder that the walk cannot read, with the text of its error, and
    /// each folder or test file whose path no id can hold, with the words that
    /// refuse it. Each is by its path from the root, in the order of the
    /// paths. One folder refuses each test file under it.
    pub unread: Vec<(FromRoot, String)>,
}

/// The test files under `path`, or under `root` when no path is given, and
/// each path there that [`TestFiles::unread`] holds. A test file's name
/// matches a pattern of `patterns`.
///
/// Each is named by its path from `root`. `root` is canonical. A relative
/// `path` starts at `root`, and an absolute one must lie under it.
///
/// The walk skips each hidden file or folder below `root`, and each one that
/// a `.gitignore` of the project ignores, as git reads it, up to the folder
/// that holds `.git`. It reads no global file of git, no `.git/info/exclude`
/// and no `.ignore`. Outside git, it ignores nothing. It follows no symbolic
/// link.
///
/// # Errors
///
/// Why `path` names no test file.
pub fn test_files(
    root: &Path,
    path: Option<&Path>,
    patterns: &Patterns,
) -> Result<TestFiles, NoTestFile> {
    let Some(path) = path else {
        return Ok(walk(root, root, patterns));
    };
    let (real, relative) = named(root, path, patterns)?;
    if real.is_dir() {
        return Ok(walk(root, &real, patterns));
    }
    Ok(TestFiles {
        files: vec![relative],
        unread: Vec::new(),
    })
}

/// The real path of `path` and its path from `root`, where `path` names a
/// folder that the walk enters or a test file. It reads the folders on the way
/// to `path`, and walks none.
///
/// # Errors
///
/// Why `path` names no test file.
pub fn named(
    root: &Path,
    path: &Path,
    patterns: &Patterns,
) -> Result<(PathBuf, FromRoot), NoTestFile> {
    let real = root
        .join(path)
        .canonicalize()
        .map_err(|_| NoTestFile::Missing)?;
    let relative = FromRoot::under(root, &real).ok_or(NoTestFile::Outside)?;
    if real.is_dir() {
        if let Some(skipped) = skipped(root, &relative) {
            return Err(skipped);
        }
        return Ok((real, relative));
    }
    if let Some(skipped) = real
        .parent()
        .and_then(|folder| FromRoot::under(root, folder))
        .and_then(|folder| skipped(root, &folder))
    {
        return Err(skipped);
    }
    if !real.file_name().is_some_and(|name| patterns.matches(name)) {
        return Err(NoTestFile::Name(patterns.clone()));
    }
    if !entered(&real) {
        return Err(not_entered(relative));
    }
    Ok((real, relative))
}

/// The walk of stage one from `from`, a folder at or under the root.
fn walker(from: &Path) -> WalkBuilder {
    let mut builder = WalkBuilder::new(from);
    builder
        .standard_filters(false)
        .hidden(true)
        .parents(true)
        .git_ignore(true)
        .require_git(true)
        .follow_links(false);
    builder
}

/// Each test file under `from`, whose name matches a pattern of `patterns`,
/// and each path there that [`TestFiles::unread`] holds, by its path from
/// `root`, sorted.
fn walk(root: &Path, from: &Path, patterns: &Patterns) -> TestFiles {
    let mut found = TestFiles::default();
    for entry in walker(from).build() {
        match entry {
            Ok(entry) => {
                if entry.file_type().is_some_and(|kind| kind.is_file())
                    && patterns.matches(entry.file_name())
                    && let Some(path) = FromRoot::under(root, entry.path())
                {
                    match unnamable(root, &path) {
                        Some(refused) => found.unread.push(refused),
                        None => found.files.push(path),
                    }
                }
            }
            Err(error) => {
                if let Some(unread) = unread(root, &error) {
                    found.unread.push(unread);
                }
            }
        }
    }
    found.files.sort();
    found.unread.sort();
    found.unread.dedup();
    found
}

/// The outermost folder on `path` whose name holds a character that no id can
/// hold, or `::`, or else `path` itself, by its path from `root`, with the
/// words that refuse it. `None` where an id can hold `path`.
fn unnamable(root: &Path, path: &FromRoot) -> Option<(FromRoot, String)> {
    let mut at = root.to_path_buf();
    let mut parts = path.as_path().components().peekable();
    while let Some(part) = parts.next() {
        at.push(part);
        let name = part.as_os_str().to_string_lossy();
        let mut held: Vec<String> = Vec::new();
        for (index, c) in name.char_indices() {
            // An id ends its path at the first `::`.
            let quoted = if !purba_query::is_word(c) {
                format!("\"{c}\"")
            } else if name[index..].starts_with("::") {
                "\"::\"".to_owned()
            } else {
                continue;
            };
            if !held.contains(&quoted) {
                held.push(quoted);
            }
        }
        if held.is_empty() {
            continue;
        }
        let what = if parts.peek().is_some() {
            "folder"
        } else {
            "file"
        };
        return Some((
            FromRoot::under(root, &at)?,
            format!(
                "[unnamed-path] the path holds {}, which an id cannot hold; rename the {what}",
                listed(&held)
            ),
        ));
    }
    None
}

/// The folder that `error` names, by its path from `root`, with the text of
/// the innermost error of the system under it, or `None` where `error` names
/// no path under `root`.
fn unread(root: &Path, error: &ignore::Error) -> Option<(FromRoot, String)> {
    let mut error = error;
    let path = loop {
        match error {
            ignore::Error::WithPath { path, .. } => break path,
            ignore::Error::WithDepth { err, .. } | ignore::Error::WithLineNumber { err, .. } => {
                error = err;
            }
            _ => return None,
        }
    };
    let path = FromRoot::under(root, path)?;
    let mut text: &dyn std::error::Error = match error.io_error() {
        Some(io) => io,
        None => error,
    };
    while let Some(inner) = text.source() {
        text = inner;
    }
    Some((path, text.to_string()))
}

/// The first folder on the way from `root` to `folder`, `folder` among them,
/// that the walk does not enter, and why.
fn skipped(root: &Path, folder: &FromRoot) -> Option<NoTestFile> {
    let mut on_the_way = root.to_path_buf();
    for part in folder.as_path() {
        on_the_way.push(part);
        if !entered(&on_the_way) {
            return FromRoot::under(root, &on_the_way).map(not_entered);
        }
    }
    None
}

/// Why the walk does not enter `path`, a file or folder by its path from the
/// root: it is hidden when its name starts with `.`, and ignored otherwise.
fn not_entered(path: FromRoot) -> NoTestFile {
    if path
        .as_path()
        .file_name()
        .is_some_and(|name| name.as_encoded_bytes().starts_with(b"."))
    {
        NoTestFile::Hidden(path)
    } else {
        NoTestFile::Ignored(path)
    }
}

/// Whether the walk of the folder that holds `path` reaches `path`.
fn entered(path: &Path) -> bool {
    let Some(parent) = path.parent() else {
        return true;
    };
    walker(parent)
        .max_depth(Some(1))
        .build()
        .filter_map(Result::ok)
        .any(|entry| entry.depth() == 1 && entry.path() == path)
}
