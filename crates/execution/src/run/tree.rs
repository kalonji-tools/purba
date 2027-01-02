//! The walk of the folder where the run starts. Two walks tell which files changed
//! between them. The decision, in `docs/decisions`: purba checks a stock's undo, gives
//! each case a temporary directory of its own, and watches the tree.

use std::collections::BTreeMap;
use std::fs::{self, File, Metadata};
use std::io::{self, ErrorKind};
use std::os::fd::AsFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The size of a file, and the time of its last write.
type Seen = (u64, Option<SystemTime>);

/// What one walk saw.
#[derive(Default, PartialEq, Eq)]
struct Walk {
    files: Vec<(PathBuf, Seen)>,
    /// Each folder that purba could not read, and each virtual environment. purba
    /// compares no file below them.
    passed: Vec<PathBuf>,
}

/// A time since 1970, in seconds and nanoseconds.
pub type Stamp = (i64, i64);

/// When a case ran that ran beside others. `start` comes from the clock that stamps the files.
pub struct Span {
    pub name: String,
    pub start: Stamp,
    pub end: Stamp,
    /// Probe only: the start that the wall clock gives, and the coarse clock.
    pub wall: Stamp,
    pub coarse: Stamp,
}

/// The time of the last change of a file, which no call of a test can set.
pub fn changed_at(met: &Metadata) -> Stamp {
    (met.ctime(), met.ctime_nsec())
}

/// The time when a file was made, where the file system keeps it.
fn born_at(met: &Metadata) -> Option<Stamp> {
    let since = met
        .created()
        .ok()?
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()?;
    Some((
        i64::try_from(since.as_secs()).ok()?,
        i64::from(since.subsec_nanos()),
    ))
}

/// The folder that stands for `path` in a line: the topmost one below `run` that holds no file
/// of `other`, the walk of the other side, or else the folder of `path`. So the files of a
/// folder that a test made or removed whole share a line.
fn folder_of<'a>(path: &'a Path, run: &'a Path, other: &BTreeMap<&Path, &Seen>) -> &'a Path {
    let folders = path.ancestors().skip(1).take_while(|folder| *folder != run);
    let holds = |folder: &Path| {
        let mut from = other.range(folder..);
        from.next()
            .is_some_and(|(file, _)| file.starts_with(folder))
    };
    folders
        .filter(|folder| !holds(folder))
        .last()
        .or_else(|| path.parent())
        .unwrap_or(run)
}

/// Probe only: what `clock` says.
pub fn clock(clock: libc::clockid_t) -> Stamp {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `clock_gettime` writes one `timespec`.
    unsafe { libc::clock_gettime(clock, &raw mut time) };
    (time.tv_sec, time.tv_nsec)
}

/// Probe only: the clock that Linux stamps files with. macOS names no such clock.
#[cfg(target_os = "linux")]
pub const COARSE: libc::clockid_t = libc::CLOCK_REALTIME_COARSE;
#[cfg(not(target_os = "linux"))]
pub const COARSE: libc::clockid_t = libc::CLOCK_REALTIME;

/// Probe only: the cases that each way to read a start names.
fn probe(path: &Path, at: Option<Stamp>, spans: &[Span]) {
    let named = |start: fn(&Span) -> Stamp| {
        spans
            .iter()
            .filter(|span| at.is_some_and(|at| start(span) <= at && at <= span.end))
            .map(|span| span.name.as_str())
            .collect::<Vec<_>>()
            .join(",")
    };
    let birth = path.symlink_metadata().and_then(|met| met.created()).ok();
    let birth = birth.and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok());
    let birth = birth.and_then(|time| {
        Some((
            i64::try_from(time.as_secs()).ok()?,
            i64::from(time.subsec_nanos()),
        ))
    });
    let born = spans
        .iter()
        .filter(|span| birth.is_some_and(|at| span.start <= at && at <= span.end))
        .map(|span| span.name.as_str())
        .collect::<Vec<_>>()
        .join(",");
    eprintln!(
        "PROBE\t{}\t{at:?}\tbirth={born}\tfile={}\tcoarse={}\twall={}",
        path.display(),
        named(|span| span.start),
        named(|span| span.coarse),
        named(|span| span.wall),
    );
}

