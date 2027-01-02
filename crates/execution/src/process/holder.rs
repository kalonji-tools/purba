//! The holders of a run: the processes that load the libraries at the top of its modules, and
//! that fork the zygotes of those modules.
//!
//! purba asks a holder on a socket for a further holder or for a zygote, and sends the
//! descriptors that the new process keeps. The holder is the parent of that process, so it says
//! there how the process ended.
//!
//! `docs/decisions/a-holder-loads-the-libraries-at-the-top-of-a-module.md`

use std::collections::{BTreeSet, HashSet};
use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::iter;
use std::mem::{self, ManuallyDrop};
use std::os::fd::{AsRawFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use purba_assertion::Place;
use pyo3::types::{PyAnyMethods, PySlice};
use pyo3::{PyResult, Python};

use super::guard::page;
use super::{
    Child, Forked, Held, Role, Timed, Wrote, clock, exists, flush, followed, fork, forks_for, held,
    pid, signal, stopped, wait_then, wake,
};
use crate::frame::Message;
use crate::worker::{self, Seats, directory};
use crate::{Module, Purba, interrupt, limit, watch};

/// purba's end of the socket to a holder. The holder ends once purba closes it.
pub struct Socket(File);

/// Each [`Socket`] that purba holds.
static SOCKETS: Mutex<Vec<RawFd>> = Mutex::new(Vec::new());

/// The socket of this process to purba when this is a holder, or -1.
static OWN: AtomicI32 = AtomicI32::new(-1);

/// Closes each socket that a fork gave this process. Else no holder sees that purba ended, and
/// purba does not see that a holder did.
pub fn leave() {
    let sockets = mem::take(&mut *SOCKETS.lock().unwrap_or_else(PoisonError::into_inner));
    let own = OWN.swap(-1, Ordering::SeqCst);
    for socket in sockets.into_iter().chain([own]).filter(|&fd| fd >= 0) {
        // SAFETY: `socket` is open, and no process that purba forked returns to its owner.
        unsafe { libc::close(socket) };
    }
}

impl Socket {
    /// A new socket, and the end of it that the holder takes.
    fn pair() -> io::Result<(Arc<Self>, OwnedFd)> {
        let (near, far) = UnixStream::pair()?;
        let near = File::from(OwnedFd::from(near));
        SOCKETS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(near.as_raw_fd());
        Ok((Arc::new(Self(near)), far.into()))
    }

    /// Whether a message waits here, or `None` once the holder ended.
    fn waits(&self) -> Option<bool> {
        let mut byte = 0_u8;
        let flags = libc::MSG_PEEK | libc::MSG_DONTWAIT;
        // SAFETY: `recv` writes at most one byte into `byte`.
        match unsafe { libc::recv(self.0.as_raw_fd(), (&raw mut byte).cast(), 1, flags) } {
            1.. => Some(true),
            0 => None,
            _ => {
                let error = io::Error::last_os_error().kind();
                matches!(error, ErrorKind::WouldBlock | ErrorKind::Interrupted).then_some(false)
            }
        }
    }

    /// The socket, while the holder runs.
    pub fn open(&self) -> Option<&File> {
        self.waits().map(|_| &self.0)
    }

    /// The wait status of the process `pid` that the holder forked, once it ended.
    pub fn reaped(&self, pid: libc::pid_t) -> Option<libc::c_int> {
        while let Some(waits) = self.waits() {
            if !waits {
                return None;
            }
            match Message::read(&mut &self.0) {
                Ok(Some(Ok(Message::Reaped(of, status)))) if of == pid => return Some(status),
                // The holder can also say that a holder which it forked ended.
                _ => {}
            }
        }
        // The holder ended first. On Linux, purba then adopts the process, a moment later. Else
        // no process says how this one ended. Before purba adopts it, a wait fails for a process
        // that still runs, so the pid leaves the page only after the reap.
        let waited = wait_then(pid, libc::WNOHANG, |_| ());
        let status = waited.unwrap_or_else(|_| (!exists(pid)).then_some(0));
        if status.is_some() {
            page().takes_off(pid);
        }
        status
    }

    /// Asks the holder for a process that keeps `fds`.
    ///
    /// # Errors
    ///
    /// The operating system refused the fork, or the holder ended.
    fn asks(self: &Arc<Self>, ask: &Message, fds: &[RawFd]) -> io::Result<Child> {
        ask.write(&mut &self.0)?;
        for &fd in fds {
            give(&self.0, fd)?;
        }
        loop {
            match Message::read(&mut &self.0)? {
                Some(Ok(Message::Forks(forked))) => {
                    return Ok(Child {
                        pid: forked.map_err(io::Error::from_raw_os_error)?,
                        replaced: None,
                        holder: Some(Arc::clone(self)),
                        #[cfg(test)]
                        stand_in: None,
                    });
                }
                // The holder can also say that a holder which it forked ended.
                Some(_) => {}
                None => return Err(ErrorKind::BrokenPipe.into()),
            }
        }
    }
}

impl Drop for Socket {
    fn drop(&mut self) {
        let mut sockets = SOCKETS.lock().unwrap_or_else(PoisonError::into_inner);
        sockets.retain(|&socket| socket != self.0.as_raw_fd());
    }
}

/// The libraries that a module shares, or that a holder holds, in the order of their import.
/// Only modules of one base folder share, since a library can look for a file there.
#[derive(Clone)]
struct List {
    place: Place,
    libraries: Vec<String>,
}

impl List {
    /// How many libraries this one and `other` both start with.
    fn shares(&self, other: &Self) -> usize {
        if self.place.base != other.place.base {
            return 0;
        }
        let pairs = self.libraries.iter().zip(&other.libraries);
        pairs.take_while(|(one, other)| one == other).count()
    }

    /// Whether a holder of this list serves a module that shares `other`.
    fn starts(&self, other: &Self) -> bool {
        self.shares(other) == self.libraries.len()
    }

    /// Cuts the list above the first library that `ends` it.
    fn cut(&mut self, ends: impl Fn(&String) -> bool) {
        let end = self.libraries.iter().position(ends);
        self.libraries.truncate(end.unwrap_or(self.libraries.len()));
    }
}

/// A holder that runs, seen from purba.
struct Up {
    list: List,
    socket: Arc<Socket>,
    child: Child,
}

/// The holders of a run, seen from purba.
pub struct Holders<'m> {
    modules: &'m [Module],
    /// What each of `modules` shares, until the first library that no holder can share.
    lists: Vec<List>,
    /// Each holder, after the one that forked it.
    up: Vec<Up>,
    /// The file that each holder writes to. One holder loads at a time.
    text: Option<Held>,
    /// What Python showed as holders compiled their libraries, for the next load.
    compiled: String,
}

