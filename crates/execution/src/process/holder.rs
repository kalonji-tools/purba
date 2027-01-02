//! PROTOTYPE (#1975), throwaway: loads the libraries at the top of a module in a
//! process that forks the zygote of the module.
//!
//! purba asks a holder over a socket, for a further holder or for a zygote, and sends the
//! descriptors that the new process keeps. The holder is the parent of that zygote, so it
//! puts the wait status on the page, and rings purba.
//!
//! `PURBA_PROTO_HOLDER` picks what a holder may share:
//! - unset or `record`: what the record says. The list ends at a name that the base folder
//!   holds too, and no holder serves a module in a package.
//! - `folder`: the base folder goes first on `sys.path` of each holder, as in the load, and
//!   the package around the module comes first in the list. Modules of one base folder share.
//! - `mark`: as `folder`, but only from the first name on that the base folder holds too.
//! - `off`: nothing. It is the control.
//!
//! `PURBA_PROTO_TOLD=1` writes each holder, each refusal and each end to stderr.
//! `PURBA_PROTO_EXITS=1` shares a library that registers an `atexit` function or makes a
//! finalizer, as the record says.
//! `PURBA_PROTO_KEEP=1` keeps each holder until the end of the run.
//! `PURBA_PROTO_FREEZE=1` calls `gc.freeze()` once a holder holds its libraries.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use std::collections::{HashMap, HashSet};
use std::ffi::CString;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Mutex, PoisonError};

use pyo3::types::{PyAnyMethods, PyDict, PyDictMethods};
use pyo3::{Py, PyAny, PyResult};

use super::{Child, Forked, Held, Role, fork, held, wake};
use crate::worker::{self, directory};
use crate::{Module, Purba, interrupt, limit, process, watch};

/// The sockets of purba to its holders. Each process that purba forks closes its copies.
static SOCKS: Mutex<Vec<RawFd>> = Mutex::new(Vec::new());

/// Where a holder that imports tells purba what it holds, or -1.
static REPLY: AtomicI32 = AtomicI32::new(-1);

/// In a process that purba forked: lets go of each holder.
pub fn leave_purba() {
    for sock in std::mem::take(&mut *SOCKS.lock().unwrap_or_else(PoisonError::into_inner)) {
        unsafe { libc::close(sock) };
    }
}

/// In a process that a library forks as it loads: lets go of the pipe to purba, so that
/// the pipe ends with the holder.
pub fn leave_reply() {
    let reply = REPLY.swap(-1, Ordering::SeqCst);
    if reply >= 0 {
        unsafe { libc::close(reply) };
    }
}

fn told(words: impl FnOnce() -> String) {
    if std::env::var_os("PURBA_PROTO_TOLD").is_some() {
        eprintln!("holder: {}", words());
    }
}

/// One step of a holder: a folder that goes first on `sys.path` from here on, or a library.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Item {
    Folder(PathBuf),
    Library(String),
}

impl Item {
    fn shown(items: &[Self]) -> String {
        let one = |item: &Self| match item {
            Self::Folder(folder) => format!("<{}>", folder.display()),
            Self::Library(name) => name.clone(),
        };
        items.iter().map(one).collect::<Vec<_>>().join(" ")
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    Off,
    Record,
    Folder,
    Mark,
}

/// A holder that runs, seen from purba.
struct Up {
    items: Vec<Item>,
    sock: File,
    /// The process, when purba forked it itself.
    root: Option<Child>,
    /// The last module that needs it.
    until: usize,
}

/// The holders of a run, seen from purba.
pub struct Holders<'m> {
    modules: &'m [Module],
    lists: Vec<Vec<Item>>,
    up: Vec<Up>,
    /// Each refused library, after the folder that was first on `sys.path`.
    refused: HashSet<(Option<Item>, Item)>,
    /// The name of each module of the run, which no holder may import.
    own: Vec<String>,
    /// What a compile showed in a holder, for the next load.
    shown: std::cell::RefCell<String>,
}

fn folder(items: &[Item]) -> Option<Item> {
    let folder = items.iter().find(|item| matches!(item, Item::Folder(_)));
    folder.cloned()
}

fn common(one: &[Item], other: &[Item]) -> usize {
    one.iter().zip(other).take_while(|(a, b)| a == b).count()
}

