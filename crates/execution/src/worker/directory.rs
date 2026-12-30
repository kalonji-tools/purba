//! The temporary directory of a case. purba makes one for each process that
//! runs the test, and removes it once that process ended. The process points
//! `TMPDIR` and `tempfile` at it, and puts it back after each reader.
//!
//! The case can put a link in the place of anything here, also of the directory
//! itself. So no step follows a link, and a removal leaves what a link names.

use std::env;
use std::ffi::OsStr;
use std::fs::{self, DirBuilder, FileTimes, Metadata, Permissions};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt, lchown, symlink};
use std::path::{Path, PathBuf};

use pyo3::types::PyAnyMethods;
use pyo3::{PyResult, Python};

/// A step that the operating system refused: the path, and why.
#[derive(Debug)]
struct Failed {
    path: PathBuf,
    error: io::Error,
}

/// `gave`, where an error names `path`.
fn at<T>(path: &Path, gave: io::Result<T>) -> Result<T, Failed> {
    gave.map_err(|error| Failed {
        path: path.to_path_buf(),
        error,
    })
}

impl Failed {
    /// The words of the operating system, with no number.
    fn why(&self) -> String {
        let words = self.error.to_string();
        match words.split_once(" (os error") {
            Some((why, _)) => why.to_owned(),
            None => words,
        }
    }

    /// The path as the case knows it: from `directory`, or whole when it is no
    /// entry of the directory or of its first copy.
    fn within(&self, directory: &Path) -> String {
        let copy = copy_of(directory);
        [directory, &copy]
            .iter()
            .find_map(|whole| self.path.strip_prefix(whole).ok())
            .filter(|inside| !inside.as_os_str().is_empty())
            .unwrap_or(&self.path)
            .display()
            .to_string()
    }

    /// The words of a `directory` that purba could not put back, after the
    /// expectation that a reader read.
    fn not_back(&self, directory: &Path) -> String {
        format!(
            "changed the case's temporary directory as purba read it alone, and purba cannot \
             put {} back: {}; make that change in the act",
            self.within(directory),
            self.why()
        )
    }

    /// The words of a `directory` that purba could not remove.
    fn left(&self, directory: &Path) -> String {
        let locked = if is_folder(&self.path) && fs::read_dir(&self.path).is_err() {
            "it"
        } else {
            "its folder"
        };
        format!(
            "the case left {} in its temporary directory {}, and purba cannot remove it: {}; \
             remove it in the act, or unlock {locked} there",
            self.within(directory),
            directory.display(),
            self.why()
        )
    }
}

/// Makes a directory that only this user reads, in the first folder that takes
/// one, of the first five that `tempfile` tries:
/// <https://github.com/python/cpython/blob/v3.14.4/Lib/tempfile.py#L157-L181>
/// Gives the words of the last refusal when none does.
pub fn make() -> Result<PathBuf, String> {
    let named = ["TMPDIR", "TEMP", "TMP"]
        .into_iter()
        .filter_map(env::var_os);
    make_in_first(
        named
            .map(PathBuf::from)
            .chain(["/tmp".into(), "/var/tmp".into()]),
    )
}

fn make_in_first(folders: impl Iterator<Item = PathBuf>) -> Result<PathBuf, String> {
    let mut words = String::new();
    for folder in folders {
        match at(&folder, make_in(&folder)) {
            Ok(directory) => return Ok(directory),
            Err(failed) => {
                words = format!(
                    "purba cannot make a temporary directory in {}: {}",
                    folder.display(),
                    failed.why()
                );
            }
        }
    }
    Err(words)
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

/// Points `TMPDIR` and `tempfile` at `directory`. A `tempfile` that no import
/// ran yet reads `TMPDIR` as it first looks.
pub fn point(py: Python<'_>, directory: &Path) -> PyResult<()> {
    let path = directory.as_os_str();
    py.import("os")?
        .getattr("environ")?
        .set_item("TMPDIR", path)?;
    let modules = py.import("sys")?.getattr("modules")?;
    if let Ok(tempfile) = modules.get_item("tempfile") {
        tempfile.setattr("tempdir", path)?;
    }
    Ok(())
}

/// Which process had a directory. A replay can end inside a `with` that would unlock
/// a folder, or end a child. So a lock of its own directory is no fault of the test,
/// and nor is an entry that a child writes as purba removes that directory.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Of {
    Case,
    Replay,
}

/// Removes `directory` and its first copy. Gives the words of what stays.
pub fn remove(directory: &Path, of: Of) -> Result<(), String> {
    let copy = copy_of(directory);
    unlock(&copy);
    if of == Of::Replay {
        unlock(directory);
    }
    let copy = clear(&copy);
    match clear(directory).and(copy) {
        Err(failed)
            if of == Of::Replay && failed.error.kind() == io::ErrorKind::DirectoryNotEmpty =>
        {
            Ok(())
        }
        gave => gave.map_err(|failed| failed.left(directory)),
    }
}