impl<'m> Holders<'m> {
    /// Reads what each of `modules` shares, before the first load.
    ///
    /// # Panics
    ///
    /// Python could not read the name of a folder.
    pub fn new(purba: &Purba<'_>, modules: &'m [Module]) -> Self {
        Self {
            modules,
            lists: lists(purba, modules).expect("Python reads the name of each folder"),
            up: Vec::new(),
            text: None,
            compiled: String::new(),
        }
    }

    pub const fn module(&self, place: usize) -> &'m Module {
        &self.modules[place]
    }

    /// Ends each holder that no module from `place` on needs. Then makes the one of the module
    /// at `place`, and each one above it that a later module shares. A process that purba forks
    /// calls `leaves`, which lets go of each shared stock. Says whether a library loaded.
    pub fn ready(&mut self, purba: &Purba<'_>, place: usize, leaves: impl Fn()) -> bool {
        let needs = &self.lists[place..];
        let (up, past) = mem::take(&mut self.up).into_iter().partition(|up| {
            up.socket.open().is_some() && needs.iter().any(|list| up.list.starts(list))
        });
        self.up = up;
        end(past);
        let mut loaded = false;
        while !interrupt::kept(purba.py)
            && let Some(wanted) = self.missing(place)
        {
            loaded = true;
            self.make(purba, wanted, &leaves);
        }
        loaded
    }

    /// The shortest list that the module at `place` needs a holder of, and that none holds.
    fn missing(&self, place: usize) -> Option<List> {
        let own = &self.lists[place];
        let shared = self.lists[place..].iter().map(|later| own.shares(later));
        let lengths: BTreeSet<usize> = shared.filter(|&length| length > 0).collect();
        let held = |&length: &usize| {
            let holds = |up: &Up| up.list.libraries.len() == length && up.list.starts(own);
            self.up.iter().any(holds)
        };
        let length = lengths.into_iter().find(|length| !held(length))?;
        Some(List {
            place: own.place.clone(),
            libraries: own.libraries[..length].to_vec(),
        })
    }

    /// The holder that holds the most of `list`.
    fn nearest(&self, list: &List) -> Option<&Up> {
        let serves = |up: &&Up| up.list.starts(list) && up.socket.open().is_some();
        let each = self.up.iter().filter(serves);
        each.max_by_key(|up| up.list.libraries.len())
    }

    /// Makes the holder of `wanted`. When it refuses a library, each list of that base folder
    /// ends above the library from then on.
    fn make(&mut self, purba: &Purba<'_>, wanted: List, leaves: &impl Fn()) {
        let held = self.nearest(&wanted);
        let held = held.map_or(0, |up| up.list.libraries.len());
        let text = self.text();
        let forked = text.and_then(|text| self.forked(purba, &wanted, held, text, leaves));
        let up = forked.map_err(|_| 0).and_then(|(socket, child)| {
            loads(&socket, &child, &mut self.compiled)?;
            Ok((socket, child))
        });
        match up {
            Ok((socket, child)) => self.up.push(Up {
                list: wanted,
                socket,
                child,
            }),
            Err(at) => {
                let refused = &wanted.libraries[held + at];
                let base = &wanted.place.base;
                let lists = self.lists.iter_mut();
                for list in lists.filter(|list| list.place.base == *base) {
                    list.cut(|library| library == refused);
                }
            }
        }
    }

    /// The file that the next holder writes to. A library that ended its holder can have left
    /// text there.
    fn text(&mut self) -> io::Result<Held> {
        if let Some(text) = &self.text {
            text.empty();
            return Ok(text.clone());
        }
        let text = directory::made_in_first("file", |folder| Held::open(folder, 0));
        let text = text.map_err(io::Error::other)?;
        Ok(self.text.insert(text).clone())
    }

    /// Forks a holder of `wanted` from the one that holds the first `held` libraries of it, or
    /// from purba, whose child then writes to `text`. Gives its socket.
    fn forked(
        &self,
        purba: &Purba<'_>,
        wanted: &List,
        held: usize,
        text: Held,
        leaves: &impl Fn(),
    ) -> io::Result<(Arc<Socket>, Child)> {
        let libraries = wanted.libraries[held..].to_vec();
        let (socket, far) = Socket::pair()?;
        if let Some(up) = self.nearest(wanted) {
            let child = up
                .socket
                .asks(&Message::Hold(libraries), &[far.as_raw_fd()])?;
            return Ok((socket, child));
        }
        match fork(purba.py, Role::Holder, || {})? {
            Forked::Child => {
                leaves();
                held::write_to(purba.py, text);
                worker::forget_purba(purba.py);
                drop(catch_unwind(AssertUnwindSafe(|| {
                    self.live(purba, &wanted.place, libraries, far)
                })));
                worker::exit(125)
            }
            Forked::Parent(child) => Ok((socket, child)),
        }
    }

    /// Adds what Python showed as holders compiled their libraries to `held`, which the next
    /// load writes to. Python compiles a file once, so that load does not show it again.
    pub fn show(&mut self, held: &Held) {
        if !self.compiled.is_empty() {
            held.shows(mem::take(&mut self.compiled).as_bytes());
        }
    }

    /// What the holders wrote for the module whose load an interrupt stopped.
    pub fn stopped(&mut self) -> Option<Wrote> {
        let held = self.text.as_ref()?;
        let mut wrote = mem::take(&mut self.compiled).into_bytes();
        if let Some(mut text) = held.text() {
            drop(text.read_to_end(&mut wrote));
        }
        held.empty();
        held.shows(&wrote);
        held.text()
    }

    /// Asks the holder of the module at `place` for its zygote, which keeps `tests` and `seats`.
    /// Gives nothing when the module has no holder.
    pub fn zygote(
        &self,
        place: usize,
        load: bool,
        tests: &OwnedFd,
        seats: &Seats,
    ) -> Option<io::Result<Child>> {
        let up = self.nearest(&self.lists[place])?;
        let each = seats.frames.iter().zip(&seats.held);
        let each = each.flat_map(|(frames, held)| [frames.as_raw_fd(), held.as_raw_fd()]);
        let fds: Vec<RawFd> = iter::once(tests.as_raw_fd()).chain(each).collect();
        let ask = Message::Zygote {
            module: place,
            load,
            seats: seats.frames.len(),
        };
        Some(up.socket.asks(&ask, &fds))
    }
}

