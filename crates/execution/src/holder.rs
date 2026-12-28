//! PROTOTYPE (#1903), throwaway: loads a library once for the modules of a run
//! that import it.
//!
//! A holder is a process that imports libraries and runs no test. purba asks
//! it for the zygote of a module, and the zygote starts with those libraries.
//! A holder that needs more libraries is forked from one that has fewer.
//!
//! `PURBA_PROTO_SHARE` picks what a module's zygote may start with:
//! - unset: nothing, as on `main`;
//! - `own`: libraries that the top level of the module imports;
//! - `first`: libraries that the module imports above each other statement, in
//!   its own order;
//! - `lead`: as `first`, but an import of the standard library is neither
//!   shared by its name nor splits what two modules share;
//! - `all`: each library that two modules import. It refuses no library.
//!
//! Each but `all` refuses a library whose import leaves what a fork does not
//! carry, or what purba reads before a load. Each module then loads it itself.
//! `PURBA_PROTO_TOLD=1` writes each holder and each refusal to stderr.
//! `PURBA_PROTO_FILTERS=1` shares a library that changes the warning filters, and
//! puts the filters back after its import, as the record of a library's filter asks.
//! `PURBA_PROTO_ALWAYS=1` loads what a module may share in a holder, also when no
//! other module imports it, so that a module alone reads what it reads in a run of many.
//! `PURBA_PROTO_BASE=1` puts a module's folder first on `sys.path`.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use std::collections::HashMap;
use std::ffi::CString;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use pyo3::types::{PyAnyMethods, PyDict, PyDictMethods, PyModule};
use pyo3::{Bound, Py, PyAny, Python};
use ruff_python_ast::{Expr, Stmt};

use crate::fork::{Forked, flush, fork, wait};
use crate::{Module, Purba, forked, interrupt};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Share {
    Own,
    First,
    Lead,
    All,
}

impl Share {
    /// Whether a module shares only imports above each other statement.
    fn above(self) -> bool {
        matches!(self, Self::First | Self::Lead)
    }
}

struct Holder {
    libs: Vec<String>,
    sock: RawFd,
}

struct Plan {
    share: Share,
    modules: *const Module,
    /// The libraries that each module may share, in the order of their import.
    wanted: Vec<Vec<String>>,
    /// The module that purba loads now.
    at: usize,
    holders: Vec<Holder>,
    refused: Vec<String>,
}
// SAFETY: one thread of purba uses the plan.
unsafe impl Send for Plan {}

static PLAN: Mutex<Option<Plan>> = Mutex::new(None);

fn plan() -> std::sync::MutexGuard<'static, Option<Plan>> {
    PLAN.lock().unwrap_or_else(PoisonError::into_inner)
}

fn told(words: &str) {
    if std::env::var_os("PURBA_PROTO_TOLD").is_some() {
        eprintln!("holder: {words}");
    }
}

// --- purba's side -----------------------------------------------------------