impl<'m> Holders<'m> {
    /// Reads what each of `modules` needs, before the first load.
    pub fn new(purba: &Purba<'_>, modules: &'m [Module]) -> Self {
        let way = match std::env::var("PURBA_PROTO_HOLDER").as_deref() {
            Ok("off") => Way::Off,
            Ok("folder") | Err(_) => Way::Folder,
            Ok("mark") => Way::Mark,
            Ok("record") => Way::Record,
            Ok(other) => panic!("PROTOTYPE: PURBA_PROTO_HOLDER={other}"),
        };
        let standard: HashSet<String> = purba
            .py
            .import("sys")
            .and_then(|sys| sys.getattr("stdlib_module_names"))
            .and_then(|names| names.extract())
            .unwrap_or_default();
        // purba has each of these already, or loads it in no time, so they need no holder.
        let light = |name: &str| name == "purba" || standard.contains(name);
        let mut own = Vec::new();
        let mut beside: HashMap<PathBuf, HashSet<String>> = HashMap::new();
        let lists = modules
            .iter()
            .map(|module| {
                if way == Way::Off || process::followed(purba.py) {
                    return Vec::new();
                }
                let file = module.path.at(&purba.folders.root);
                let Ok((base, package, name)) = purba_assertion::place(purba.py, &file) else {
                    return Vec::new();
                };
                own.push(name);
                let names: Vec<&String> = module
                    .top
                    .iter()
                    .filter(|name| !light(name.split('.').next().unwrap_or(name)))
                    .collect();
                let in_base = beside.entry(base.clone()).or_insert_with(|| {
                    std::fs::read_dir(&base)
                        .into_iter()
                        .flatten()
                        .flatten()
                        .filter_map(|entry| {
                            let name = entry.file_name().into_string().ok()?;
                            name.split('.').next().map(str::to_owned)
                        })
                        .collect()
                });
                let held =
                    |name: &&String| in_base.contains(name.split('.').next().unwrap_or(name));
                let library = |name: &String| Item::Library(name.clone());
                let whole = || {
                    let package = (!package.is_empty()).then(|| Item::Library(package.clone()));
                    package
                        .into_iter()
                        .chain(names.iter().copied().map(library))
                };
                let folder = Item::Folder(base.clone());
                match way {
                    Way::Record if !package.is_empty() => Vec::new(),
                    Way::Record => names
                        .iter()
                        .take_while(|name| !held(name))
                        .map(|name| library(name))
                        .collect(),
                    Way::Mark if package.is_empty() => {
                        let mut items: Vec<Item> = names.iter().map(|name| library(name)).collect();
                        if let Some(at) = names.iter().position(held) {
                            items.insert(at, folder);
                        }
                        items
                    }
                    _ if whole().next().is_none() => Vec::new(),
                    _ => std::iter::once(folder).chain(whole()).collect(),
                }
            })
            .collect();
        Self {
            modules,
            lists,
            up: Vec::new(),
            refused: HashSet::new(),
            own,
            shown: std::cell::RefCell::default(),
        }
    }

    /// What module `index` shares, without what a holder refused and what follows it.
    fn path(&self, index: usize) -> &[Item] {
        let list = &self.lists[index];
        let refused = |item: &Item| match item {
            Item::Library(name) => {
                self.own.contains(name) || self.refused.contains(&(folder(list), item.clone()))
            }
            Item::Folder(_) => false,
        };
        let end = list.iter().position(refused).unwrap_or(list.len());
        match &list[..end] {
            // A folder alone holds nothing.
            [path @ .., Item::Folder(_)] => path,
            path => path,
        }
    }