impl Drop for Holders<'_> {
    fn drop(&mut self) {
        end(mem::take(&mut self.up));
    }
}

/// Ends each of `ups`. Each socket closes first, since a holder waits for those that it forked.
fn end(ups: Vec<Up>) {
    let each = ups.into_iter().map(|up| up.child);
    let of_purba: Vec<Child> = each.filter(|child| child.holder.is_none()).collect();
    for child in of_purba {
        child.wait();
    }
}

/// What each of `modules` shares.
fn lists(purba: &Purba<'_>, modules: &[Module]) -> PyResult<Vec<List>> {
    let py = purba.py;
    let standard: HashSet<String> = py
        .import("sys")?
        .getattr("stdlib_module_names")?
        .extract()?;
    let left_out = |name: &str| {
        let package = name.split('.').next().unwrap_or_default();
        package == "purba" || standard.contains(package)
    };
    let debugged = followed(py) || purba_kit::prompts(py);
    let mut lists = Vec::new();
    for module in modules {
        let place = Place::of(py, &module.path.at(&purba.folders.root))?;
        // Python loads the package around a module before the first import of the module.
        let package = Some(&place.package).filter(|package| !package.is_empty());
        let top = module.top.iter().filter(|name| !left_out(name));
        let libraries = package.into_iter().chain(top).filter(|_| !debugged);
        lists.push(List {
            libraries: libraries.cloned().collect(),
            place,
        });
    }
    let names: HashSet<String> = lists.iter().map(|list| list.place.name.clone()).collect();
    for list in &mut lists {
        list.cut(|library| names.contains(library));
    }
    Ok(lists)
}

