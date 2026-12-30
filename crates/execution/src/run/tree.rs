//! PROTOTYPE (#1789): the walk of the tree of the folder where the run starts.

use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::facts::{Line, Step};

/// The size of a file, and the time of its last change.
type Seen = (u64, i64, i64);

/// What one walk saw: each file, and each folder that it could not read.
#[derive(Default, PartialEq, Eq)]
struct Walk {
    files: Vec<(OsString, Seen)>,
    unread: Vec<OsString>,
}

pub struct Tree {
    folder: PathBuf,
    last: Walk,
}

/// How many files a line names.
const NAMED: usize = 3;

impl Tree {
    pub fn walked(folder: &Path) -> Self {
        Self {
            folder: folder.to_path_buf(),
            last: walk(folder),
        }
    }

    /// Walks again, and forgets what the walk before saw.
    pub fn again(&mut self) {
        self.last = walk(&self.folder);
    }

    /// Walks again, and gives a line for the files that differ from the walk before.
    pub fn changed(&mut self) -> Option<Line> {
        let now = walk(&self.folder);
        let before = std::mem::replace(&mut self.last, now);
        // A folder that did not change lists its files in the same order.
        if self.last == before {
            return None;
        }
        let unread: HashSet<&[u8]> = before
            .unread
            .iter()
            .chain(&self.last.unread)
            .map(|folder| folder.as_bytes())
            .collect();
        let known = |path: &OsString| {
            !Path::new(path)
                .ancestors()
                .any(|folder| unread.contains(folder.as_os_str().as_bytes()))
        };
        let was: HashMap<&OsString, &Seen> =
            before.files.iter().map(|(path, seen)| (path, seen)).collect();
        let is: HashMap<&OsString, &Seen> = self
            .last
            .files
            .iter()
            .map(|(path, seen)| (path, seen))
            .collect();
        let made = is.keys().filter(|path| !was.contains_key(*path));
        let edited = is
            .iter()
            .filter(|(path, seen)| was.get(*path).is_some_and(|old| old != *seen));
        let removed = was.keys().filter(|path| !is.contains_key(*path));
        let clauses: Vec<String> = [
            ("made", made.copied().collect::<Vec<_>>()),
            ("changed", edited.map(|(path, _)| *path).collect()),
            ("removed", removed.copied().collect()),
        ]
        .into_iter()
        .filter_map(|(how, paths)| {
            let mut names: Vec<String> = paths
                .into_iter()
                .filter(|path| known(path))
                .map(|path| {
                    let path = Path::new(path);
                    path.strip_prefix(&self.folder)
                        .unwrap_or(path)
                        .display()
                        .to_string()
                })
                .collect();
            names.sort_unstable();
            let more = names.len().saturating_sub(NAMED);
            names.truncate(NAMED);
            let more = if more == 0 {
                String::new()
            } else {
                format!(" and {more} more")
            };
            (!names.is_empty()).then(|| format!("{how} {}{more}", names.join(", ")))
        })
        .collect();
        (!clauses.is_empty()).then(|| Line {
            check: Some("file-changed-in-tree".to_owned()),
            words: format!("the case {}", clauses.join(", and ")),
            rows: None,
            charges: Step::Test,
            ends_replays: true,
        })
    }
}

/// The device and the number of each file that purba's own stdout and stderr go to.
fn own_output() -> Vec<(u64, u64)> {
    [1, 2]
        .into_iter()
        .filter_map(|output| fs::metadata(format!("/dev/fd/{output}")).ok())
        .map(|met| (met.dev(), met.ino()))
        .collect()
}

fn walk(folder: &Path) -> Walk {
    let mut walk = Walk::default();
    let field = std::env::var("PURBA_PROTO_FIELD").unwrap_or_default();
    if field == "off" {
        return walk;
    }
    let ctime = field == "ctime";
    let own = own_output();
    let began = Instant::now();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = fs::read_dir(&folder) else {
            walk.unread.push(folder.into_os_string());
            continue;
        };
        let entries: Vec<_> = entries.flatten().collect();
        if entries.iter().any(|entry| entry.file_name() == "pyvenv.cfg") {
            continue;
        }
        for entry in entries {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                let name = entry.file_name();
                if name != "__pycache__" && name != ".purba" {
                    folders.push(entry.path());
                }
            } else if let Ok(met) = entry.metadata() {
                if own.contains(&(met.dev(), met.ino())) {
                    continue;
                }
                let time = if ctime {
                    (met.ctime(), met.ctime_nsec())
                } else {
                    (met.mtime(), met.mtime_nsec())
                };
                walk.files
                    .push((entry.path().into_os_string(), (met.len(), time.0, time.1)));
            }
        }
    }
    if std::env::var_os("PURBA_PROTO_TIME").is_some() {
        eprintln!("walk {} files {:?}", walk.files.len(), began.elapsed());
    }
    walk
}
