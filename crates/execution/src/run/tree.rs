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
        let clauses: Vec<(&str, String, bool)> = [
            ("made", made.copied().collect::<Vec<_>>()),
            ("changed", edited.map(|(path, _)| *path).collect()),
            ("removed", removed.copied().collect()),
        ]
        .into_iter()
        .map(|(how, paths)| {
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
            let many = names.len() > 1;
            (how, format!("{}{more}", names.join(", ")), many)
        })
        .filter(|(_, names, _)| !names.is_empty())
        .collect();
        (!clauses.is_empty()).then(|| Line {
            check: Some("file-changed-in-tree".to_owned()),
            words: words(&clauses),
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

/// PROTOTYPE: the words of the line in the form that `PURBA_PROTO_WORDS` names.
fn words(clauses: &[(&str, String, bool)]) -> String {
    let form = std::env::var("PURBA_PROTO_WORDS").unwrap_or_default();
    if form == "says-kept" {
        let said: Vec<String> = clauses
            .iter()
            .map(|(how, names, many)| match (*how, many) {
                ("removed", _) => format!("removed {names}"),
                (_, true) => format!("made or changed {names}, which are kept"),
                (_, false) => format!("made or changed {names}, which is kept"),
            })
            .collect();
        return format!("the case {}", said.join(", and "));
    }
    let said: Vec<String> = clauses
        .iter()
        .map(|(how, names, _)| format!("{how} {names}"))
        .collect();
    let said = format!("the case {}", said.join(", and "));
    let new = match (form.as_str(), clauses) {
        ("temporary-only", [("made", _, false)]) => Some("write it"),
        ("temporary-only", [("made", _, true)]) => Some("write them"),
        ("temporary-only", [("changed", _, false)]) => Some("change a copy"),
        ("temporary-only", [("changed", _, true)]) => Some("change copies"),
        ("temporary-only", [("removed", _, false)]) => Some("remove a copy"),
        ("temporary-only", [("removed", _, true)]) => Some("remove copies"),
        ("temporary-only", _) => Some("do this"),
        ("put-back-first", [("made", _, false)]) => Some("delete it, then write it"),
        ("put-back-first", [("made", _, true)]) => Some("delete them, then write them"),
        ("put-back-first", [("changed", _, false)]) => Some("put it back, then change a copy"),
        ("put-back-first", [("changed", _, true)]) => Some("put them back, then change copies"),
        ("put-back-first", [("removed", _, false)]) => Some("put it back, then remove a copy"),
        ("put-back-first", [("removed", _, true)]) => Some("put them back, then remove copies"),
        ("put-back-first", _) => Some("undo this, then do it"),
        _ => None,
    };
    if let Some(new) = new {
        return format!("{said}: {new} in a temporary directory");
    }
    if form != "says-way-out" {
        return said;
    }
    let way = match clauses {
        [("made", _, false)] => "write it in a temporary directory, or remove it in the act",
        [("made", _, true)] => "write them in a temporary directory, or remove them in the act",
        [("changed", _, false)] => {
            "change a copy in a temporary directory, or put it back in the act"
        }
        [("changed", _, true)] => {
            "change copies in a temporary directory, or put them back in the act"
        }
        [("removed", ..)] => return said,
        _ => "do this in a temporary directory, or put each file back in the act",
    };
    format!("{said}: {way}")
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