/// Waits until the holder `child` loaded each library that purba asked it for, and adds what
/// Python showed meanwhile to `compiled`. A holder that refuses a library ends, and this gives
/// the place of that library.
fn loads(socket: &Socket, child: &Child, compiled: &mut String) -> Result<(), usize> {
    let mut at = 0;
    let mut ended = None;
    let mut open = true;
    let refused = loop {
        ended = ended.or_else(|| child.ended());
        let look = if ended.is_some() { 0 } else { child.look() };
        let Ok(wake) = wake() else { break at };
        let holder = child.holder().filter(|_| ended.is_none());
        let sent = wake.wait([open.then_some(&socket.0), holder], look);
        if sent.contains(&0) {
            match Message::read(&mut &socket.0) {
                Ok(Some(Ok(Message::Loads(next)))) => at = next,
                Ok(Some(Ok(Message::Compiled(text)))) => compiled.push_str(&text),
                Ok(Some(Ok(Message::Holds))) => return Ok(()),
                Ok(Some(_)) => {}
                Ok(None) | Err(_) => open = false,
            }
        } else if ended.is_some() {
            break at;
        }
    };
    // No later load or end may take what the limit did to the holder for its own.
    drop((limit::taken(Timed::Load, 0), limit::taken(Timed::End, 0)));
    // A mask can keep an interrupt that reached the holder from reaching purba.
    interrupt::adopt(stopped());
    Err(refused)
}

// The side of the holder.

/// The socket of this holder to purba.
fn own() -> ManuallyDrop<File> {
    // SAFETY: a holder holds its socket in `OWN` until it ends, and this closes nothing.
    ManuallyDrop::new(unsafe { File::from_raw_fd(OWN.load(Ordering::SeqCst)) })
}

/// Tells purba `message`. purba closes the socket only once it needs the holder no more.
fn say(message: &Message) {
    drop(message.write(&mut *own()));
}