    /// Ends each holder that no module from `index` on needs, and makes the one of module
    /// `index`, with each one that a later module shares with it.
    /// A holder that purba forks calls `leaves`, which lets go of each shared stock.
    /// Says whether it imported a library.
    pub fn ready(&mut self, purba: &Purba<'_>, index: usize, leaves: &dyn Fn()) -> bool {
        let mut ran = false;
        if std::env::var_os("PURBA_PROTO_KEEP").is_none() {
            let (up, past): (Vec<_>, Vec<_>) = std::mem::take(&mut self.up)
                .into_iter()
                .partition(|up| up.until >= index);
            self.up = up;
            for past in &past {
                told(|| format!("ends {}", Item::shown(&past.items)));
            }
            end(past);
        }
        while !interrupt::kept(purba.py) {
            let path = self.path(index);
            let mut lengths: Vec<usize> = (index + 1..self.lists.len())
                .map(|later| common(path, self.path(later)))
                .chain([path.len()])
                .filter(|&length| length > 0 && matches!(path[length - 1], Item::Library(_)))
                .collect();
            lengths.sort_unstable();
            lengths.dedup();
            let missing = lengths
                .into_iter()
                .find(|&length| !self.up.iter().any(|up| up.items == path[..length]));
            let Some(length) = missing else {
                return ran;
            };
            ran = true;
            let items = path[..length].to_vec();
            let until = (index..self.lists.len())
                .rev()
                .find(|&later| self.path(later).starts_with(&items))
                .unwrap_or(index);
            match self.make(purba, &items, leaves) {
                Ok((sock, root)) => {
                    told(|| format!("holds {}", Item::shown(&items)));
                    self.up.push(Up {
                        items,
                        sock,
                        root,
                        until,
                    });
                }
                Err((item, why)) => {
                    told(|| format!("refuses {}: {why}", Item::shown(&[item.clone()])));
                    self.refused.insert((folder(&items), item));
                }
            }
        }
        ran
    }

    /// The holder with the most of `items`.
    fn nearest(&self, items: &[Item]) -> Option<&Up> {
        let starts = |up: &&Up| items.starts_with(&up.items);
        self.up
            .iter()
            .filter(starts)
            .max_by_key(|up| up.items.len())
    }

    /// Makes a holder of `items`. Gives its socket, or the item that it refuses and why.
    fn make(
        &self,
        purba: &Purba<'_>,
        items: &[Item],
        leaves: &dyn Fn(),
    ) -> Result<(File, Option<Child>), (Item, String)> {
        let refused = |error: io::Error| (items[items.len() - 1].clone(), error.to_string());
        let parent = self.nearest(items);
        let more = &items[parent.map_or(0, |parent| parent.items.len())..];
        let wake = wake().map_err(refused)?;
        let (near, far) = sockets().map_err(refused)?;
        let (read, reply) = io::pipe().map_err(refused)?;
        let (mut read, reply) = (File::from(OwnedFd::from(read)), OwnedFd::from(reply));
        let mut root = None;
        if let Some(parent) = parent {
            let text: String = more
                .iter()
                .map(|item| match item {
                    Item::Folder(folder) => format!("f{}\n", folder.display()),
                    Item::Library(name) => format!("l{name}\n"),
                })
                .collect();
            let numbers = [HOLD, text.len() as u32, 0];
            let fds = [far.as_raw_fd(), reply.as_raw_fd()];
            give(&parent.sock, numbers, &fds)
                .and_then(|()| (&parent.sock).write_all(text.as_bytes()))
                .map_err(refused)?;
        } else {
            match fork(purba.py, Role::Holder, || {}).map_err(refused)? {
                Forked::Child => {
                    drop((near, read));
                    leaves();
                    root_lives(purba, File::from(far), reply, more, self.modules, &self.own)
                }
                Forked::Parent(child) => root = Some(child),
            }
        }
        drop((far, reply));
        let said = process::waiting(purba.py, || {
            let (mut said, mut chunk) = (Vec::new(), [0; 1024]);
            loop {
                if wake.wait(Some(&read), -1) {
                    match read.read(&mut chunk) {
                        Ok(0) => return said,
                        Ok(length) => said.extend_from_slice(&chunk[..length]),
                        Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                        Err(_) => return said,
                    }
                }
            }
        });
        let past = limit::taken(super::Timed::Load);
        let said = String::from_utf8_lossy(&said);
        let last = said.lines().last().unwrap_or_default();
        for text in said.lines().filter_map(|line| line.strip_prefix("shown\t")) {
            let mut shown = self.shown.borrow_mut();
            shown.push_str(&text.replace('\u{1f}', "\n"));
            shown.push('\n');
        }
        if last == "ok" {
            let sock = File::from(near);
            let mut socks = SOCKS.lock().unwrap_or_else(PoisonError::into_inner);
            socks.push(sock.as_raw_fd());
            return Ok((sock, root));
        }
        if let Some(root) = &root {
            root.wait();
        }
        let (at, why) = match last.split_once('\t') {
            Some(("at", at)) => (at, "its import ended the process".to_owned()),
            Some((at, why)) => (at, why.to_owned()),
            None => ("0", "the holder ended".to_owned()),
        };
        let why = past.map_or(why, |past| past.words("its import"));
        Err((more[at.parse().unwrap_or(0)].clone(), why))
    }

