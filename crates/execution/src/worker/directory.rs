//! The temporary directory of a case. purba makes one for each process of a
//! case, and removes it once that process ended. The process points `TMPDIR`
//! and `tempfile` at it, and puts it back after each reader.
//!
//! PROTOTYPE of #1788, never merged. `PURBA_PROTO_LEFT` and `PURBA_PROTO_BACK`
//! pick the words of its two lines.

use std::ffi::OsStr;
use std::fs::{self, File, FileTimes, Metadata, Permissions};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use pyo3::types::PyAnyMethods;
use pyo3::{PyResult, Python};

/// What a step on the directory failed at: the path, and why.
pub struct Failed(pub PathBuf, pub io::Error);

type Done = Result<(), Failed>;

fn at<T>(path: &Path, gave: io::Result<T>) -> Result<T, Failed> {
    gave.map_err(|error| Failed(path.to_path_buf(), error))
}

impl Failed {
    /// The words of the operating system, with no number.
    pub fn why(&self) -> String {
        let words = self.1.to_string();
        words
            .split_once(" (os error")
            .map_or(words.clone(), |(why, _)| why.to_owned())
    }

    /// The path that failed, from `directory`.
    pub fn within(&self, directory: &Path) -> String {
        let inside = self.0.strip_prefix(directory).unwrap_or(&self.0);
        inside.display().to_string()
    }
}

/// Makes a directory that only this user reads, in the first of the folders
/// that `tempfile` tries and that takes one:
/// <https://github.com/python/cpython/blob/v3.14.4/Lib/tempfile.py#L157-L181>
pub fn make() -> Result<PathBuf, Failed> {
    let named = ["TMPDIR", "TEMP", "TMP"].into_iter().filter_map(std::env::var_os);
    let mut last = Failed(PathBuf::from("/tmp"), io::ErrorKind::NotFound.into());
    for folder in named.map(PathBuf::from).chain(["/tmp".into(), "/var/tmp".into()]) {
        match at(&folder, make_in(&folder)) {
            Ok(directory) => return Ok(directory),
            Err(failed) => last = failed,
        }
    }
    Err(last)
}

fn make_in(folder: &Path) -> io::Result<PathBuf> {
    let template = std::path::absolute(folder)?.join("purba-XXXXXX");
    let mut bytes = template.as_os_str().as_bytes().to_vec();
    bytes.push(0);
    // SAFETY: `bytes` ends with a NUL, and `mkdtemp` writes only over its six `X`.
    if unsafe { libc::mkdtemp(bytes.as_mut_ptr().cast()) }.is_null() {
        return Err(io::Error::last_os_error());
    }
    bytes.pop();
    Ok(PathBuf::from(OsStr::from_bytes(&bytes)))
}

/// Where the first copy of `directory` sits: beside it.
fn copy_of(directory: &Path) -> PathBuf {
    directory.with_extension("first")
}

/// Whether purba unlocks a folder that it empties. It does for a folder whose
/// lock is no fault of the test.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Locks {
    Open,
    Stay,
}

/// Removes `directory` and its first copy.
pub fn remove(directory: &Path, locks: Locks) -> Done {
    for (whole, locks) in [(&*copy_of(directory), Locks::Open), (directory, locks)] {
        if whole.symlink_metadata().is_ok() {
            remove_whole(whole, locks)?;
        }
    }
    Ok(())
}

fn remove_whole(directory: &Path, locks: Locks) -> Done {
    empty(directory, locks)?;
    at(directory, fs::remove_dir(directory))
}

/// Removes each entry of `directory`, and follows no link.
fn empty(directory: &Path, locks: Locks) -> Done {
    if locks == Locks::Open {
        at(directory, fs::set_permissions(directory, Permissions::from_mode(0o700)))?;
    }
    for entry in at(directory, fs::read_dir(directory))? {
        let entry = at(directory, entry)?;
        let path = entry.path();
        if at(&path, entry.file_type())?.is_dir() {
            remove_whole(&path, locks)?;
        } else {
            at(&path, fs::remove_file(&path))?;
        }
    }
    Ok(())
}

/// Makes the empty directory `to` the same as `from`.
fn same(from: &Path, to: &Path) -> Done {
    let is = at(from, from.metadata())?;
    fill(from, to)?;
    at(to, same_times(&is, to))
}

/// Copies each entry of `from` into `to`, with its mode and its times, and
/// follows no link.
fn fill(from: &Path, to: &Path) -> Done {
    for entry in at(from, fs::read_dir(from))? {
        let entry = at(from, entry)?;
        let (path, copy) = (entry.path(), to.join(entry.file_name()));
        let is = at(&path, entry.metadata())?;
        if is.is_symlink() {
            at(&path, fs::read_link(&path).and_then(|to| symlink(to, &copy)))?;
            continue;
        }
        if is.is_dir() {
            at(&copy, fs::create_dir(&copy))?;
            fill(&path, &copy)?;
        } else {
            at(&path, copies(&is))?;
            at(&path, fs::copy(&path, &copy))?;
        }
        at(&copy, same_times(&is, &copy))?;
    }
    Ok(())
}

/// Refuses a file that a copy cannot stand for: no regular file, one with a
/// second name, or one with a hole, which a copy would fill.
fn copies(is: &Metadata) -> io::Result<()> {
    if is.is_file() && is.nlink() == 1 && is.blocks() * 512 >= is.len() {
        return Ok(());
    }
    Err(io::Error::other("a copy cannot stand for it"))
}

fn same_times(is: &Metadata, copy: &Path) -> io::Result<()> {
    let times = FileTimes::new()
        .set_accessed(is.accessed()?)
        .set_modified(is.modified()?);
    // A file that nobody may read opens for no time, so the mode comes last.
    File::open(copy)?.set_times(times)?;
    fs::set_permissions(copy, is.permissions())
}