/// The files below the folder where the run starts, as the last walk saw them.
pub struct Tree {
    folder: PathBuf,
    /// The device and the number of each file that purba's own stdout and stderr go to.
    own: Vec<(u64, u64)>,
    /// Each temporary directory that purba could not remove, which has a line of its own.
    left: Vec<PathBuf>,
    last: Walk,
    /// Whether the process of each case loads the module.
    reloads: bool,
    /// What the walk before a load in the process of a case saw, until that case ended.
    unloaded: Option<Walk>,
}

/// What a case did to a file, and how to undo that and do it elsewhere, for one file
/// and for several.
const DEEDS: [[&str; 3]; 3] = [
    [
        "made",
        "delete it, then write it",
        "delete them, then write them",
    ],
    [
        "changed",
        "put it back, then change a copy",
        "put them back, then change copies",
    ],
    [
        "removed",
        "put it back, then remove a copy",
        "put them back, then remove copies",
    ],
];

/// How many files of each deed a line names at most.
const NAMED: usize = 3;

impl Tree {
    /// Walks `folder` for the first time. With `reloads`, the process of each case loads the
    /// module.
    pub fn walked(folder: &Path, reloads: bool) -> Self {
        let own = [goes_to(&io::stdout()), goes_to(&io::stderr())];
        let mut tree = Self {
            folder: folder.to_owned(),
            own: own.into_iter().flatten().collect(),
            left: Vec::new(),
            last: Walk::default(),
            reloads,
            unloaded: None,
        };
        tree.again();
        tree
    }

    /// Whether the process of each case loads the module.
    pub const fn reloads(&self) -> bool {
        self.reloads
    }

    /// Walks again, and forgets what each walk before saw.
    pub fn again(&mut self) {
        self.unloaded = None;
        self.last = self.walk();
    }

    /// Walks again after a load in the process of a case.
    pub fn loaded(&mut self) {
        let now = self.walk();
        self.unloaded = Some(std::mem::replace(&mut self.last, now));
    }

    /// Walks again after a shared stock started or stopped. What that changed charges no
    /// case, and what the load in the process of the case changed still charges none.
    pub fn stocked(&mut self) {
        self.last = self.walk();
    }

    /// Passes by `directory`, a temporary directory that purba could not remove.
    pub fn passes_by(&mut self, directory: &Path) {
        self.left.extend(directory.canonicalize());
    }

    /// Walks again. Gives the words of one line for all the files that differ from the
    /// walk before, since the case that ran since then changed them. A file that the load in
    /// the process of that case touched is no such file, since its end can undo the load.
    pub fn changed(&mut self) -> Option<String> {
        let now = self.walk();
        let before = std::mem::replace(&mut self.last, now);
        let unloaded = self.unloaded.take();
        // The load ended the process of the case, and what a load does charges no case.
        if self.reloads && unloaded.is_none() {
            return None;
        }
        // A folder that did not change lists its files in the same order.
        if self.last == before {
            return None;
        }
        let passed: Vec<_> = before.passed.iter().chain(&self.last.passed).collect();
        let (was, is) = (known(&before, &passed), known(&self.last, &passed));
        let first = unloaded.as_ref().map(|walk| known(walk, &passed));
        let differs = |path: &&Path| {
            let was = was.get(*path);
            was != is.get(*path) && first.as_ref().is_none_or(|first| first.get(*path) == was)
        };
        let made = is.keys().filter(|path| !was.contains_key(*path));
        let edited = is.keys().filter(|path| was.contains_key(*path));
        let removed = was.keys().filter(|path| !is.contains_key(*path));
        self.words([
            made.copied().filter(differs).collect(),
            edited.copied().filter(differs).collect(),
            removed.copied().filter(differs).collect(),
        ])
    }