    /// Puts what a compile showed in `held`, which the next load writes to.
    pub fn show(&self, held: &Held) {
        let shown = self.shown.take();
        if !shown.is_empty() {
            held.write(&shown);
        }
    }

    /// Asks the holder of module `index` for its zygote, which keeps `ends` and `held`. Gives
    /// nothing when purba forks the zygote itself.
    pub fn zygote(
        &self,
        purba: &Purba<'_>,
        index: usize,
        load: bool,
        ends: [&OwnedFd; 2],
        held: &Held,
    ) -> Option<io::Result<Child>> {
        let up = self.nearest(self.path(index))?;
        let fds = [ends[0].as_raw_fd(), ends[1].as_raw_fd(), held.fd()];
        give(&up.sock, [ZYGOTE, index as u32, u32::from(load)], &fds).ok()?;
        let mut answer = [0; 8];
        process::waiting(purba.py, || (&up.sock).read_exact(&mut answer)).ok()?;
        let number = |at: usize| i32::from_ne_bytes(std::array::from_fn(|byte| answer[at + byte]));
        Some(match number(0) {
            0 => Err(io::Error::from_raw_os_error(number(4))),
            pid => Ok(Child::held(pid, up.sock.as_raw_fd())),
        })
    }
}

/// Ends each of `ups`. Each socket closes first, since a holder waits for those that it forked.
fn end(ups: Vec<Up>) {
    let mut socks = SOCKS.lock().unwrap_or_else(PoisonError::into_inner);
    let mut roots = Vec::new();
    for Up { sock, root, .. } in ups {
        socks.retain(|&one| one != sock.as_raw_fd());
        roots.extend(root);
    }
    drop(socks);
    for root in roots {
        root.wait();
    }
}

impl Drop for Holders<'_> {
    fn drop(&mut self) {
        end(std::mem::take(&mut self.up));
    }
}

/// Whether the holder at the other end of `sock` is gone.
pub fn gone(sock: RawFd) -> bool {
    let mut byte = 0u8;
    let flags = libc::MSG_PEEK | libc::MSG_DONTWAIT;
    let got = unsafe { libc::recv(sock, (&raw mut byte).cast(), 1, flags) };
    let error = io::Error::last_os_error().kind();
    got == 0
        || got < 0
            && !matches!(
                error,
                io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
            )
}

// --- the holder's side ------------------------------------------------------

const HOLD: u32 = 1;
const ZYGOTE: u32 = 2;

/// A holder that purba forked, until its end.
fn root_lives(
    purba: &Purba<'_>,
    sock: File,
    reply: OwnedFd,
    items: &[Item],
    modules: &[Module],
    own: &[String],
) -> ! {
    let py = purba.py;
    if let Ok(file) = directory::made_in_first("file", Held::open) {
        held::write_to(py, file);
    }
    worker::call_atexit(py, "_clear");
    drop(limit::arm(py));
    drop(watch::holds(py));
    live(purba, sock, reply, items, &mut None, modules, own)
}

/// Imports `items`, tells purba, and serves it until its end.
fn live(
    purba: &Purba<'_>,
    sock: File,
    reply: OwnedFd,
    items: &[Item],
    folder: &mut Option<PathBuf>,
    modules: &[Module],
    own: &[String],
) -> ! {
    let py = purba.py;
    REPLY.store(reply.into_raw_fd(), Ordering::SeqCst);
    for (at, item) in items.iter().enumerate() {
        let name = match item {
            Item::Folder(base) => {
                *folder = Some(base.clone());
                continue;
            }
            Item::Library(name) => name,
        };
        say(&format!("at\t{at}"));
        let pid = process::pid();
        let result = import(purba, name, folder.as_ref(), own);
        if process::pid() != pid {
            unsafe { libc::_exit(0) };
        }
        if let Err(why) = result {
            drop(watch::end_children(py));
            say(&format!("{at}\t{}", why.replace(['\n', '\t'], " ")));
            unsafe { libc::_exit(0) };
        }
    }
    if std::env::var_os("PURBA_PROTO_FREEZE").is_some() {
        drop(py.import("gc").and_then(|gc| gc.call_method0("freeze")));
    }
    watch::mark(false);
    process::idle();
    say("ok");
    leave_reply();
    serve(purba, sock, folder, modules, own)
}

