//! PROTOTYPE (#1925), throwaway: a stock that the cases of a run share.
//!
//! An owner is a process that starts one such stock, holds it, and runs no
//! test. purba forks it as the first case takes the stock, and talks to it on a
//! socket: `start`, `print` for a fingerprint, and `stop`. No case talks to it.
//! A case gets a copy of the value of `start`, which crosses as a pickle. An
//! owner that reads the end of its socket stops its stock, so it ends with purba.
//!
//! | variable | value | what it does |
//! |---|---|---|
//! | `PURBA_PROTO_STOCK` | `case`, or unset | the control: each case starts its own |
//! | | `module`, `run` | the cases of a module, or of the run, share one |
//! | `PURBA_PROTO_OWNER` | `import`, or unset | purba forks the owner, which imports the class |
//! | | `zygote` | the zygote of the first module that takes it forks the owner |
//! | `PURBA_PROTO_LATE` | `pair`, or unset | a change names the case that ran and the one before it |
//! | | `ran` | it names the case that ran alone |
//! | | `again` | purba runs the case again, on a new stock, and names the one that changes it |
//! | `PURBA_PROTO_NEW` | `compare`, or unset | a new start with another first fingerprint blocks the later cases |
//! | | `trust` | nothing compares a new start |
//! | | `block` | no new start: a change blocks the later cases |
//! | `PURBA_PROTO_FAILED` | `once`, or unset | a start that fails blocks the later cases |
//! | | `each` | each case tries again |
//! | `PURBA_PROTO_TWICE` | `1` | reads the first fingerprint twice, and refuses a stock whose reads differ |
//! | `PURBA_PROTO_GROUP_OF_OWNER` | `one` | the owner stays in purba's process group |
//! | `PURBA_PROTO_START_MS` | 60000 | the clock of each call of a method of the stock |
//! | `PURBA_PROTO_TOLD` | `1` | writes each start and each stop to stderr |
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::fd::{AsRawFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use purba_fixtures::shared::{Owned, Print, Told, Want};
use pyo3::{Bound, PyAny, PyErr, Python};

use crate::fork::{Forked, fork, lost, pid, wait};
use crate::{Error, Module, Purba, Zygote, forked, interrupt, whence};

fn is(name: &str, value: &str) -> bool {
    std::env::var(name).as_deref() == Ok(value)
}

fn ms(name: &str, default: u64) -> Duration {
    let set = std::env::var(name).ok().and_then(|ms| ms.parse().ok());
    Duration::from_millis(set.unwrap_or(default))
}

fn told(words: impl FnOnce() -> String) {
    if std::env::var_os("PURBA_PROTO_TOLD").is_some() {
        eprintln!("shared: {}", words());
    }
}

// --- what crosses the socket ------------------------------------------------

fn put(to: &mut impl Write, fields: &[&str]) -> io::Result<()> {
    let mut bytes = (fields.len() as u32).to_ne_bytes().to_vec();
    for field in fields {
        bytes.extend((field.len() as u32).to_ne_bytes());
        bytes.extend(field.as_bytes());
    }
    to.write_all(&bytes)
}

/// The next fields, or `None` once the other side ended.
fn get(from: &mut impl Read) -> Option<Vec<String>> {
    let mut number = || {
        let mut bytes = [0; 4];
        from.read_exact(&mut bytes).ok()?;
        Some((u32::from_ne_bytes(bytes), ()))
    };
    let (count, ()) = number()?;
    let mut fields = Vec::new();
    for _ in 0..count {
        let mut bytes = [0; 4];
        from.read_exact(&mut bytes).ok()?;
        let mut text = vec![0; u32::from_ne_bytes(bytes) as usize];
        from.read_exact(&mut text).ok()?;
        fields.push(String::from_utf8_lossy(&text).into_owned());
    }
    Some(fields)
}

// --- which case takes which stock -------------------------------------------

type Wants = HashMap<(String, String), Result<Vec<Want>, String>>;
static WANTS: Mutex<Option<Wants>> = Mutex::new(None);

fn wants_file() -> PathBuf {
    std::env::temp_dir().join(format!("purba-proto-shared-{}", interrupt::purba()))
}

/// In the zygote, after its load: writes the shared stocks of each case, which
/// it reads from the signatures. It calls no fixture.
pub fn name_wants(module: &Bound<'_, PyAny>, folders: &whence::Folders) {
    use pyo3::types::PyAnyMethods;
    use pyo3::types::PyListMethods;
    if !purba_fixtures::shared::on() {
        return;
    }
    let shown = |file: &str| whence::from_root(folders, file);
    let mut lines = Vec::new();
    let mut add = |function: &str, case: &str, wants: Result<Vec<Want>, String>| match wants {
        Err(words) => lines.push([function, case, "refused", &words].join("\u{1f}")),
        Ok(wants) => {
            for want in wants {
                let needs = want.needs.join("\u{1e}");
                let fields = [function, case, "takes", &want.key, &want.name, &want.module];
                lines.push([&fields[..], &[&want.file, &needs]].concat().join("\u{1f}"));
            }
        }
    };
    for name in module.dir().iter().flat_map(|names| names.iter()) {
        let (Ok(name), Ok(object)) = (
            name.extract::<String>(),
            name.extract::<String>()
                .map_err(PyErr::from)
                .and_then(|name| module.getattr(name)),
        ) else {
            continue;
        };
        if let Some(cased) = purba_kit::cased(&object) {
            if purba_fixtures::takes_a_stock(&cased.test)
                || cased.keys.len().unwrap_or(0) + cased.by_place.len().unwrap_or(0) > 0
            {
                let function: String = cased
                    .test
                    .getattr("__name__")
                    .and_then(|name| name.extract())
                    .unwrap_or_default();
                let wants =
                    purba_fixtures::shared::wants(&cased.test, Some((&name, &object)), &shown);
                add(&function, &name, wants);
            }
        } else if name.starts_with("test") && purba_fixtures::takes_a_stock(&object) {
            add(
                &name,
                "",
                purba_fixtures::shared::wants(&object, None, &shown),
            );
        }
    }
    drop(std::fs::write(wants_file(), lines.join("\u{1d}")));
}

/// In purba, once a module loaded: reads what its zygote wrote.
pub fn read_wants() {
    let mut wants = Wants::new();
    let text = std::fs::read_to_string(wants_file()).unwrap_or_default();
    drop(std::fs::remove_file(wants_file()));
    for line in text.split('\u{1d}').filter(|line| !line.is_empty()) {
        let fields: Vec<&str> = line.split('\u{1f}').collect();
        let entry = wants
            .entry((fields[0].to_owned(), fields[1].to_owned()))
            .or_insert_with(|| Ok(Vec::new()));
        if fields[2] == "refused" {
            *entry = Err(fields[3].to_owned());
        } else if let Ok(entry) = entry {
            entry.push(Want {
                key: fields[3].to_owned(),
                name: fields[4].to_owned(),
                module: fields[5].to_owned(),
                file: fields[6].to_owned(),
                needs: fields[7]
                    .split('\u{1e}')
                    .filter(|key| !key.is_empty())
                    .map(str::to_owned)
                    .collect(),
            });
        }
    }
    *WANTS.lock().unwrap_or_else(PoisonError::into_inner) = Some(wants);
}

// --- purba's side -----------------------------------------------------------

struct Owner {
    want: Want,
    /// The module whose case took it first.
    path: purba_config::FromRoot,
    pid: libc::pid_t,
    /// Whether purba forked it, and so waits for it.
    child: bool,
    /// The socket, while the stock is up.
    sock: Option<UnixStream>,
    /// What the owner and its server write.
    log: Option<File>,
    from: u64,
    value: String,
    /// The first fingerprint of the first start.
    first: Option<String>,
    /// The last case that took it.
    last: String,
    starts: u32,
    /// The words that block each later case.
    refuses: Option<String>,
}

/// A stock that a case left changed, or whose fingerprint raised after it.
pub struct Found {
    pub key: String,
    pub error: Error,
}

struct Run {
    owners: Vec<Owner>,
    /// The key of each stock of the case that runs now.
    current: Vec<String>,
    found: Vec<Found>,
}

static RUN: Mutex<Run> = Mutex::new(Run {
    owners: Vec::new(),
    current: Vec::new(),
    found: Vec::new(),
});

fn run() -> MutexGuard<'static, Run> {
    RUN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether a case may run, once purba started what it takes.
pub enum Ready {
    Go,
    /// The start of a stock failed: the error, and what the stock wrote.
    Refused(Error, Vec<u8>),
    Blocked(String),
    Unreached,
}

enum Heard {
    Said(Vec<String>),
    /// The owner ended, or purba killed it.
    Ended,
}

struct Answer {
    heard: Heard,
    /// Whether the clock ran out.
    late: bool,
}

impl Owner {
    fn ask(&mut self, fields: &[&str], yields: bool) -> Answer {
        if let Some(sock) = self.sock.as_mut() {
            drop(put(sock, fields));
        }
        self.hear(yields)
    }

    /// Waits for the next answer. When the clock runs out, the owner gets
    /// SIGINT, and SIGKILL after the grace. With `yields`, the first interrupt
    /// of the run reaches the owner too.
    fn hear(&mut self, yields: bool) -> Answer {
        let Some(sock) = self.sock.as_mut() else {
            return Answer {
                heard: Heard::Ended,
                late: false,
            };
        };
        let mut until = Instant::now() + ms("PURBA_PROTO_START_MS", 60_000);
        let (mut late, mut told, mut killed) = (false, false, false);
        loop {
            if yields && !told && interrupt::first() != 0 {
                told = true;
                unsafe { libc::kill(self.pid, libc::SIGINT) };
            }
            let now = Instant::now();
            if now >= until && !killed {
                if late {
                    killed = true;
                    kill_all(self.pid);
                } else {
                    late = true;
                    until = now + ms("PURBA_PROTO_GRACE_MS", 1000);
                    unsafe { libc::kill(self.pid, libc::SIGINT) };
                }
            }
            let mut fd = libc::pollfd {
                fd: sock.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            // An interrupt ends the poll. One that lands just before it waits 50 ms.
            if unsafe { libc::poll(&mut fd, 1, 50) } > 0 {
                let heard = get(sock).map_or(Heard::Ended, Heard::Said);
                return Answer { heard, late };
            }
        }
    }

    /// Closes the socket, ends what is left, and waits for the owner. Gives how
    /// it ended, when purba forked it.
    fn reap(&mut self) -> Option<libc::c_int> {
        if let Some(sock) = self.sock.take() {
            drop(sock.shutdown(std::net::Shutdown::Write));
            let mut fd = libc::pollfd {
                fd: sock.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            let grace = ms("PURBA_PROTO_GRACE_MS", 1000).as_millis() as i32;
            if unsafe { libc::poll(&mut fd, 1, grace) } <= 0 {
                kill_all(self.pid);
            }
        }
        // The group outlives its leader, and keeps the pid from another process.
        if !one_group() {
            unsafe { libc::kill(-self.pid, libc::SIGKILL) };
        }
        let status = self.child.then(|| wait(self.pid).ok()).flatten();
        crate::death::owner_reaped(self.pid);
        status
    }

    /// What the stock wrote since the case began.
    fn wrote(&mut self) -> Vec<u8> {
        let mut text = Vec::new();
        if let Some(log) = self.log.as_mut() {
            drop(log.seek(SeekFrom::Start(self.from)));
            drop(log.read_to_end(&mut text));
        }
        if text.is_empty() {
            return text;
        }
        let mut under = format!("{} wrote:\n", self.want.name).into_bytes();
        under.extend(text);
        under
    }

    /// The error of a method that ran past its clock.
    fn past(&self, method: &str) -> Error {
        Error::project(format!(
            "{}.{method} ran past {} s",
            self.want.name,
            ms("PURBA_PROTO_START_MS", 60_000).as_secs_f64()
        ))
    }

    /// The error of an owner that ended with no answer.
    fn gone(&mut self, what: &str) -> Error {
        let name = self.want.name.clone();
        Error::project(match self.reap() {
            Some(status) => format!("{name}: {}", lost(status, what)),
            None => format!("{name}: its process ended before {what}"),
        })
    }
}

fn one_group() -> bool {
    is("PURBA_PROTO_GROUP_OF_OWNER", "one")
}

/// Kills the owner `pid`, its group, and each process under it.
fn kill_all(owner: libc::pid_t) {
    let under = descendants(owner);
    unsafe {
        if !one_group() {
            libc::kill(-owner, libc::SIGKILL);
        }
        libc::kill(owner, libc::SIGKILL);
        for (pid, _) in under {
            libc::kill(pid, libc::SIGKILL);
        }
    }
}

/// Each process under `top` that has not ended, with its name.
/// shortcut: Linux only; macOS would ask `proc_listchildpids`.
fn descendants(top: libc::pid_t) -> Vec<(libc::pid_t, String)> {
    let mut all = Vec::new();
    for entry in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Some(pid) = entry.file_name().to_str().and_then(|pid| pid.parse().ok()) else {
            continue;
        };
        let stat = std::fs::read_to_string(entry.path().join("stat")).unwrap_or_default();
        let (Some((_, name)), Some((_, rest))) = (
            stat.rsplit_once(") ")
                .and_then(|(head, _)| head.split_once('(')),
            stat.rsplit_once(") "),
        ) else {
            continue;
        };
        let mut rest = rest.split(' ');
        let (state, parent) = (
            rest.next(),
            rest.next().and_then(|pid| pid.parse::<libc::pid_t>().ok()),
        );
        if let (Some(state), Some(parent)) = (state, parent)
            && state != "Z"
        {
            all.push((pid, parent, name.to_owned()));
        }
    }
    let mut found: Vec<(libc::pid_t, String)> = Vec::new();
    let mut tops: Vec<libc::pid_t> = vec![top];
    while let Some(top) = tops.pop() {
        for (pid, _, name) in all.iter().filter(|(_, parent, _)| *parent == top) {
            tops.push(*pid);
            found.push((*pid, name.clone()));
        }
    }
    found
}

/// A file with no name that each write goes to the end of, and its reader.
fn log_at(path: &PathBuf) -> io::Result<(File, File)> {
    let write = OpenOptions::new()
        .append(true)
        .create_new(true)
        .open(path)?;
    let read = File::open(path)?;
    Ok((write, read))
}

/// Forks an owner for `want`, and gives its pid, its socket and its log.
fn spawn(
    purba: &Purba<'_>,
    module: &Module,
    zygote: &mut Zygote,
    (function, case): (&str, Option<&str>),
    want: &Want,
) -> io::Result<(libc::pid_t, bool, UnixStream, File)> {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let next = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!("purba-proto-owner-{}-{next}", pid()));
    let log_path = path.with_extension("log");
    let (write, read) = log_at(&log_path)?;
    if is("PURBA_PROTO_OWNER", "zygote") && crate::zygote::loads() {
        let listener = UnixListener::bind(&path)?;
        zygote.tell(&crate::frame::Message::Owner {
            function: function.to_owned(),
            case: case.unwrap_or_default().to_owned(),
            key: want.key.clone(),
            path: path.display().to_string(),
        });
        let mut fd = libc::pollfd {
            fd: listener.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let came = (0..100).any(|_| unsafe { libc::poll(&mut fd, 1, 50) } > 0);
        let given = came
            .then(|| listener.accept())
            .ok_or(io::ErrorKind::TimedOut)?;
        drop(std::fs::remove_file(&path));
        drop(std::fs::remove_file(&log_path));
        let (mut sock, _) = given?;
        let pid = get(&mut sock).and_then(|fields| fields[0].parse().ok());
        return Ok((pid.ok_or(io::ErrorKind::UnexpectedEof)?, false, sock, read));
    }
    drop(std::fs::remove_file(&log_path));
    let (near, far) = UnixStream::pair()?;
    match fork(purba.py)? {
        Forked::Child => {
            let own = module.path.at(&purba.folders.root).canonicalize().ok()
                == Some(PathBuf::from(&want.file));
            live(
                purba.py,
                &purba.folders,
                far.into(),
                write.into(),
                |undoing| {
                    let what = format!("the import of {}", want.module);
                    if own {
                        return forked::class_of(purba, module, &want.name);
                    }
                    purba_fixtures::shared::import(purba.py, &want.module, &want.name)
                        .map_err(|err| purba_fixtures::shared::words(&what, &err, undoing))
                },
            )
        }
        Forked::Parent(pid) => Ok((pid, true, near, read)),
    }
}

/// Before purba asks for a case: starts each shared stock that the case takes
/// and that is not up, and compares the fingerprint of each other one. Gives
/// each one that changed since the last case that took it, and whether the case
/// may run.
pub fn ready(
    purba: &Purba<'_>,
    module: &Module,
    zygote: &mut Zygote,
    test: (&str, Option<&str>),
    label: &str,
) -> (Vec<Found>, Ready) {
    let mut late = Vec::new();
    run().current.clear();
    let wants = {
        let wants = WANTS.lock().unwrap_or_else(PoisonError::into_inner);
        let key = (test.0.to_owned(), test.1.unwrap_or_default().to_owned());
        wants.as_ref().and_then(|wants| wants.get(&key)).cloned()
    };
    let wants = match wants {
        None => return (late, Ready::Go),
        Some(Err(words)) => return (late, Ready::Refused(Error::project(words), Vec::new())),
        Some(Ok(wants)) if wants.is_empty() => return (late, Ready::Go),
        Some(Ok(wants)) => wants,
    };
    for want in &wants {
        if interrupt::kept(purba.py) {
            return (late, Ready::Unreached);
        }
        let mut found = None;
        {
            let mut run = run();
            match run
                .owners
                .iter_mut()
                .find(|owner| owner.want.key == want.key)
            {
                Some(owner) => {
                    if let Some(words) = &owner.refuses {
                        return (late, Ready::Blocked(words.clone()));
                    }
                    if owner.sock.is_some() {
                        found = owner.compare(" before the next case that takes it").err();
                    }
                }
                None => run.owners.push(Owner {
                    want: want.clone(),
                    path: module.path.clone(),
                    pid: 0,
                    child: false,
                    sock: None,
                    log: None,
                    from: 0,
                    value: String::new(),
                    first: None,
                    last: String::new(),
                    starts: 0,
                    refuses: None,
                }),
            }
        }
        if let Some(error) = found {
            if interrupt::kept(purba.py) {
                return (late, Ready::Unreached);
            }
            let last = run().owner(&want.key).last.clone();
            late.push(Found {
                key: want.key.clone(),
                error,
            });
            for error in changed(&want.key, &last) {
                late.push(Found {
                    key: want.key.clone(),
                    error,
                });
            }
            if let Some(words) = &run().owner(&want.key).refuses {
                return (late, Ready::Blocked(words.clone()));
            }
        }
        if run().owner(&want.key).sock.is_none() {
            match start(purba, module, zygote, test, want, label) {
                Ready::Go => {}
                other => return (late, other),
            }
        }
    }
    let mut run = run();
    let mut values = Vec::new();
    for want in &wants {
        let owner = run.owner(&want.key);
        values.push((want.key.clone(), owner.value.clone()));
        owner.last = label.to_owned();
        if owner.starts > 1 || !owner.value.is_empty() {
            owner.from = owner
                .log
                .as_ref()
                .and_then(|log| log.metadata().ok())
                .map_or(0, |at| at.len());
        }
    }
    zygote.tell(&crate::frame::Message::Values(values));
    run.current = wants.into_iter().map(|want| want.key).collect();
    (late, Ready::Go)
}

impl Run {
    fn owner(&mut self, key: &str) -> &mut Owner {
        self.owners
            .iter_mut()
            .find(|owner| owner.want.key == key)
            .expect("PROTOTYPE: an owner")
    }
}

fn start(
    purba: &Purba<'_>,
    module: &Module,
    zygote: &mut Zygote,
    test: (&str, Option<&str>),
    want: &Want,
    label: &str,
) -> Ready {
    let since = Instant::now();
    let needs: Vec<(String, String)> = {
        let mut run = run();
        want.needs
            .iter()
            .map(|key| (key.clone(), run.owner(key).value.clone()))
            .collect()
    };
    let spawned = spawn(purba, module, zygote, test, want);
    let mut run = run();
    let owner = run.owner(&want.key);
    let once = !is("PURBA_PROTO_FAILED", "each");
    let fail = |owner: &mut Owner, error: Error| {
        if once {
            owner.refuses = Some(format!("{} did not start for {label}", want.name));
        }
        let text = owner.wrote();
        Ready::Refused(error, text)
    };
    match spawned {
        Ok((pid, child, sock, log)) => {
            owner.pid = pid;
            owner.child = child;
            owner.sock = Some(sock);
            owner.log = Some(log);
            owner.from = 0;
            owner.starts += 1;
        }
        Err(error) => {
            return fail(owner, Error::project(format!("purba cannot fork: {error}")));
        }
    }
    let was = owner.first.clone().unwrap_or_default();
    let twice = if is("PURBA_PROTO_TWICE", "1") {
        "1"
    } else {
        ""
    };
    let mut fields = vec!["start", twice, &was];
    for (key, value) in &needs {
        fields.extend([key.as_str(), value.as_str()]);
    }
    let Answer { heard, late } = owner.ask(&fields, true);
    let landed = interrupt::kept(purba.py) || interrupt::first() != 0;
    let fields = match heard {
        Heard::Said(fields) => fields,
        Heard::Ended => {
            let gone = owner.gone("its start ended");
            if landed {
                return Ready::Unreached;
            }
            let error = if late { owner.past("start") } else { gone };
            return fail(owner, error);
        }
    };
    told(|| {
        format!(
            "{} {} for {label}, start {}, {} ms",
            fields[0],
            want.name,
            owner.starts,
            since.elapsed().as_millis()
        )
    });
    if fields[0] != "up" {
        owner.reap();
        if landed {
            return Ready::Unreached;
        }
        if late {
            let error = owner.past("start");
            return fail(owner, error);
        }
        let under = Some(fields[2].clone()).filter(|under| !under.is_empty());
        return fail(owner, Error::project(fields[1].clone()).raised_in(under));
    }
    owner.value = fields[1].clone();
    let (kind, expected, reading) = (&fields[3], &fields[4], &fields[5]);
    let lines = Some(format!("expected  {expected}\nreading   {reading}"));
    let words = match kind.as_str() {
        "read" => Some(format!(
            "{}.fingerprint gives two values in two reads, with no case between them",
            want.name
        )),
        "start" if !is("PURBA_PROTO_NEW", "trust") => Some(format!(
            "a new start of {} gives another fingerprint",
            want.name
        )),
        _ => None,
    };
    if owner.first.is_none() {
        owner.first = Some(fields[2].clone());
    }
    let Some(words) = words else {
        return Ready::Go;
    };
    let last = owner.last.clone();
    let key = want.key.clone();
    let is_read = kind == "read";
    drop(run);
    drop(end(&key));
    let mut run = self::run();
    let owner = run.owner(&key);
    if is_read {
        return fail(owner, Error::project(words).raised_in(lines));
    }
    let words = format!(
        "{last} left {} changed, and {words}: expected {expected}, reading {reading}",
        want.name
    );
    owner.refuses = Some(words.clone());
    Ready::Blocked(words)
}

impl Owner {
    /// Takes a fingerprint, and gives the error when it is not the first one.
    fn compare(&mut self, when: &str) -> Result<(), Error> {
        let Answer { heard, late } = self.ask(&["print", when], true);
        let fields = match heard {
            Heard::Said(fields) => fields,
            Heard::Ended => {
                let gone = self.gone("its fingerprint");
                return Err(if late { self.past("fingerprint") } else { gone });
            }
        };
        match fields[0].as_str() {
            "same" => Ok(()),
            "differs" => Err(Error::project(format!(
                "[stock-left-changed] {}{when}",
                self.want.name
            ))
            .raised_in(Some(format!(
                "expected  {}\nreading   {}",
                fields[1], fields[2]
            )))),
            _ if late => Err(self.past("fingerprint")),
            _ => Err(Error::project(fields[1].clone())
                .raised_in(Some(fields[2].clone()).filter(|under| !under.is_empty()))),
        }
    }
}

/// After the process of a case ended, and after its replays: compares each
/// shared stock that it took. Gives whether one changed. An interrupted run
/// compares nothing, since no later case runs.
pub fn after() -> bool {
    let mut run = run();
    let current = run.current.clone();
    let mut any = false;
    for key in current.iter().rev() {
        if interrupt::first() != 0 {
            break;
        }
        if run.found.iter().any(|found| found.key == *key) {
            any = true;
            continue;
        }
        if let Err(error) = run.owner(key).compare(" after the case") {
            if interrupt::first() != 0 {
                break;
            }
            any = true;
            run.found.push(Found {
                key: key.clone(),
                error,
            });
        }
    }
    any
}

/// What `after` found, once.
pub fn found() -> Vec<Found> {
    std::mem::take(&mut run().found)
}

/// What the stocks of the case that ran wrote since it began.
pub fn wrote() -> Vec<u8> {
    let mut run = run();
    let current = run.current.clone();
    current
        .iter()
        .flat_map(|key| run.owner(key).wrote())
        .collect()
}

/// Ends the stock `key`, which the case `by` left changed, and with
/// `PURBA_PROTO_NEW=block` blocks each later case. Gives what `stop` raised.
pub fn changed(key: &str, by: &str) -> Vec<Error> {
    let errors = end(key);
    let mut run = run();
    let owner = run.owner(key);
    if is("PURBA_PROTO_NEW", "block") {
        owner.refuses = Some(format!("{by} left {} changed", owner.want.name));
    }
    errors
}

/// Stops the stock `key`, after each stock that takes it.
fn end(key: &str) -> Vec<Error> {
    let above: Vec<String> = run()
        .owners
        .iter()
        .filter(|owner| owner.sock.is_some() && owner.want.needs.iter().any(|need| need == key))
        .map(|owner| owner.want.key.clone())
        .collect();
    let mut errors: Vec<Error> = above.iter().flat_map(|above| end(above)).collect();
    let mut run = run();
    let owner = run.owner(key);
    if owner.sock.is_none() {
        return errors;
    }
    let since = Instant::now();
    let Answer { heard, late } = owner.ask(&["stop"], false);
    let name = owner.want.name.clone();
    match heard {
        Heard::Said(fields) => {
            for told in fields[2..].chunks(2) {
                errors.push(if late {
                    owner.past("stop")
                } else {
                    let under = Some(told[1].clone()).filter(|under| !under.is_empty());
                    Error::project(told[0].clone()).raised_in(under)
                });
            }
            if !fields[1].is_empty() {
                errors.push(Error::project(format!(
                    "[stock-left-process] {name}.stop left {} alive",
                    fields[1]
                )));
            }
            owner.reap();
        }
        Heard::Ended => {
            let gone = owner.gone("its stop ended");
            // A second interrupt killed it.
            if !crate::turn::killed() {
                errors.push(if late { owner.past("stop") } else { gone });
            }
        }
    }
    owner.value.clear();
    told(|| format!("stopped {name}, {} ms", since.elapsed().as_millis()));
    errors
}

/// Stops each stock, the last one that started first. Gives each error beside
/// the module whose case took the stock first.
pub fn end_all() -> Vec<(purba_config::FromRoot, Error)> {
    let owners: Vec<(String, purba_config::FromRoot)> = run()
        .owners
        .iter()
        .rev()
        .map(|owner| (owner.want.key.clone(), owner.path.clone()))
        .collect();
    let mut errors = Vec::new();
    for (key, path) in owners {
        errors.extend(end(&key).into_iter().map(|error| (path.clone(), error)));
    }
    run().owners.clear();
    errors
}

/// Lives as long as the run, and stops each stock when the run breaks off.
pub struct Owners;

impl Drop for Owners {
    fn drop(&mut self) {
        drop(end_all());
    }
}

/// In a process that purba forks beside its owners: closes purba's sockets.
pub fn in_child() {
    for owner in &mut run().owners {
        drop(owner.sock.take());
        drop(owner.log.take());
    }
}

// --- the owner's side -------------------------------------------------------

/// In a child of the zygote: lives as the owner of the class that `find` gives.
pub fn live_in_zygote<'py>(
    py: Python<'py>,
    folders: &whence::Folders,
    path: &str,
    find: impl FnOnce() -> Option<Bound<'py, PyAny>>,
) -> ! {
    let log = OpenOptions::new()
        .append(true)
        .open(PathBuf::from(path).with_extension("log"));
    let (Ok(mut sock), Ok(log)) = (UnixStream::connect(path), log) else {
        unsafe { libc::_exit(1) }
    };
    drop(put(&mut sock, &[&pid().to_string()]));
    live(py, folders, sock.into(), log.into(), |_| {
        find().ok_or_else(|| ("PROTOTYPE: no class".to_owned(), None))
    })
}

fn live<'py>(
    py: Python<'py>,
    folders: &whence::Folders,
    sock: OwnedFd,
    log: OwnedFd,
    class: impl FnOnce(&purba_fixtures::Undoing<'_>) -> Result<Bound<'py, PyAny>, Told>,
) -> ! {
    let lives = std::panic::AssertUnwindSafe(|| lives(py, folders, sock, log, class));
    let _ = std::panic::catch_unwind(lives);
    unsafe { libc::_exit(101) }
}

fn lives<'py>(
    py: Python<'py>,
    folders: &whence::Folders,
    sock: OwnedFd,
    log: OwnedFd,
    class: impl FnOnce(&purba_fixtures::Undoing<'_>) -> Result<Bound<'py, PyAny>, Told>,
) -> ! {
    unsafe {
        if !one_group() {
            libc::setpgid(0, 0);
        }
        #[cfg(target_os = "linux")]
        libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1);
        let null = libc::open(c"/dev/null".as_ptr(), libc::O_RDWR);
        libc::dup2(null, 0);
        libc::dup2(log.as_raw_fd(), 1);
        libc::dup2(log.as_raw_fd(), 2);
        // The pipes of the zygote, and the socket of each other owner. A zygote
        // whose pipe of asks stays open here never ends.
        let sock: RawFd = sock.as_raw_fd();
        for (fd, _, _) in crate::descriptors::listed().unwrap_or_default() {
            if fd > 2 && fd != sock {
                libc::close(fd);
            }
        }
    }
    std::mem::forget(log);
    let mut sock = unsafe { UnixStream::from_raw_fd(sock.into_raw_fd()) };
    crate::death::in_owner();
    interrupt::forget();
    crate::held::skip_breakpoints();
    forked::call_atexit(py, "_clear");
    let undoing = purba_fixtures::Undoing {
        shown: Box::new(|file: &str| whence::from_root(folders, file)),
        frame: Box::new(|err: &PyErr| whence::of(py, folders, err, None)),
        kept: Box::new(interrupt::kept_now),
    };
    let mut class = Some(class);
    let mut owned: Option<Owned> = None;
    let failed = |sock: &mut UnixStream, owned: Option<Owned>, (words, under): Told| -> ! {
        if let Some(owned) = owned {
            drop(owned.stop(py, &undoing));
        }
        finish(py);
        drop(put(sock, &["failed", &words, &under.unwrap_or_default()]));
        unsafe { libc::_exit(0) }
    };
    // A server that runs in a thread of this process needs the GIL.
    while let Some(fields) = py.detach(|| get(&mut sock)) {
        interrupt::forget();
        match fields[0].as_str() {
            "start" => {
                let needs = fields[3..]
                    .chunks(2)
                    .map(|pair| (pair[0].clone(), pair[1].clone()));
                purba_fixtures::shared::give(needs.collect());
                let class = class.take().expect("PROTOTYPE: one start");
                let ((up, result), _) = interrupt::calling(py, || match class(&undoing) {
                    Ok(class) => Owned::start(&class, &undoing),
                    Err(told) => (None, Err(told)),
                });
                let value = match result {
                    Ok(value) => value,
                    Err(told) => failed(&mut sock, up, told),
                };
                let mut up = up.expect("PROTOTYPE: a stock that started");
                let was = Some(fields[2].as_str()).filter(|was| !was.is_empty());
                let twice = fields[1] == "1";
                let (first, _) = interrupt::calling(py, || up.first(py, was, twice, &undoing));
                match first {
                    Ok((token, differs)) => {
                        let (kind, expected, reading) = differs.unwrap_or_default();
                        drop(put(
                            &mut sock,
                            &["up", &value, &token, kind, &expected, &reading],
                        ));
                    }
                    Err(told) => failed(&mut sock, Some(up), told),
                }
                owned = Some(up);
            }
            "print" => {
                let print = |owned: &Owned| owned.print(py, &fields[1], &undoing);
                let (print, _) =
                    interrupt::calling(py, || owned.as_ref().map_or(Print::Same, print));
                drop(match print {
                    Print::Same => put(&mut sock, &["same"]),
                    Print::Differs(expected, reading) => {
                        put(&mut sock, &["differs", &expected, &reading])
                    }
                    Print::Raised((words, under)) => {
                        put(&mut sock, &["raised", &words, &under.unwrap_or_default()])
                    }
                });
            }
            _ => {
                // No interrupt raises in a stop: it goes on when purba dies, and its clock
                // ends one that hangs.
                let errors = owned
                    .take()
                    .map_or_else(Vec::new, |owned| owned.stop(py, &undoing));
                let left = finish(py);
                let errors: Vec<(String, String)> = errors
                    .into_iter()
                    .map(|(words, under)| (words, under.unwrap_or_default()))
                    .collect();
                let mut fields = vec!["stopped", &left];
                fields.extend(
                    errors
                        .iter()
                        .flat_map(|(words, under)| [words.as_str(), under]),
                );
                drop(put(&mut sock, &fields));
                unsafe { libc::_exit(0) }
            }
        }
        crate::fork::flush(py);
    }
    // purba ended. The guard sends SIGTERM now, which raises nothing in this stop.
    if let Some(owned) = owned.take() {
        drop(owned.stop(py, &undoing));
    }
    finish(py);
    unsafe { libc::_exit(0) }
}

/// Runs what `atexit` holds, then kills each process that the stock left. Gives
/// their names.
fn finish(py: Python<'_>) -> String {
    forked::call_atexit(py, "_run_exitfuncs");
    crate::fork::flush(py);
    let mut left = descendants(pid());
    // A process that `stop` asked to end can still be on its way.
    for _ in 0..20 {
        if left.is_empty() {
            return String::new();
        }
        std::thread::sleep(Duration::from_millis(10));
        left = descendants(pid());
    }
    let names: Vec<String> = left.iter().map(|(_, name)| name.clone()).collect();
    for (pid, _) in left {
        unsafe { libc::kill(pid, libc::SIGKILL) };
    }
    names.join(", ")
}

/// The key of each stock that the case took, once.
pub fn took() -> Vec<String> {
    std::mem::take(&mut run().current)
}
