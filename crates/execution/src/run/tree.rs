//! The walk of the folder where the run starts. Two walks tell which files changed
//! between them. The decisions, in `docs/decisions`: purba checks a stock's undo, gives
//! each case a temporary directory of its own, and watches the tree; and side by side, purba
//! charges no case with a changed file.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::{self, File, Metadata};
use std::io::{self, ErrorKind};
use std::os::fd::AsFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The size of a file, and the time of its last write.
type Seen = (u64, Option<SystemTime>);

/// When a case that ran beside others started and ended.
pub struct Span {
    pub name: String,
    pub start: SystemTime,
    pub end: SystemTime,
}

/// What one walk saw.
#[derive(Default, PartialEq, Eq)]
struct Walk {
    files: Vec<(PathBuf, Seen)>,
    /// Each folder that purba could not read, and each virtual environment. purba
    /// compares no file below them.
    passed: Vec<PathBuf>,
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

/// What cases that ran side by side did to the files of a line, and how to undo that, for one
/// file and for several, in the order of [`DEEDS`].
const BESIDE: [[[&str; 2]; 2]; 3] = [
    [["was made", "delete it"], ["were made", "delete the files"]],
    [
        ["changed", "put it back"],
        ["changed", "put the files back"],
    ],
    [
        ["was removed", "put it back"],
        ["were removed", "put the files back"],
    ],
];

/// How many files of each deed a line names at most.
const NAMED: usize = 3;

/// The files of one line about cases that ran side by side.
struct Bundle<'a> {
    deed: usize,
    folder: &'a Path,
    files: Vec<&'a Path>,
    /// The place of each case that ran as one of the files changed.
    ran: BTreeSet<usize>,
}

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
        let mut files = [const { Vec::new() }; 3];
        for (deed, path) in differing(&was, &is) {
            if first
                .as_ref()
                .is_none_or(|first| first.get(path) == was.get(path))
            {
                files[deed].push(path);
            }
        }
        self.words(files)
    }

    /// Walks again, after the cases of `spans` ran side by side. Gives the words of a line for
    /// the files of each folder that they made, changed or removed.
    pub fn beside(&mut self, spans: &[Span]) -> Vec<String> {
        let now = self.walk();
        let before = std::mem::replace(&mut self.last, now);
        if self.last == before {
            return Vec::new();
        }
        let passed: Vec<_> = before.passed.iter().chain(&self.last.passed).collect();
        let (was, is) = (known(&before, &passed), known(&self.last, &passed));
        let mut bundles: Vec<Bundle<'_>> = Vec::new();
        let mut places = HashMap::new();
        for (deed, path) in differing(&was, &is) {
            let made = deed == 0;
            let folder = folder_of(path, &self.folder, if made { &was } else { &is });
            let place = *places.entry((deed, folder)).or_insert(bundles.len());
            if place == bundles.len() {
                bundles.push(Bundle {
                    deed,
                    folder,
                    files: Vec::new(),
                    ran: BTreeSet::new(),
                });
            }
            // A folder can stand where a file was removed.
            let met = (deed != 2).then(|| path.symlink_metadata().ok()).flatten();
            let born = met.as_ref().filter(|_| made);
            let born = born.and_then(|met| met.created().ok());
            let bundle = &mut bundles[place];
            bundle.files.push(path);
            bundle
                .ran
                .extend(ran_at(spans, born, met.as_ref().and_then(changed_at)));
        }
        bundles
            .iter()
            .map(|bundle| self.words_of(bundle, spans))
            .collect()
    }

    /// The words of the line of `bundle`.
    fn words_of(&self, bundle: &Bundle<'_>, spans: &[Span]) -> String {
        let one = bundle.files.len() == 1;
        let [did, back] = BESIDE[bundle.deed][usize::from(!one)];
        let (tests, them) = if one {
            ("test", "it")
        } else {
            ("tests", "them")
        };
        let mut named = self.named(&bundle.files);
        if bundle.files.len() > NAMED && bundle.folder != self.folder {
            named = format!("{named} in {}/", self.below(bundle.folder));
        }
        let ran: Vec<_> = bundle.ran.iter().map(|at| &*spans[*at].name).collect();
        let ran = if ran.is_empty() {
            String::new()
        } else {
            format!(" while {} ran", ran.join(", "))
        };
        let deed = DEEDS[bundle.deed][0];
        format!(
            "{named} {did}{ran}: {back}, then run with --cases-at-once 1 to see which {tests} \
             {deed} {them}"
        )
    }

    /// `path` as a line names it: from the folder where the run starts.
    fn below(&self, path: &Path) -> String {
        let path = path.strip_prefix(&self.folder).unwrap_or(path);
        path.display().to_string()
    }

    /// The first [`NAMED`] of `files`, and how many more there are.
    fn named(&self, files: &[&Path]) -> String {
        let named = files.iter().take(NAMED).map(|path| self.below(path));
        let named = named.collect::<Vec<_>>().join(", ");
        match files.len().saturating_sub(NAMED) {
            0 => named,
            more => format!("{named} and {more} more"),
        }
    }

    /// The words of a line for the files of each of [`DEEDS`], when there is a file.
    fn words(&self, files: [Vec<&Path>; 3]) -> Option<String> {
        let (mut said, mut ways) = (Vec::new(), Vec::new());
        for ([deed, one, several], files) in DEEDS.iter().zip(files) {
            if files.is_empty() {
                continue;
            }
            said.push(format!("{deed} {}", self.named(&files)));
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
        .filter(|(path, _)| {
            !passed
                .iter()
                .any(|folder| path != *folder && path.starts_with(folder))
        })
        .map(|(path, seen)| (path.as_path(), seen))
        .collect()
}

/// Each file that differs between two walks, with its place in [`DEEDS`]. The files go by their
/// path, and each one that was made comes after the others.
fn differing<'a>(
    was: &BTreeMap<&'a Path, &Seen>,
    is: &BTreeMap<&'a Path, &Seen>,
) -> Vec<(usize, &'a Path)> {
    let others = was.iter().filter_map(|(path, seen)| match is.get(path) {
        None => Some((2, *path)),
        Some(now) if now != seen => Some((1, *path)),
        Some(_) => None,
    });
    let made = is.keys().filter(|path| !was.contains_key(*path));
    others.chain(made.map(|path| (0, *path))).collect()
}