/// Serves purba: forks what it asks for, and gives the status of each zygote.
fn serve(
    purba: &Purba<'_>,
    sock: File,
    folder: &mut Option<PathBuf>,
    modules: &[Module],
    own: &[String],
) -> ! {
    let py = purba.py;
    let Ok(wake) = wake() else {
        unsafe { libc::_exit(1) };
    };
    let mut children: Vec<(Child, bool)> = Vec::new();
    loop {
        children.retain(|(child, zygote)| {
            let Some(status) = child.ended() else {
                return true;
            };
            if *zygote {
                process::zygote_ended(child.pid(), status);
            }
            false
        });
        if !process::waiting(py, || wake.wait(Some(&sock), -1)) {
            continue;
        }
        let Ok(Some(([kind, one, other], fds))) = take(&sock) else {
            for (child, zygote) in children {
                let status = child.wait().unwrap_or(0);
                if zygote {
                    process::zygote_ended(child.pid(), status);
                }
            }
            unsafe { libc::_exit(0) };
        };
        let mut fds = fds.into_iter();
        if kind == HOLD {
            let mut text = vec![0; one as usize];
            let (Ok(()), Some(far), Some(reply)) =
                ((&sock).read_exact(&mut text), fds.next(), fds.next())
            else {
                continue;
            };
            let text = String::from_utf8_lossy(&text).into_owned();
            match fork(py, Role::Holder, || {}) {
                Ok(Forked::Child) => {
                    drop(sock);
                    let items: Vec<Item> = text
                        .lines()
                        .map(|line| match line.split_at(1) {
                            ("f", folder) => Item::Folder(PathBuf::from(folder)),
                            (_, name) => Item::Library(name.to_owned()),
                        })
                        .collect();
                    live(purba, File::from(far), reply, &items, folder, modules, own)
                }
                Ok(Forked::Parent(child)) => children.push((child, false)),
                // The pipe ends with no word, and purba goes on without this holder.
                Err(_) => {}
            }
            continue;
        }
        let (Some(tests), Some(frames), Some(file)) = (fds.next(), fds.next(), fds.next()) else {
            continue;
        };
        let answer = match fork(py, Role::Zygote, || {}) {
            Ok(Forked::Child) => {
                drop(sock);
                held::write_on(Held::of(File::from(file)));
                let module = &modules[one as usize];
                worker::zygote(purba, module, other == 1, (tests, frames), true)
            }
            Ok(Forked::Parent(child)) => {
                let pid = child.pid();
                children.push((child, true));
                [pid, 0]
            }
            Err(error) => [0, error.raw_os_error().unwrap_or(0)],
        };
        let bytes: Vec<u8> = answer.iter().flat_map(|one| one.to_ne_bytes()).collect();
        drop((&sock).write_all(&bytes));
    }
}

const LOOK: &str = r#"
import _signal, sys, os, threading, atexit, weakref

def look():
    handlers = []
    for number in range(1, _signal.NSIG):
        try:
            handlers.append(_signal.getsignal(number))
        except ValueError:
            pass
    return {
        "sys.path": list(sys.path),
        "a hook of sys": (sys.excepthook, sys.unraisablehook, sys.displayhook, sys.breakpointhook),
        "threading.excepthook": threading.excepthook,
        "a stream of sys": (id(sys.stdin), id(sys.stdout), id(sys.stderr)),
        "a trace": (sys.gettrace(), sys.getprofile()),
        "a tool of sys.monitoring": [sys.monitoring.get_tool(tool) for tool in range(6)],
        "a signal handler": handlers,
        "the environment": dict(os.environ),
        "the current folder": os.getcwd(),
    }

def finalizers():
    return sum(1 for f in list(weakref.finalize._registry.values()) if f.atexit)