impl Holders<'_> {
    /// Lives as a holder: loads `libraries` for modules of the base folder of `place`, says so on
    /// `socket`, and forks what purba asks for there, until purba closes it.
    fn live(
        &self,
        purba: &Purba<'_>,
        place: &Place,
        mut libraries: Vec<String>,
        socket: OwnedFd,
    ) -> ! {
        OWN.store(socket.into_raw_fd(), Ordering::SeqCst);
        drop(watch::holds(purba.py));
        loop {
            for (at, library) in libraries.iter().enumerate() {
                say(&Message::Loads(at));
                if !self.loads(purba, place, library) {
                    worker::end(purba.py, purba.limit);
                }
            }
            watch::mark(false);
            page().takes_off(pid());
            say(&Message::Holds);
            libraries = self.serves(purba);
        }
    }

    /// Loads `library`, and says whether each module can share it.
    fn loads(&self, purba: &Purba<'_>, place: &Place, library: &str) -> bool {
        let py = purba.py;
        let holder = pid();
        let folders = &purba.folders.pythonpath;
        let import = || -> PyResult<bool> {
            // Python can keep a descriptor of `/dev/urandom` as it imports `random`, so this
            // comes before the watch lists what the holder holds.
            worker::seed_library(py, purba.seed, library)?;
            limit::start(py, Timed::Load, purba.limit);
            place.put(py, folders)?;
            let names = self.lists.iter().map(|list| list.place.name.as_str());
            let shared = watch::import(py, names, || py.import(library).map(drop))?;
            let put = isize::try_from(folders.len() + 1)?;
            let path = py.import("sys")?.getattr("path")?;
            path.del_item(PySlice::new(py, 0, put, 1))?;
            Ok(shared)
        };
        let shared = import().unwrap_or(false);
        if pid() != holder {
            worker::exit(0);
        }
        limit::end();
        // The guard can ask as the import ends, and the signal then comes late. Each process
        // that this one forks would take that ask for its own.
        let past = limit::asked() || clock(Timed::Load, 0).asked(holder);
        flush(py);
        // purba then shows the text as it is.
        if interrupt::kept_signal() {
            return false;
        }
        let mut wrote = Vec::new();
        held::with_held(|held| {
            if let Some(mut text) = held.text() {
                drop(text.read_to_end(&mut wrote));
            }
            held.empty();
        });
        let (compiled, speaks) = compiled(&String::from_utf8_lossy(&wrote));
        let shared = shared && !past && !speaks;
        // The load of the module compiles a refused library again when Python wrote no bytecode.
        if !compiled.is_empty() && (shared || !no_bytecode(py)) {
            say(&Message::Compiled(compiled));
        }
        shared
    }

    /// Forks what purba asks for, and ends the holder once purba asks for nothing further. In
    /// each further holder, this gives the libraries that it loads.
    fn serves(&self, purba: &Purba<'_>) -> Vec<String> {
        let Ok(wake) = wake() else { worker::exit(0) };
        let mut children: Vec<Child> = Vec::new();
        loop {
            children.retain(|child| {
                let ended = child.ended();
                if let Some(status) = ended {
                    say(&Message::Reaped(child.pid(), status));
                }
                ended.is_none()
            });
            let signum = interrupt::first();
            if signum != 0 {
                // A holder that waits is not on the page, so it tells the run in purba's name.
                let page = page();
                page.reached(page.purba.load(Ordering::SeqCst), signum, |pid, signum| {
                    signal(pid, signum);
                });
            }
            if wake.wait([Some(&*own())], -1).is_empty() {
                continue;
            }
            let Ok(Some(Ok(ask))) = Message::read(&mut *own()) else {
                for child in children {
                    child.wait();
                }
                worker::exit(0)
            };
            let (role, count) = match &ask {
                Message::Hold(_) => (Role::Holder, 1),
                Message::Zygote { seats, .. } => (Role::Zygote, 1 + 2 * seats),
                _ => continue,
            };
            let fds: io::Result<Vec<OwnedFd>> = (0..count).map(|_| take(&own())).collect();
            let forked = fds.and_then(|fds| Ok((fork(purba.py, role, || {})?, fds)));
            let forks = match forked {
                Ok((Forked::Child, fds)) => {
                    let mut fds = fds.into_iter();
                    let first = fds.next().expect("purba sends a descriptor with each ask");
                    match ask {
                        Message::Zygote { module, load, .. } => {
                            let seats = seats(fds);
                            forks_for(0, &seats.held[0]);
                            worker::zygote(purba, &self.modules[module], load, first, seats)
                        }
                        Message::Hold(libraries) => {
                            OWN.store(first.into_raw_fd(), Ordering::SeqCst);
                            return libraries;
                        }
                        _ => worker::exit(125),
                    }
                }
                Ok((Forked::Parent(child), _)) => {
                    let pid = child.pid();
                    children.push(child);
                    Ok(pid)
                }
                Err(error) => Err(error.raw_os_error().unwrap_or(libc::EIO)),
            };
            say(&Message::Forks(forks));
        }
    }
}