/// Where the first copy of `directory` sits: beside it.
fn copy_of(directory: &Path) -> PathBuf {
    directory.with_extension("first")
}

/// Whether a folder is at `path`, and no link to one.
fn is_folder(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|is| is.is_dir())
}

/// Unlocks the folder at `path`, and each folder in it.
fn unlock(path: &Path) {
    if is_folder(path) {
        drop(fs::set_permissions(path, Permissions::from_mode(0o700)));
        for entry in fs::read_dir(path).into_iter().flatten().flatten() {
            unlock(&entry.path());
        }
    }
}

/// Removes what is at `path`, if anything is.
fn clear(path: &Path) -> Result<(), Failed> {
    let folder = is_folder(path);
    let gave = if folder {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    match gave {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            let path = if folder { stays(path) } else { path.into() };
            Err(Failed { path, error })
        }
        _ => Ok(()),
    }
}

/// What stopped the removal of the `folder`: the first entry that stays in it, at
/// any depth, or the folder itself when purba finds none.
fn stays(folder: &Path) -> PathBuf {
    let first = fs::read_dir(folder)
        .ok()
        .and_then(|mut entries| entries.next()?.ok());
    match first.map(|entry| entry.path()) {
        Some(path) if is_folder(&path) => stays(&path),
        Some(path) => path,
        None => folder.to_path_buf(),
    }
}

/// Copies each entry of `from` into `to`, with its mode and its times. Reading an
/// entry changes the time of its last read, so the entry then gets its times back.
fn fill(from: &Path, to: &Path) -> Result<(), Failed> {
    for entry in at(from, fs::read_dir(from))? {
        let entry = at(from, entry)?;
        let (path, copy) = (entry.path(), to.join(entry.file_name()));
        let is = at(&path, entry.metadata())?;
        if is.is_symlink() {
            at(
                &path,
                fs::read_link(&path).and_then(|names| symlink(names, &copy)),
            )?;
        } else if is.is_dir() {
            at(&copy, fs::create_dir(&copy))?;
            fill(&path, &copy)?;
        } else {
            at(&path, can_copy(&is))?;
            at(&path, fs::copy(&path, &copy))?;
        }
        at(&path, set_times(&is, &path))?;
        at(&copy, make_as(&is, &copy))?;
    }
    Ok(())
}

/// Refuses a file that a copy cannot stand for: one that is not regular, one with
/// a second name, or one with a hole, which a copy would fill.
fn can_copy(is: &Metadata) -> io::Result<()> {
    if is.is_file() && is.nlink() == 1 && is.blocks() * 512 >= is.len() {
        return Ok(());
    }
    Err(io::Error::other("a copy cannot stand for it"))
}

/// Gives what is at `path` the times of `is`.
fn set_times(is: &Metadata, path: &Path) -> io::Result<()> {
    let times = FileTimes::new()
        .set_accessed(is.accessed()?)
        .set_modified(is.modified()?);
    fs::set_times_nofollow(path, times)
}

/// Gives what is at `path` the user, the group, the times and the mode of `is`. A link
/// gets no mode, because `set_permissions` follows a link.
fn make_as(is: &Metadata, path: &Path) -> io::Result<()> {
    lchown(path, Some(is.uid()), Some(is.gid()))?;
    set_times(is, path)?;
    if is.is_symlink() {
        return Ok(());
    }
    fs::set_permissions(path, is.permissions())
}

/// The directory of a case as it was before the first reader.
pub struct First {
    directory: PathBuf,
    is: Metadata,
    /// The working directory, when it is in the directory.
    working: Option<PathBuf>,
}

impl First {
    /// Copies `directory` beside it, for this user alone. `None` when purba cannot
    /// make the same directory again.
    pub fn copy(directory: &Path) -> Option<Self> {
        let is = directory.symlink_metadata().ok().filter(Metadata::is_dir)?;
        let copy = copy_of(directory);
        DirBuilder::new().mode(0o700).create(&copy).ok()?;
        fill(directory, &copy).ok()?;
        set_times(&is, directory).ok()?;
        let whole = fs::canonicalize(directory).ok()?;
        let working = env::current_dir()
            .ok()
            .filter(|working| working.starts_with(whole));
        // A process can stay in a folder that it cannot enter again.
        if let Some(working) = &working {
            env::set_current_dir(working).ok()?;
        }
        Some(Self {
            directory: directory.to_path_buf(),
            is,
            working,
        })
    }

