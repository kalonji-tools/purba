//! Stage one: the test files under the root, read from the paths of the files
//! alone. It reads no file's text.

use std::fmt;
use std::path::Path;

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
    /// Each folder that the walk cannot read, by its path from the root, with
    /// the text of its error, in the order of the paths.
    pub unread: Vec<(FromRoot, String)>,
}

/// The test files under `path`, or under `root` when no path is given, and
/// each folder there that the walk cannot read. A test file's name matches a
/// pattern of `patterns`.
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
    let real = root
        .join(path)
        .canonicalize()
        .map_err(|_| NoTestFile::Missing)?;
    let relative = FromRoot::under(root, &real).ok_or(NoTestFile::Outside)?;
    if real.is_dir() {
        if let Some(skipped) = skipped(root, &relative) {
            return Err(skipped);
        }
        return Ok(walk(root, &real, patterns));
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
    Ok(TestFiles {
        files: vec![relative],
        unread: Vec::new(),
    })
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
/// and each folder there that the walk cannot read, by its path from `root`,
/// sorted.
fn walk(root: &Path, from: &Path, patterns: &Patterns) -> TestFiles {
    let mut found = TestFiles::default();
    for entry in walker(from).build() {
        match entry {
            Ok(entry) => {
                if entry.file_type().is_some_and(|kind| kind.is_file())
                    && patterns.matches(entry.file_name())
                    && let Some(path) = FromRoot::under(root, entry.path())
                {
                    match unnamable(&path) {
                        Some(words) => found.unread.push((path, words)),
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
    found
}

/// Prototype: the words that refuse a test file whose path from the root holds
/// a character that no id of a query can hold, or `None`. The words are the
/// form of the build: `PURBA_PROTO_WORDS` A (or unset), B or C.
fn unnamable(path: &FromRoot) -> Option<String> {
    let mut held: Vec<String> = Vec::new();
    for c in path.display().to_string().chars() {
        let id = c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | ':' | '[' | ']');
        let quoted = format!("\"{c}\"");
        if !id && !held.contains(&quoted) {
            held.push(quoted);
        }
    }
    let (last, rest) = held.split_last()?;
    let chars = if rest.is_empty() {
        last.clone()
    } else {
        format!("{} and {last}", rest.join(", "))
    };
    Some(match option_env!("PURBA_PROTO_WORDS") {
        Some("B") => format!(
            "[unnamed-path] the path holds {chars}, which an id cannot hold; rename the file"
        ),
        Some("C") => {
            format!("no query can name this file, because its path holds {chars}; rename it")
        }
        _ => format!("[unnamed-path] no query can name this file, because its path holds {chars}"),
    })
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