def bring(name, front, own, refuses_exits):
    sys.path[:0] = front
    found = []
    def noted(real, words, counts):
        def register(*args, **kwargs):
            # The standard library registers functions that work on what the process holds by then.
            by = sys._getframe(1).f_globals.get("__name__") or "?"
            if counts(kwargs) and by.split(".")[0] not in sys.stdlib_module_names:
                found.append(f"it registers a function for {words}, in {by}")
            return real(*args, **kwargs)
        return register
    before, left = look(), finalizers()
    had = set(sys.modules)
    at_exit, at_fork = atexit.register, os.register_at_fork
    atexit.register = noted(at_exit, "the end of the process", lambda _: True)
    os.register_at_fork = noted(at_fork, "the process that forks", {"before", "after_in_parent"}.intersection)
    try:
        __import__(name)
    finally:
        atexit.register, os.register_at_fork = at_exit, at_fork
    after = look()
    del sys.path[:len(front)]
    for what in before:
        if before[what] != after[what]:
            return "it changes " + what, None
    new = sys.modules.keys() - had
    for one in own:
        if one in new:
            return "it imports the module " + one + " of the run", None
    if refuses_exits and found:
        return found[0], None
    if refuses_exits and finalizers() != left:
        return "it makes a finalizer that runs at exit", None
    return None, None
"#;

/// Writes a line to purba, which waits for the holder.
fn say(words: &str) {
    let line = format!("{words}\n");
    let reply = REPLY.load(Ordering::SeqCst);
    unsafe { libc::write(reply, line.as_ptr().cast(), line.len()) };
}

fn shown(text: &str) {
    say(&format!("shown\t{text}"));
}

/// Imports `name`. Gives why no other module may share it, if any.
fn import(
    purba: &Purba<'_>,
    name: &str,
    folder: Option<&PathBuf>,
    own: &[String],
) -> Result<(), String> {
    static BRING: pyo3::sync::PyOnceLock<Py<PyAny>> = pyo3::sync::PyOnceLock::new();
    let py = purba.py;
    let bring = BRING.get_or_init(py, || {
        let names = PyDict::new(py);
        let code = CString::new(LOOK).expect("no NUL");
        py.run(&code, Some(&names), None).expect("PROTOTYPE: look");
        let bring = names.get_item("bring").ok().flatten();
        bring.expect("PROTOTYPE: bring").unbind()
    });
    worker::seed_library(py, purba.seed, name).map_err(|err| err.to_string())?;
    watch::start();
    let front: Vec<std::ffi::OsString> = folder
        .into_iter()
        .chain(&purba.folders.pythonpath)
        .map(|folder| folder.clone().into_os_string())
        .collect();
    let refuses = std::env::var_os("PURBA_PROTO_EXITS").is_none();
    limit::start(py, super::Timed::Load, purba.limit);
    let (result, landed) = interrupt::starting(py, || {
        let bring = || bring.bind(py).call1((name, front, own.to_vec(), refuses));
        let said: PyResult<(Option<String>, Option<String>)> =
            purba_kit::tester(py, bring).and_then(|said| said.extract());
        // Else what the import left in a cycle goes away in the zygote, and charges the module.
        drop(py.import("gc").and_then(|gc| gc.call_method0("collect")));
        said
    });
    limit::end();
    // The guard can ask as the import ends, and then the signal comes late. Each process that
    // this one forks would take that ask for its own.
    let past = limit::asked() || super::clock(super::Timed::Load).asked(process::pid());
    process::flush(py);
    // Python compiles a file once, and then reads its `.pyc`, so the zygote would not see the
    // `SyntaxWarning` of a library again. purba shows it with the load of the module.
    let wrote = held::taken();
    let mut compiles = false;
    let (compiled, other): (Vec<&str>, Vec<&str>) = wrote.lines().partition(|line| {
        compiles = line.contains(": SyntaxWarning: ") || (compiles && line.starts_with("  "));
        compiles
    });
    let speaks = !other.is_empty();
    if !compiled.is_empty() {
        shown(&compiled.join("\u{1f}"));
    }
    if past {
        return Err("it ran past the limit".to_owned());
    }
    match result {
        _ if landed => return Err("an interrupt landed in its import".to_owned()),
        None => return Err("an interrupt came".to_owned()),
        Some(Err(error)) => return Err(format!("it raises {error}")),
        Some(Ok((Some(why), _))) => return Err(why),
        Some(Ok(_)) => {}
    }
    if speaks {
        return Err("it writes".to_owned());
    }
    if watch::shares(py).unwrap_or(true) {
        return Err("it leaves a thread, a file descriptor or a shared mapping".to_owned());
    }
    if !watch::living_children().is_empty() {
        return Err("it leaves a process".to_owned());
    }
    if watch::a_thread_raised(py) {
        return Err("a thread of it raised".to_owned());
    }
    Ok(())
}