/// Whether Python writes no bytecode.
fn no_bytecode(py: Python<'_>) -> bool {
    let sys = py.import("sys");
    let off = sys.and_then(|sys| sys.getattr("dont_write_bytecode")?.is_truthy());
    off.unwrap_or(false)
}

/// The seats of a zygote, from `fds`: the pipe of the frames of each one, and its held file.
fn seats(mut fds: impl Iterator<Item = OwnedFd>) -> Seats {
    let (mut frames, mut held) = (Vec::new(), Vec::new());
    while let (Some(pipe), Some(file)) = (fds.next(), fds.next()) {
        held.push(Held::of(File::from(file), frames.len()));
        frames.push(File::from(pipe));
    }
    Seats { frames, held }
}

/// What Python showed in `text` as it compiled a file, and whether `text` holds anything else.
fn compiled(text: &str) -> (String, bool) {
    let (mut shown, mut speaks, mut warns) = (String::new(), false, false);
    for line in text.lines() {
        // The line of the source comes below the warning.
        warns = line.contains(": SyntaxWarning: ") || warns && line.starts_with("  ");
        if warns {
            shown.push_str(line);
            shown.push('\n');
        } else {
            speaks = true;
        }
    }
    (shown, speaks)
}

/// Sends `fd` on `socket`, beside one byte.
fn give(socket: &File, fd: RawFd) -> io::Result<()> {
    with_room(|message| {
        // SAFETY: `message` has room for the header and for one descriptor, as `with_room` says.
        unsafe {
            let head = libc::CMSG_FIRSTHDR(message);
            (*head).cmsg_level = libc::SOL_SOCKET;
            (*head).cmsg_type = libc::SCM_RIGHTS;
            (*head).cmsg_len = libc::CMSG_LEN(FD) as _;
            libc::CMSG_DATA(head).cast::<RawFd>().write_unaligned(fd);
        }
        // SAFETY: each pointer of `message` is live.
        again(|| unsafe { libc::sendmsg(socket.as_raw_fd(), message, 0) })
    })
}

/// Takes the next descriptor that [`give`] sent on `socket`.
fn take(socket: &File) -> io::Result<OwnedFd> {
    with_room(|message| {
        // SAFETY: `recvmsg` writes only into the room of `message`.
        again(|| unsafe { libc::recvmsg(socket.as_raw_fd(), message, 0) })?;
        // SAFETY: a header of `SCM_RIGHTS` has a descriptor after it, which nothing else owns.
        unsafe {
            let head = libc::CMSG_FIRSTHDR(message);
            if head.is_null() || (*head).cmsg_type != libc::SCM_RIGHTS {
                return Err(ErrorKind::InvalidData.into());
            }
            let fd = libc::CMSG_DATA(head).cast::<RawFd>().read_unaligned();
            libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);
            Ok(OwnedFd::from_raw_fd(fd))
        }
    })
}

/// The size of a descriptor.
const FD: libc::c_uint = 4;

/// Runs `act` on a message of one byte, with room for one descriptor beside it.
fn with_room<R>(act: impl FnOnce(&mut libc::msghdr) -> io::Result<R>) -> io::Result<R> {
    let (mut byte, mut room) = (0_u8, [0_u64; 4]);
    let mut part = libc::iovec {
        iov_base: (&raw mut byte).cast(),
        iov_len: 1,
    };
    // SAFETY: a `msghdr` holds only numbers and pointers, so zeros make one.
    let mut message: libc::msghdr = unsafe { mem::zeroed() };
    message.msg_iov = &raw mut part;
    message.msg_iovlen = 1;
    message.msg_control = room.as_mut_ptr().cast();
    // SAFETY: `CMSG_SPACE` only counts.
    message.msg_controllen = unsafe { libc::CMSG_SPACE(FD) } as _;
    act(&mut message)
}