/// Reads the imports of each module, before the first load. `modules` outlives
/// the run.
pub fn start(py: Python<'_>, root: &Path, modules: &[Module]) {
    let share = match std::env::var("PURBA_PROTO_SHARE").as_deref() {
        Ok("own") => Share::Own,
        Ok("first") => Share::First,
        Ok("lead") => Share::Lead,
        Ok("all") => Share::All,
        Ok("off") | Err(_) => return,
        Ok(other) => panic!("PROTOTYPE: PURBA_PROTO_SHARE={other}"),
    };
    let standard: std::collections::HashSet<String> = py
        .import("sys")
        .and_then(|sys| sys.getattr("stdlib_module_names"))
        .and_then(|names| names.extract())
        .unwrap_or_default();
    let mut wanted: Vec<Vec<String>> = modules
        .iter()
        .map(|module| {
            let path = module.path.at(root);
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let mut names = imports(&text, share.above());
            if share == Share::Lead {
                names.retain(|name| !standard.contains(name.split('.').next().unwrap_or(name)));
            }
            // A file beside the module can take the place of a library.
            let beside = |name: &String| {
                let top = name.split('.').next().unwrap_or(name);
                share != Share::All
                    && based()
                    && path.parent().is_some_and(|folder| {
                        folder.join(top).is_dir() || folder.join(format!("{top}.py")).is_file()
                    })
            };
            match share {
                Share::First | Share::Lead => {
                    let end = names.iter().position(beside).unwrap_or(names.len());
                    names.truncate(end);
                }
                _ => names.retain(|name| !beside(name)),
            }
            names
        })
        .collect();
    if !share.above() {
        let mut count: HashMap<String, (usize, usize)> = HashMap::new();
        let mut seen = 0;
        for name in wanted.iter().flatten() {
            seen += 1;
            count.entry(name.clone()).or_insert((0, seen)).0 += 1;
        }
        let mut names: Vec<(String, usize, usize)> = count
            .into_iter()
            .filter(|(_, (times, _))| *times > 1)
            .map(|(name, (times, first))| (name, times, first))
            .collect();
        names.sort_by_key(|(_, times, first)| (usize::MAX - times, *first));
        for wanted in &mut wanted {
            *wanted = names
                .iter()
                .map(|(name, _, _)| name.clone())
                .filter(|name| share == Share::All || wanted.contains(name))
                .collect();
        }
    }
    *plan() = Some(Plan {
        share,
        modules: modules.as_ptr(),
        wanted,
        at: 0,
        holders: Vec::new(),
        refused: Vec::new(),
    });
}

/// The next load is the one of module `index`.
pub fn at(index: usize) {
    if let Some(plan) = plan().as_mut() {
        plan.at = index;
    }
}

/// Closes the socket of each holder, whose end it reads. purba calls it at the
/// end of the run, and so does a zygote that purba forks itself.
pub fn stop() {
    if let Some(plan) = plan().take() {
        for holder in plan.holders {
            unsafe { libc::close(holder.sock) };
        }
    }
}

/// Lives as long as the run, and ends each holder with it.
pub struct Holders;

impl Drop for Holders {
    fn drop(&mut self) {
        stop();
    }
}

/// The absolute imports at the top level of `text`, or with `first` only those
/// above each other statement but the docstring.
fn imports(text: &str, first: bool) -> Vec<String> {
    let Ok(parsed) = ruff_python_parser::parse_module(text) else {
        return Vec::new();
    };
    let mut names: Vec<String> = Vec::new();
    let mut add = |name: &str| {
        if name != "__future__" && !names.iter().any(|known| known == name) {
            names.push(name.to_owned());
        }
    };
    for (index, statement) in parsed.syntax().body.iter().enumerate() {
        match statement {
            Stmt::Import(import) => import.names.iter().for_each(|alias| add(&alias.name)),
            Stmt::ImportFrom(import) if import.level == 0 => {
                import.module.iter().for_each(|module| add(module))
            }
            Stmt::Expr(text) if index == 0 && matches!(*text.value, Expr::StringLiteral(_)) => {}
            _ if first => break,
            _ => {}
        }
    }
    names
}

fn common(one: &[String], other: &[String]) -> usize {
    one.iter()
        .zip(other)
        .take_while(|(one, other)| one == other)
        .count()
}

impl Plan {
    /// What module `index` may share, without what a holder refused.
    fn path(&self, index: usize) -> Vec<String> {
        let wanted = &self.wanted[index];
        let refused = |name: &String| self.refused.contains(name);
        if self.share.above() {
            let end = wanted.iter().position(refused).unwrap_or(wanted.len());
            return wanted[..end].to_vec();
        }
        wanted
            .iter()
            .filter(|name| !refused(name))
            .cloned()
            .collect()
    }