    /// Puts the directory back. Gives the words that follow the expectation when
    /// it cannot.
    pub fn put_back(&self) -> Result<(), String> {
        self.again()
            .map_err(|failed| failed.not_back(&self.directory))
    }

    fn again(&self) -> Result<(), Failed> {
        let directory = &*self.directory;
        if is_folder(directory) {
            unlock(directory);
            for entry in at(directory, fs::read_dir(directory))? {
                clear(&at(directory, entry)?.path())?;
            }
        } else {
            clear(directory)?;
            at(directory, DirBuilder::new().mode(0o700).create(directory))?;
        }
        fill(&copy_of(directory), directory)?;
        at(directory, make_as(&self.is, directory))?;
        self.working
            .as_ref()
            .map_or(Ok(()), |working| at(working, env::set_current_dir(working)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A directory of its own for a test, which `act` gets, and which goes after it.
    fn with_directory(act: impl FnOnce(&Path)) {
        let directory = make_in(&env::temp_dir()).expect("purba makes a directory");
        act(&directory);
        remove(&directory, Of::Replay).expect("purba removes the directory");
    }

    fn mode(path: &Path) -> u32 {
        let is = path.symlink_metadata().expect("the path is there");
        is.mode() & 0o777
    }

    #[test]
    fn when_no_folder_takes_a_directory_the_words_name_the_last_one() {
        let folders = ["/missing/one", "/missing/two"];

        let words = make_in_first(folders.into_iter().map(PathBuf::from));

        assert_eq!(
            words,
            Err(
                "purba cannot make a temporary directory in /missing/two: No such file or directory"
                    .to_owned()
            ),
        );
    }

    #[test]
    fn the_words_of_an_entry_that_a_process_wrote_late_name_that_entry() {
        with_directory(|directory| {
            let late = directory.join("logs/late");
            fs::create_dir(directory.join("logs")).expect("a folder in the directory");
            fs::write(&late, "x").expect("a late file");

            let failed = Failed {
                path: stays(directory),
                error: io::Error::from_raw_os_error(libc::ENOTEMPTY),
            };

            assert_eq!(
                failed.left(directory),
                format!(
                    "the case left logs/late in its temporary directory {}, and purba cannot \
                     remove it: Directory not empty; remove it in the act, or unlock its folder \
                     there",
                    directory.display()
                ),
            );
        });
    }

    #[test]
    fn the_words_of_a_put_back_name_the_path_in_the_directory() {
        let directory = Path::new("/tmp/purba-KG5orM");
        for (path, inside) in [
            ("/tmp/purba-KG5orM/html/page", "html/page"),
            ("/tmp/purba-KG5orM.first/html/page", "html/page"),
            ("/tmp/purba-KG5orM", "/tmp/purba-KG5orM"),
            ("/tmp/purba-KG5orM.first", "/tmp/purba-KG5orM.first"),
        ] {
            let failed = Failed {
                path: path.into(),
                error: io::Error::from_raw_os_error(libc::EACCES),
            };

            assert_eq!(
                failed.not_back(directory),
                format!(
                    "changed the case's temporary directory as purba read it alone, and purba \
                     cannot put {inside} back: Permission denied; make that change in the act"
                ),
                "for {path}"
            );
        }
    }

    #[test]
    fn only_the_user_of_the_run_reads_the_first_copy() {
        with_directory(|directory| {
            let open = Permissions::from_mode(0o755);
            fs::set_permissions(directory, open).expect("the case opens its directory");

            let first = First::copy(directory).expect("purba copies the directory");

            assert_eq!(mode(&copy_of(directory)), 0o700, "of the first copy");
            first.put_back().expect("purba puts the directory back");
            assert_eq!(mode(directory), 0o755, "of the directory put back");
        });
    }

    #[test]
    fn a_link_in_the_place_of_the_directory_goes_and_what_it_names_stays() {
        with_directory(|outside| {
            let kept = outside.join("kept");
            fs::write(&kept, "x").expect("a file outside the directory of the case");
            let swap = |directory: &Path| {
                fs::remove_dir_all(directory).expect("the case removes its directory");
                symlink(outside, directory).expect("the case links its directory");
            };
            let directory = make_in(&env::temp_dir()).expect("purba makes a directory");
            let first = First::copy(&directory).expect("purba copies the directory");

            swap(&directory);
            first.put_back().expect("purba puts the directory back");
            assert!(is_folder(&directory), "the directory is a folder again");
            assert!(kept.exists(), "a put-back leaves what the link names");

            for locks in [Of::Replay, Of::Case] {
                drop(DirBuilder::new().create(&directory));
                swap(&directory);
                remove(&directory, locks).expect("purba removes the link");
                assert!(!is_folder(&directory), "the link is gone");
                assert!(kept.exists(), "a removal leaves what the link names");
            }
        });
    }
}