// --- a socket that carries descriptors --------------------------------------

fn sockets() -> io::Result<(OwnedFd, OwnedFd)> {
    let mut ends = [0; 2];
    if unsafe { libc::socketpair(libc::AF_UNIX, libc::SOCK_STREAM, 0, ends.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    for end in ends {
        unsafe { libc::fcntl(end, libc::F_SETFD, libc::FD_CLOEXEC) };
    }
    Ok(unsafe { (OwnedFd::from_raw_fd(ends[0]), OwnedFd::from_raw_fd(ends[1])) })
}

/// Sends three numbers, and `fds` beside them.
fn give(sock: &File, numbers: [u32; 3], fds: &[RawFd]) -> io::Result<()> {
    let mut bytes: Vec<u8> = numbers
        .iter()
        .flat_map(|number| number.to_ne_bytes())
        .collect();
    let mut part = libc::iovec {
        iov_base: bytes.as_mut_ptr().cast(),
        iov_len: bytes.len(),
    };
    let size = size_of_val(fds) as u32;
    let mut room = [0u64; 8];
    unsafe {
        let mut message: libc::msghdr = std::mem::zeroed();
        message.msg_iov = &raw mut part;
        message.msg_iovlen = 1;
        message.msg_control = room.as_mut_ptr().cast();
        message.msg_controllen = libc::CMSG_SPACE(size) as _;
        let head = libc::CMSG_FIRSTHDR(&raw const message);
        (*head).cmsg_level = libc::SOL_SOCKET;
        (*head).cmsg_type = libc::SCM_RIGHTS;
        (*head).cmsg_len = libc::CMSG_LEN(size) as _;
        std::ptr::copy_nonoverlapping(fds.as_ptr(), libc::CMSG_DATA(head).cast(), fds.len());
        while libc::sendmsg(sock.as_raw_fd(), &raw const message, 0) < 0 {
            let error = io::Error::last_os_error();
            if error.kind() != io::ErrorKind::Interrupted {
                return Err(error);
            }
        }
    }
    Ok(())
}

/// Takes three numbers and the descriptors beside them, or `None` at the end.
fn take(sock: &File) -> io::Result<Option<([u32; 3], Vec<OwnedFd>)>> {
    let mut bytes = [0u8; 12];
    let mut part = libc::iovec {
        iov_base: bytes.as_mut_ptr().cast(),
        iov_len: bytes.len(),
    };
    let mut room = [0u64; 8];
    let mut fds = Vec::new();
    unsafe {
        let mut message: libc::msghdr = std::mem::zeroed();
        message.msg_iov = &raw mut part;
        message.msg_iovlen = 1;
        message.msg_control = room.as_mut_ptr().cast();
        message.msg_controllen = size_of_val(&room) as _;
        loop {
            match libc::recvmsg(sock.as_raw_fd(), &raw mut message, 0) {
                0 => return Ok(None),
                12 => break,
                read if read > 0 => return Err(io::ErrorKind::UnexpectedEof.into()),
                _ => {
                    let error = io::Error::last_os_error();
                    if error.kind() != io::ErrorKind::Interrupted {
                        return Err(error);
                    }
                }
            }
        }
        let head = libc::CMSG_FIRSTHDR(&raw const message);
        if !head.is_null() && (*head).cmsg_type == libc::SCM_RIGHTS {
            let size = (*head).cmsg_len as usize - libc::CMSG_LEN(0) as usize;
            let data: *const RawFd = libc::CMSG_DATA(head).cast();
            for index in 0..size / size_of::<RawFd>() {
                let fd = data.add(index).read_unaligned();
                libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);
                fds.push(OwnedFd::from_raw_fd(fd));
            }
        }
    }
    let number = |at: usize| u32::from_ne_bytes(std::array::from_fn(|byte| bytes[at * 4 + byte]));
    Ok(Some(([number(0), number(1), number(2)], fds)))
}