/// Calls `call` until no signal ends it. It sends or takes one byte.
fn again(mut call: impl FnMut() -> libc::ssize_t) -> io::Result<()> {
    loop {
        match call() {
            1.. => return Ok(()),
            0 => return Err(ErrorKind::UnexpectedEof.into()),
            _ => {
                let error = io::Error::last_os_error();
                if error.kind() != ErrorKind::Interrupted {
                    return Err(error);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write as _;
    use std::sync::atomic::AtomicBool;

    use super::*;

    /// The list of a module in the folder `base`, which imports `libraries`.
    fn list(base: &str, libraries: &str) -> List {
        List {
            place: Place {
                base: base.into(),
                package: String::new(),
                name: "test_one".to_owned(),
            },
            libraries: libraries.split(' ').map(str::to_owned).collect(),
        }
    }

    /// The libraries of each holder that purba makes for each module in turn, where no holder
    /// refuses one.
    fn made(lists: Vec<List>) -> Vec<Vec<String>> {
        let mut holders = Holders {
            modules: &[],
            lists,
            up: Vec::new(),
            text: None,
            compiled: String::new(),
        };
        let mut each = Vec::new();
        for place in 0..holders.lists.len() {
            let mut of_module = Vec::new();
            while let Some(wanted) = holders.missing(place) {
                of_module.push(wanted.libraries.join(" "));
                holders.up.push(Up {
                    list: wanted,
                    socket: Socket::pair().expect("the system gives a socket").0,
                    child: Child::stand_in(Arc::new(AtomicBool::new(true))),
                });
            }
            each.push(of_module);
        }
        each
    }

    #[test]
    fn a_module_gets_its_holder_and_one_for_each_start_that_a_later_module_shares() {
        let lists = ["a b c", "a d", "a b c", "b"].map(|libraries| list("tests", libraries));

        assert_eq!(
            made(lists.to_vec()),
            [vec!["a", "a b c"], vec!["a d"], vec![], vec!["b"]]
        );
    }

    #[test]
    fn modules_of_two_folders_share_no_holder() {
        let lists = vec![list("one", "a"), list("two", "a"), list("one", "a")];

        assert_eq!(made(lists), [vec!["a"], vec!["a"], vec![]]);
    }

    #[test]
    fn only_what_python_says_of_a_file_as_it_compiles_it_is_no_text_of_the_library() {
        let warning = "a.py:1: SyntaxWarning: invalid escape sequence\n  x = '\\d'\n";

        assert_eq!(compiled(""), (String::new(), false));
        assert_eq!(compiled(warning), (warning.to_owned(), false));
        assert_eq!(
            compiled(&format!("  hello\n{warning}bye\n")),
            (warning.to_owned(), true)
        );
    }

    #[test]
    fn a_descriptor_that_crosses_a_socket_reaches_the_same_file() {
        let (near, far) = Socket::pair().expect("the system gives a socket");
        let (read, mut write) = io::pipe().expect("the system gives a pipe");

        give(&near.0, read.as_raw_fd()).expect("the socket takes a descriptor");
        drop(read);
        let taken = take(&File::from(far)).expect("the socket gives the descriptor");
        write.write_all(b"asks").expect("the pipe takes a write");
        drop(write);

        let text = io::read_to_string(File::from(taken));
        assert_eq!(text.expect("the pipe reads"), "asks");
    }

    #[test]
    fn a_holder_says_how_each_of_its_processes_ended_and_purba_reads_the_one_it_waits_for() {
        let (near, far) = Socket::pair().expect("the system gives a socket");
        let mut far = File::from(far);

        assert_eq!(near.reaped(12), None, "12 still runs");
        for (pid, status) in [(11, 0), (12, 256)] {
            let ended = Message::Reaped(pid, status);
            ended.write(&mut far).expect("the socket takes a message");
        }

        assert_eq!(near.reaped(12), Some(256));
    }
}