    /// Walks again after the cases of `spans` ran side by side. Gives the words of one line
    /// for each file that differs from the walk before, with the cases that ran at its last
    /// change.
    pub fn beside(&mut self, spans: &[Span]) -> Vec<String> {
        let now = self.walk();
        let before = std::mem::replace(&mut self.last, now);
        self.unloaded = None;
        if self.last == before {
            return Vec::new();
        }
        let passed: Vec<_> = before.passed.iter().chain(&self.last.passed).collect();
        let (was, is) = (known(&before, &passed), known(&self.last, &passed));
        // The deed, the cases that ran then, and each file of both.
        let mut found: Vec<(usize, Vec<&str>, Vec<String>, &Path)> = Vec::new();
        // The shapes that a blind rating scores: a line for each file, for the files of the same
        // cases, for the files of one folder, or for all the files of one deed.
        let form = std::env::var("PROTO_1974_FORM").unwrap_or_else(|_| "folder".to_owned());
        for path in was
            .keys()
            .chain(is.keys().filter(|path| !was.contains_key(*path)))
        {
            let deed = match (was.get(path), is.get(path)) {
                (None, _) => 0,
                (was, Some(is)) if was != Some(is) => 1,
                (_, None) => 2,
                _ => continue,
            };
            // `utime` and `copy2` set the time of the last write, and not this one.
            let met = path.symlink_metadata().ok();
            let at = met.as_ref().map(changed_at);
            if std::env::var_os("PROTO_1974_CLOCKS").is_some() {
                probe(path, at, spans);
            }
            let during = |at: Option<Stamp>| -> Vec<&str> {
                spans
                    .iter()
                    .filter(|span| at.is_some_and(|at| span.start <= at && at <= span.end))
                    .map(|span| span.name.as_str())
                    .collect()
            };
            // A later case can write a file that an earlier one made.
            let born = during(met.as_ref().filter(|_| deed == 0).and_then(born_at));
            let ran = if born.is_empty() { during(at) } else { born };
            let folder = folder_of(path, &self.folder, if deed == 0 { &was } else { &is });
            let path = path.strip_prefix(&self.folder).unwrap_or(path);
            let path = path.display().to_string();
            match found.iter_mut().find(|(did, names, _, its)| {
                *did == deed
                    && match form.as_str() {
                        "each" => false,
                        "deed" => true,
                        "folder" => *its == folder,
                        _ => *names == ran,
                    }
            }) {
                Some((_, names, paths, _)) => {
                    paths.push(path);
                    *names = spans
                        .iter()
                        .map(|span| span.name.as_str())
                        .filter(|name| names.contains(name) || ran.contains(name))
                        .collect();
                }
                None => found.push((deed, ran, vec![path], folder)),
            }
        }
        found
            .into_iter()
            .map(|(deed, ran, paths, folder)| {
                let one = paths.len() == 1;
                let (did, back) = match (deed, one) {
                    (0, true) => ("was made", "delete it"),
                    (0, false) => ("were made", "delete the files"),
                    (1, true) => ("changed", "put it back"),
                    (1, false) => ("changed", "put the files back"),
                    (_, true) => ("was removed", "put it back"),
                    (_, false) => ("were removed", "put the files back"),
                };
                let more = match paths.len().saturating_sub(NAMED) {
                    0 => String::new(),
                    more if form == "folder" && folder != self.folder => {
                        let folder = folder.strip_prefix(&self.folder).unwrap_or(folder);
                        format!(" and {more} more in {}/", folder.display())
                    }
                    more => format!(" and {more} more"),
                };
                let named = paths[..paths.len().min(NAMED)].join(", ");
                let ran = match ran[..] {
                    [] => String::new(),
                    _ => format!(" while {} ran", ran.join(", ")),
                };
                let (tests, them) = if one {
                    ("test", "it")
                } else {
                    ("tests", "them")
                };
                let saw = DEEDS[deed][0];
                format!(
                    "{named}{more} {did}{ran}: {back}, then run with --cases-at-once 1 to see \
                     which {tests} {saw} {them}"
                )
            })
            .collect()
    }