/// The directory of this process, and why a put-back failed, once one did.
static HELD: Mutex<Option<PathBuf>> = Mutex::new(None);
static NOT_BACK: Mutex<Option<String>> = Mutex::new(None);

/// Points `TMPDIR` and `tempfile` at `directory`. A `tempfile` that no import
/// ran yet reads `TMPDIR` as it first looks.
pub fn point(py: Python<'_>, directory: &Path) -> PyResult<()> {
    *HELD.lock().unwrap_or_else(PoisonError::into_inner) = Some(directory.to_path_buf());
    let path = directory.as_os_str();
    py.import("os")?
        .getattr("environ")?
        .set_item("TMPDIR", path)?;
    if let Ok(tempfile) = py
        .import("sys")?
        .getattr("modules")?
        .get_item("tempfile")
    {
        tempfile.setattr("tempdir", path)?;
    }
    Ok(())
}

/// The directory of a case as it was before the first reader.
pub struct First {
    directory: PathBuf,
    working: Option<PathBuf>,
}

impl First {
    /// Copies the directory of this process beside it. `None` when it cannot, or
    /// when a put-back could not empty the directory.
    pub fn copy() -> Option<Self> {
        let directory = HELD
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()?;
        let copy = copy_of(&directory);
        let whole = fs::canonicalize(&directory).ok()?;
        fs::create_dir(&copy).ok()?;
        same(&directory, &copy).ok()?;
        let working = std::env::current_dir()
            .ok()
            .filter(|working| working.starts_with(&whole));
        Some(Self { directory, working })
    }

    /// Puts the directory back. Keeps why, when it cannot, and `text` is the
    /// expectation that the reader read.
    pub fn put_back(&self, text: usize) -> bool {
        // The rating runs a put-back that fails where a folder is locked, since a
        // folder that another user owns needs that user.
        let locks = match std::env::var_os("PURBA_PROTO_LOCKS") {
            Some(_) => {
                unlock_as(&copy_of(&self.directory), &self.directory);
                Locks::Stay
            }
            None => Locks::Open,
        };
        let done = empty(&self.directory, locks)
            .and_then(|()| same(&copy_of(&self.directory), &self.directory))
            .and_then(|()| match &self.working {
                Some(working) => at(working, std::env::set_current_dir(working)),
                None => Ok(()),
            });
        let Err(failed) = done else {
            return true;
        };
        *NOT_BACK.lock().unwrap_or_else(PoisonError::into_inner) =
            Some(not_back(&failed, &self.directory, text));
        false
    }
}

/// Unlocks each folder of `directory` that has the mode that the act gave it, as
/// the first copy `copy` shows it. A folder that only a reader locked then stands
/// for one that another user owns. Only the rating calls this.
fn unlock_as(copy: &Path, directory: &Path) {
    let mode = |path: &Path| path.symlink_metadata().ok().filter(Metadata::is_dir).map(|is| is.mode());
    if mode(copy).is_some() && mode(copy) == mode(directory) {
        drop(fs::set_permissions(directory, Permissions::from_mode(0o700)));
        for entry in fs::read_dir(copy).into_iter().flatten().flatten() {
            unlock_as(&entry.path(), &directory.join(entry.file_name()));
        }
    }
}

/// Takes the line of a put-back that failed: its check and its words.
pub fn failed() -> Option<(String, String)> {
    let words = NOT_BACK
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()?;
    let (check, words) = words.split_once('|')?;
    Some((check.to_owned(), words.to_owned()))
}

/// The words of a directory that purba could not remove.
pub fn left(failed: &Failed, directory: &Path) -> String {
    let (why, inside, whole) = (
        failed.why(),
        failed.within(directory),
        directory.display().to_string(),
    );
    match std::env::var("PURBA_PROTO_LEFT").as_deref() {
        Ok("the-case-left") => {
            format!("the case left {inside} in its temporary directory {whole}, and purba cannot remove it: {why}")
        }
        Ok("way-out") => {
            format!("the case left {inside} in its temporary directory {whole}, and purba cannot remove it: {why}; let the test make it removable before it ends")
        }
        Ok("fix-in-the-act") => {
            // A folder that purba cannot list is the locked one itself.
            let locked = if failed.0.is_dir() && fs::read_dir(&failed.0).is_err() { "it" } else { "its folder" };
            format!("the case left {inside} in its temporary directory {whole}, and purba cannot remove it: {why}; remove it in the act, or unlock {locked} there")
        }
        _ => format!("purba cannot remove the temporary directory of the case, {whole}: {inside}: {why}"),
    }
}

/// The check and the words of a put-back that failed, with `@@` for the text of
/// the expectation at `index`.
fn not_back(failed: &Failed, directory: &Path, index: usize) -> String {
    let (why, inside) = (failed.why(), failed.within(directory));
    match std::env::var("PURBA_PROTO_BACK").as_deref() {
        Ok("changed-in-reading") => format!(
            "temporary-directory-changed-in-reading|@{index}@ changed the case's temporary directory as purba read it alone, and purba cannot put {inside} back: {why}"
        ),
        Ok("cause-and-step") => format!(
            "temporary-directory-changed-in-reading|@{index}@ changed the case's temporary directory as purba read it alone, and purba cannot put {inside} back: {why}; make that change in the act"
        ),
        Ok("reading-not-undone") => format!(
            "reading-not-undone|purba read @{index}@ alone, and cannot undo what that did to {inside} in the case's temporary directory: {why}; change it in the act"
        ),
        _ => format!(
            "temporary-directory-not-put-back|purba cannot put the case's temporary directory back after it read @{index}@ alone: {inside}: {why}"
        ),
    }
}