/// The folder whose files share a line with `path`: the topmost one below `run` that holds no
/// file of `other`, the walk of the other side, or else the folder of `path`. So the files of a
/// folder that a case made or removed whole share a line.
fn folder_of<'a>(path: &'a Path, run: &'a Path, other: &BTreeMap<&Path, &Seen>) -> &'a Path {
    let holds = |folder: &Path| {
        let mut from = other.range(folder..);
        from.next()
            .is_some_and(|(file, _)| *file != folder && file.starts_with(folder))
    };
    path.ancestors()
        .skip(1)
        .take_while(|folder| *folder != run && !holds(folder))
        .last()
        .or_else(|| path.parent())
        .unwrap_or(run)
}

/// The place of each case that ran as a file was made, at `born`. Where none did, or the file
/// was not made, those that ran at its last change.
fn ran_at(spans: &[Span], born: Option<SystemTime>, changed: Option<SystemTime>) -> Vec<usize> {
    let during = |at: Option<SystemTime>| -> Vec<usize> {
        let ran = |span: &Span| at.is_some_and(|at| span.start <= at && at <= span.end);
        let spans = spans.iter().enumerate();
        spans
            .filter(|(_, span)| ran(span))
            .map(|(at, _)| at)
            .collect()
    };
    let made = during(born);
    if made.is_empty() {
        during(changed)
    } else {
        made
    }
}

/// The time of the last change of a file, which no call of a test can set.
pub fn changed_at(met: &Metadata) -> Option<SystemTime> {
    let seconds = met.ctime().try_into().ok()?;
    let nanoseconds = met.ctime_nsec().try_into().ok()?;
    SystemTime::UNIX_EPOCH.checked_add(Duration::new(seconds, nanoseconds))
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

#[cfg(test)]
mod tests {
    use super::*;

    use crate::worker::directory;

    fn at(second: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(second)
    }

    #[test]
    fn a_file_shares_its_line_with_the_topmost_folder_that_the_other_walk_has_no_file_in() {
        let seen: Seen = (0, None);
        let other = ["/run/kept/old", "/run/kept/in/old", "/run/new-er/old"];
        let other = other.map(|file| (Path::new(file), &seen)).into();
        for (path, folder) in [
            ("/run/a", "/run"),
            ("/run/kept/a", "/run/kept"),
            ("/run/kept/in/a", "/run/kept/in"),
            ("/run/kept/new/a", "/run/kept/new"),
            ("/run/new/a", "/run/new"),
            ("/run/new/in/it/a", "/run/new"),
        ] {
            let shared = folder_of(Path::new(path), Path::new("/run"), &other);
            assert_eq!(shared, Path::new(folder), "{path}");
        }
    }

    #[test]
    fn a_file_names_the_cases_that_ran_as_it_was_made_and_else_those_of_its_last_change() {
        let spans = [(10, 20), (15, 30), (30, 40)].map(|(start, end)| Span {
            name: String::new(),
            start: at(start),
            end: at(end),
        });
        for (born, changed, ran) in [
            (Some(12), Some(35), vec![0]),
            (Some(5), Some(17), vec![0, 1]),
            (None, Some(30), vec![1, 2]),
            (None, Some(9), vec![]),
            (None, Some(10), vec![0]),
            (None, Some(40), vec![2]),
            (None, Some(41), vec![]),
            (Some(5), Some(41), vec![]),
            (None, None, vec![]),
        ] {
            let named = ran_at(&spans, born.map(at), changed.map(at));
            assert_eq!(named, ran, "{born:?} {changed:?}");
        }
    }

    #[test]
    fn a_file_that_changed_while_no_case_ran_has_a_line_that_names_none() {
        let folder = directory::make().expect("purba makes a directory");
        let mut tree = Tree::walked(&folder, false);
        fs::write(folder.join("a.txt"), "").expect("the file is made");
        let lines = tree.beside(&[]);
        fs::remove_dir_all(&folder).expect("the directory goes");
        let line = "a.txt was made: delete it, then run with --cases-at-once 1 to see which test \
                    made it";
        assert_eq!(lines, [line]);
    }
}