    /// The holder with the most libraries that `libs` starts with.
    fn nearest(&self, libs: &[String]) -> Option<usize> {
        (0..self.holders.len())
            .filter(|&index| libs.starts_with(&self.holders[index].libs))
            .max_by_key(|&index| self.holders[index].libs.len())
    }
}

/// Makes each holder that the module that purba loads now needs.
pub fn ready(purba: &Purba<'_>) {
    holder(purba);
}

/// The socket of the holder that gives the zygote of the module that purba
/// loads now, and the index of that module.
fn holder(purba: &Purba<'_>) -> Option<(RawFd, usize)> {
    let mut guard = plan();
    let plan = guard.as_mut()?;
    loop {
        let path = plan.path(plan.at);
        // Each length that this module shares with a later one, so that a
        // later module finds a holder with no library that it does not import.
        let mut lengths: Vec<usize> = (plan.at + 1..plan.wanted.len())
            .map(|later| common(&path, &plan.path(later)))
            .filter(|length| *length > 0)
            .collect();
        if std::env::var_os("PURBA_PROTO_ALWAYS").is_some() && !path.is_empty() {
            lengths.push(path.len());
        }
        lengths.sort_unstable();
        lengths.dedup();
        let missing = lengths
            .into_iter()
            .find(|length| !plan.holders.iter().any(|had| had.libs == path[..*length]));
        let Some(length) = missing else {
            return plan
                .nearest(&path)
                .map(|index| (plan.holders[index].sock, plan.at));
        };
        let libs = path[..length].to_vec();
        let parent = plan.nearest(&libs);
        match create(purba, plan, parent, &libs) {
            Ok(sock) => {
                told(&format!("holds {}", libs.join(" ")));
                plan.holders.push(Holder { libs, sock });
            }
            Err(None) => return None,
            Err(Some((name, why))) => {
                told(&format!("refuses {name}: {why}"));
                plan.refused.push(name);
            }
        }
    }
}

/// Makes a holder of `libs`, from holder `parent` or from purba. Gives its
/// socket, or the library that it refuses and why.
fn create(
    purba: &Purba<'_>,
    plan: &Plan,
    parent: Option<usize>,
    libs: &[String],
) -> Result<RawFd, Option<(String, String)>> {
    let had = parent.map_or(0, |parent| plan.holders[parent].libs.len());
    let more = &libs[had..];
    let all = plan.share == Share::All;
    let (near, far) = sockets().map_err(|_| None)?;
    let (mut read, reply) = io::pipe().map_err(|_| None)?;
    let reply = OwnedFd::from(reply);
    match parent {
        Some(parent) => {
            let text = more.join("\n");
            let fds = [far.as_raw_fd(), reply.as_raw_fd()];
            let sock = plan.holders[parent].sock;
            give(sock, [1, u32::from(all), text.len() as u32], &fds).map_err(|_| None)?;
            let mut sock = std::mem::ManuallyDrop::new(unsafe { File::from_raw_fd(sock) });
            sock.write_all(text.as_bytes()).map_err(|_| None)?;
        }
        None => match fork(purba.py) {
            Ok(Forked::Child) => {
                let mut others: Vec<RawFd> = plan.holders.iter().map(|had| had.sock).collect();
                others.extend([near.into_raw_fd(), OwnedFd::from(read).into_raw_fd()]);
                live(
                    purba,
                    far,
                    File::from(reply),
                    more,
                    all,
                    &others,
                    plan.modules,
                )
            }
            Ok(Forked::Parent(_)) => {}
            Err(_) => return Err(None),
        },
    }
    drop((far, reply));
    let mut said = String::new();
    drop(read.read_to_string(&mut said));
    let last = said.lines().last().unwrap_or_default();
    if last == "ok" {
        return Ok(near.into_raw_fd());
    }
    Err(match last.split_once('\t') {
        Some(("at", name)) => Some((name.to_owned(), "its import ended the process".to_owned())),
        Some((name, why)) => Some((name.to_owned(), why.to_owned())),
        None => None,
    })
}