    /// The words of a line for the files of each of [`DEEDS`], when there is a file.
    fn words(&self, files: [Vec<&Path>; 3]) -> Option<String> {
        let (mut said, mut ways) = (Vec::new(), Vec::new());
        for ([deed, one, several], files) in DEEDS.iter().zip(files) {
            if files.is_empty() {
                continue;
            }
            let named: Vec<_> = files
                .iter()
                .take(NAMED)
                .map(|path| path.strip_prefix(&self.folder).unwrap_or(path))
                .map(|path| path.display().to_string())
                .collect();
            let more = match files.len() - named.len() {
                0 => String::new(),
                more => format!(" and {more} more"),
            };
            said.push(format!("{deed} {}{more}", named.join(", ")));
            ways.push(if files.len() == 1 { *one } else { *several });
        }
        let way = match ways[..] {
            [] => return None,
            [way] => way,
            _ => "undo this, then do it",
        };
        let said = said.join(", and ");
        Some(format!("the case {said}: {way} in a temporary directory"))
    }

    fn walk(&self) -> Walk {
        let mut walk = Walk::default();
        let mut folders = vec![self.folder.clone()];
        while let Some(folder) = folders.pop() {
            match self.read(&folder, &mut folders, &mut walk.files) {
                Ok(true) => {}
                // The folder went away since the walk read the one above it.
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Ok(false) | Err(_) => walk.passed.push(folder),
            }
        }
        walk
    }

    /// Adds each folder of `folder` to `folders`, and each file to `files`, but none that the
    /// walk passes by. A link is a file of its own, which the walk does not follow. Says
    /// `false` for a virtual environment, and adds nothing of it. The folder where the run
    /// starts never counts as a virtual environment.
    fn read(
        &self,
        folder: &Path,
        folders: &mut Vec<PathBuf>,
        files: &mut Vec<(PathBuf, Seen)>,
    ) -> io::Result<bool> {
        let entries = fs::read_dir(folder)?.collect::<io::Result<Vec<_>>>()?;
        let environment = entries
            .iter()
            .any(|entry| entry.file_name() == "pyvenv.cfg");
        if environment && folder != self.folder {
            return Ok(false);
        }
        for entry in entries {
            if entry.file_type()?.is_dir() {
                let (name, path) = (entry.file_name(), entry.path());
                if name != "__pycache__" && name != ".purba" && !self.left.contains(&path) {
                    folders.push(path);
                }
                continue;
            }
            match entry.metadata() {
                Ok(met) if self.own.contains(&number(&met)) => {}
                Ok(met) => files.push((entry.path(), (met.len(), met.modified().ok()))),
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        Ok(true)
    }
}

/// The files of `walk` that sit below no folder of `passed`, by their path.
fn known<'a>(walk: &'a Walk, passed: &[&PathBuf]) -> BTreeMap<&'a Path, &'a Seen> {
    walk.files
        .iter()
        .filter(|(path, _)| !passed.iter().any(|folder| path.starts_with(folder)))
        .map(|(path, seen)| (path.as_path(), seen))
        .collect()
}

/// The device and the number of a file, which no other file has.
fn number(met: &Metadata) -> (u64, u64) {
    (met.dev(), met.ino())
}

/// The number of the file that `output` goes to.
fn goes_to(output: &impl AsFd) -> io::Result<(u64, u64)> {
    let output = File::from(output.as_fd().try_clone_to_owned()?);
    Ok(number(&output.metadata()?))
}