/// The ends of a zygote's pipes that the zygote keeps.
pub struct Ends {
    pub tests: RawFd,
    pub placed: RawFd,
    pub written: Option<RawFd>,
    pub outs: Vec<RawFd>,
}

/// Asks a holder for the zygote of the module that purba loads now. Gives its
/// pid and the pipe that gives its wait status, or `None` when purba forks it.
pub fn zygote(purba: &Purba<'_>, load: bool, ends: &Ends) -> Option<(libc::pid_t, File)> {
    let (sock, index) = holder(purba)?;
    let (read, reply) = io::pipe().ok()?;
    let mut read = File::from(OwnedFd::from(read));
    let mut fds = vec![reply.as_raw_fd(), ends.tests, ends.placed];
    fds.push(ends.written?);
    fds.extend(&ends.outs);
    give(sock, [2, u32::from(load), index as u32], &fds).ok()?;
    drop(reply);
    let mut pid = [0; 4];
    read.read_exact(&mut pid).ok()?;
    let pid = i32::from_ne_bytes(pid);
    (pid > 0).then_some((pid, read))
}

/// Waits for the zygote that a holder forked, and gives its wait status.
pub fn status(mut ends: File) -> libc::c_int {
    let mut status = [0; 4];
    match ends.read_exact(&mut status) {
        Ok(()) => i32::from_ne_bytes(status),
        // The holder died, so nobody knows.
        Err(_) => libc::SIGKILL,
    }
}

// --- the holder's side ------------------------------------------------------

/// A holder's life, in the child of the fork.
fn live(
    purba: &Purba<'_>,
    sock: OwnedFd,
    mut reply: File,
    libs: &[String],
    all: bool,
    others: &[RawFd],
    modules: *const Module,
) -> ! {
    let py = purba.py;
    for other in others {
        unsafe { libc::close(*other) };
    }
    crate::death::in_zygote();
    let written = crate::held::for_load();
    crate::held::point_away(written.as_ref());
    forked::call_atexit(py, "_clear");
    for name in libs {
        drop(writeln!(reply, "at\t{name}"));
        // PROTOTYPE (#1906): a library draws from the seed of the run and its name.
        crate::seeds::load(py, name, None);
        if let Err(why) = import(py, name, written.as_ref())
            && !all
        {
            drop(writeln!(
                reply,
                "{name}\t{}",
                why.replace(['\n', '\t'], " ")
            ));
            end_children();
            unsafe { libc::_exit(0) };
        }
        for held in [
            "numpy.random",
            "faker.generator",
            "factory.random",
            "model_bakery.random_gen",
        ] {
            crate::seeds::loaded(py, held);
        }
    }
    crate::death::out_of_zygote();
    drop(writeln!(reply, "ok"));
    drop(reply);
    loop {
        let Ok(Some(([kind, flag, number], mut fds))) = take(sock.as_raw_fd()) else {
            unsafe { libc::_exit(0) };
        };
        let mut fds = fds.drain(..);
        if kind == 1 {
            let mut text = vec![0; number as usize];
            let mut from =
                std::mem::ManuallyDrop::new(unsafe { File::from_raw_fd(sock.as_raw_fd()) });
            drop(from.read_exact(&mut text));
            let (Some(far), Some(reply)) = (fds.next(), fds.next()) else {
                continue;
            };
            if let Ok(Forked::Child) = fork_as_is(py) {
                let libs: Vec<String> = String::from_utf8_lossy(&text)
                    .lines()
                    .map(str::to_owned)
                    .collect();
                let own = [sock.into_raw_fd()];
                live(
                    purba,
                    far,
                    File::from(reply),
                    &libs,
                    flag == 1,
                    &own,
                    modules,
                )
            }
            continue;
        }
        let (Some(reply), Some(tests), Some(placed), Some(written)) =
            (fds.next(), fds.next(), fds.next(), fds.next())
        else {
            continue;
        };
        let outs: Vec<OwnedFd> = fds.collect();
        let mut reply = File::from(reply);
        match fork_as_is(py) {
            Ok(Forked::Child) => {
                drop((sock, reply));
                *forked::PLACE.lock().unwrap_or_else(PoisonError::into_inner) =
                    Some(File::from(placed));
                crate::held::start(py, Some(File::from(written)));
                // SAFETY: `modules` holds each module of the run, and `number` is one.
                let module = unsafe { &*modules.add(number as usize) };
                let inherited = crate::zygote::inherited();
                forked::zygote(
                    purba,
                    module,
                    flag == 1,
                    false,
                    &inherited,
                    (tests, None),
                    (Vec::new(), outs),
                )
            }
            Ok(Forked::Parent(pid)) => {
                drop((tests, placed, written, outs));
                drop(reply.write_all(&pid.to_ne_bytes()));
                let status = wait(pid).unwrap_or(0);
                drop(reply.write_all(&status.to_ne_bytes()));
            }
            Err(_) => drop(reply.write_all(&(-1i32).to_ne_bytes())),
        }
    }
}

/// Forks, and gives the child the state of `random` that this process has.
/// `random` seeds itself again in each fork, and a library may have seeded it.
fn fork_as_is(py: Python<'_>) -> io::Result<Forked> {
    let random = std::env::var_os("PURBA_PROTO_RESEED")
        .is_none()
        .then(|| py.import("sys").and_then(|sys| sys.getattr("modules")).ok())
        .flatten()
        .and_then(|modules| modules.get_item("random").ok());
    let state = random
        .as_ref()
        .and_then(|random| random.call_method0("getstate").ok());
    let forked = fork(py)?;
    if let (Forked::Child, Some(random), Some(state)) = (&forked, random, state) {
        drop(random.call_method1("setstate", (state,)));
    }
    Ok(forked)
}

const LOOK: &str = r#"
def look():
    import sys, os, threading, _signal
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

def bring(name, puts_back):
    import warnings
    before = look()
    with warnings.catch_warnings(record=True) as warned:
        warnings.simplefilter("always")
        filters = list(warnings.filters)
        __import__(name)
        if list(warnings.filters) != filters and not puts_back:
            return "it changes the warning filters"
        if warned:
            return "it warns"
    after = look()
    for what in before:
        if before[what] != after[what]:
            return "it changes " + what
    return None
"#;

/// Imports `name`. Gives why no other module may share it, if any.
fn import(py: Python<'_>, name: &str, written: Option<&File>) -> Result<(), String> {
    static BRING: pyo3::sync::PyOnceLock<Py<PyAny>> = pyo3::sync::PyOnceLock::new();
    let bring = BRING.get_or_init(py, || {
        let names = PyDict::new(py);
        let code = CString::new(LOOK).expect("no NUL");
        py.run(&code, Some(&names), None).expect("PROTOTYPE: look");
        let bring: Bound<'_, PyAny> = names
            .get_item("bring")
            .ok()
            .flatten()
            .expect("PROTOTYPE: bring");
        bring.unbind()
    });
    let before = forked::Held::now();
    let puts_back = std::env::var_os("PURBA_PROTO_FILTERS").is_some();
    let (result, landed) = interrupt::calling(py, || bring.bind(py).call1((name, puts_back)));
    if landed {
        return Err("an interrupt landed in its import".to_owned());
    }
    match result {
        Err(error) => return Err(format!("it raises {error}")),
        Ok(why) => {
            if let Ok(why) = why.extract::<String>() {
                return Err(why);
            }
        }
    }
    flush(py);
    if written.is_some_and(|file| file.metadata().is_ok_and(|file| file.len() > 0)) {
        return Err("it writes".to_owned());
    }
    if forked::threaded(py) {
        return Err("it leaves a thread".to_owned());
    }
    if before.grew(&forked::Held::now()) {
        return Err("it leaves a file descriptor or a shared mapping".to_owned());
    }
    if has_children() {
        return Err("it leaves a process".to_owned());
    }
    Ok(())
}

fn has_children() -> bool {
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    unsafe {
        libc::waitid(
            libc::P_ALL,
            0,
            &mut info,
            libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
        ) == 0
    }
}

/// Kills each child of a holder that refused a library.
/// shortcut: Linux only; macOS would ask `proc_listchildpids`.
fn end_children() {
    let own = crate::fork::pid().to_string();
    for entry in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Some(pid) = entry.file_name().to_str().and_then(|pid| pid.parse().ok()) else {
            continue;
        };
        let stat = std::fs::read_to_string(entry.path().join("stat")).unwrap_or_default();
        let parent = stat
            .rsplit_once(") ")
            .and_then(|(_, rest)| rest.split(' ').nth(1));
        if parent == Some(own.as_str()) {
            unsafe { libc::kill(pid, libc::SIGKILL) };
        }
    }
}

fn based() -> bool {
    std::env::var_os("PURBA_PROTO_BASE").is_some()
}

/// In a zygote, before its load: puts the module's folder first on `sys.path`.
pub fn base(py: Python<'_>, module: &Module, root: &Path) {
    let folder = module.path.at(root);
    if let Some(folder) = folder.parent().filter(|_| based()) {
        drop(
            PyModule::import(py, "sys")
                .and_then(|sys| sys.getattr("path"))
                .and_then(|path| path.call_method1("insert", (0, folder.to_string_lossy()))),
        );
    }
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

const MOST: usize = 80;

/// Sends three numbers, and `fds` beside them.
fn give(sock: RawFd, numbers: [u32; 3], fds: &[RawFd]) -> io::Result<()> {
    let mut bytes: Vec<u8> = numbers
        .iter()
        .flat_map(|number| number.to_ne_bytes())
        .collect();
    let mut part = libc::iovec {
        iov_base: bytes.as_mut_ptr().cast(),
        iov_len: bytes.len(),
    };
    let size = size_of_val(fds) as u32;
    let mut room = [0u64; MOST];
    unsafe {
        let mut message: libc::msghdr = std::mem::zeroed();
        message.msg_iov = &mut part;
        message.msg_iovlen = 1;
        message.msg_control = room.as_mut_ptr().cast();
        message.msg_controllen = libc::CMSG_SPACE(size) as _;
        let head = libc::CMSG_FIRSTHDR(&message);
        (*head).cmsg_level = libc::SOL_SOCKET;
        (*head).cmsg_type = libc::SCM_RIGHTS;
        (*head).cmsg_len = libc::CMSG_LEN(size) as _;
        std::ptr::copy_nonoverlapping(fds.as_ptr(), libc::CMSG_DATA(head).cast(), fds.len());
        while libc::sendmsg(sock, &message, 0) < 0 {
            let error = io::Error::last_os_error();
            if error.kind() != io::ErrorKind::Interrupted {
                return Err(error);
            }
        }
    }
    Ok(())
}

/// Takes three numbers and the descriptors beside them, or `None` at the end.
fn take(sock: RawFd) -> io::Result<Option<([u32; 3], Vec<OwnedFd>)>> {
    let mut bytes = [0u8; 12];
    let mut part = libc::iovec {
        iov_base: bytes.as_mut_ptr().cast(),
        iov_len: bytes.len(),
    };
    let mut room = [0u64; MOST];
    let mut fds = Vec::new();
    unsafe {
        let mut message: libc::msghdr = std::mem::zeroed();
        message.msg_iov = &mut part;
        message.msg_iovlen = 1;
        message.msg_control = room.as_mut_ptr().cast();
        message.msg_controllen = size_of_val(&room) as _;
        loop {
            match libc::recvmsg(sock, &mut message, 0) {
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
        let head = libc::CMSG_FIRSTHDR(&message);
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
