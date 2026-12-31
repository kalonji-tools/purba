//! PROTOTYPE of #1967, throwaway: one file with no name holds what the processes of
//! a module write. purba opens it before it forks the zygote, so each process that
//! the zygote forks writes to it too. purba empties it after each case.
//!
//! The page of the run says whether `CPython` itself wrote in it. An audit hook sees
//! a debugger start, and gives the case the terminal.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::fs::{FileExt, OpenOptionsExt};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};

use pyo3::types::{PyAnyMethods, PyDict, PyTuple};
use pyo3::{Bound, PyAny, PyResult, Python, pyfunction, wrap_pyfunction};

use crate::process::{flush, pid, pids};

/// What the processes of one module write.
pub struct Held(File);

/// The text of a case or of a load, which reads from its start.
pub struct Wrote {
    file: File,
    at: u64,
    /// Whether `CPython` itself wrote a warning or an ignored exception in it.
    pub by_cpython: bool,
}

impl Read for Wrote {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let length = self.file.read_at(into, self.at)?;
        self.at += length as u64;
        Ok(length)
    }
}

/// The file that a second interrupt writes out, or -1. The signal handler reads it.
static AT_THE_END: AtomicI32 = AtomicI32::new(-1);

impl Held {
    /// A file that each write goes to the end of, and that has no name.
    pub fn open() -> io::Result<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = format!(
            "purba-wrote-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let mut refused = io::Error::from(io::ErrorKind::NotFound);
        for folder in crate::worker::directory::folders() {
            let path = folder.join(&name);
            let file = OpenOptions::new()
                .read(true)
                .append(true)
                .create_new(true)
                .mode(0o600)
                .open(&path);
            match file.and_then(|file| std::fs::remove_file(path).map(|()| file)) {
                Ok(file) => return Ok(Self(file)),
                Err(error) => refused = error,
            }
        }
        Err(refused)
    }

    /// A load or a case starts to write now.
    pub fn starts(&self) {
        pids().spoke.store(false, Ordering::SeqCst);
        AT_THE_END.store(self.0.as_raw_fd(), Ordering::SeqCst);
    }

    /// The text since the last [`Held::empty`], or `None` where there is none.
    pub fn text(&self) -> Option<Wrote> {
        AT_THE_END.store(-1, Ordering::SeqCst);
        let wrote = self.0.metadata().is_ok_and(|file| file.len() > 0);
        wrote
            .then(|| self.0.try_clone().ok())
            .flatten()
            .map(|file| Wrote {
                file,
                at: 0,
                by_cpython: pids().spoke.load(Ordering::SeqCst),
            })
    }

    pub fn empty(&self) {
        drop(self.0.set_len(0));
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let own = self.0.as_raw_fd();
        let _ = AT_THE_END.compare_exchange(own, -1, Ordering::SeqCst, Ordering::SeqCst);
    }
}

/// The milliseconds that a blocked stdout may hold a second interrupt.
const LIMIT: i64 = 1_000;

/// Writes the held text to stdout, by calls that a signal handler may make.
pub fn dump() {
    let fd = AT_THE_END.swap(-1, Ordering::SeqCst);
    if fd < 0 {
        return;
    }
    let now = || {
        // SAFETY: `clock_gettime` writes only to `time`.
        unsafe {
            let mut time = std::mem::zeroed::<libc::timespec>();
            libc::clock_gettime(libc::CLOCK_MONOTONIC, &raw mut time);
            time.tv_sec * 1_000 + time.tv_nsec / 1_000_000
        }
    };
    let ends = now() + LIMIT;
    // `poll` promises that a pipe takes `PIPE_BUF` bytes, which macOS sets to 512.
    let write = |bytes: &[u8]| {
        for part in bytes.chunks(512) {
            let mut out = libc::pollfd {
                fd: libc::STDOUT_FILENO,
                events: libc::POLLOUT,
                revents: 0,
            };
            // The end of a child that purba killed interrupts a wait.
            let ready = loop {
                let left = libc::c_int::try_from((ends - now()).max(0)).unwrap_or(0);
                // SAFETY: `poll` writes only to `out`.
                match unsafe { libc::poll(&raw mut out, 1, left) } {
                    -1 if left > 0 => {}
                    ready => break ready == 1,
                }
            };
            // SAFETY: `write` reads only `part`.
            let wrote = ready
                && unsafe {
                    libc::write(libc::STDOUT_FILENO, part.as_ptr().cast(), part.len()) > 0
                };
            if !wrote {
                return false;
            }
        }
        true
    };
    let mut buffer = [0_u8; 4096];
    let (mut offset, mut last) = (0, b'\n');
    loop {
        // SAFETY: `pread` writes at most the length of `buffer` into it.
        let read = unsafe { libc::pread(fd, buffer.as_mut_ptr().cast(), buffer.len(), offset) };
        let Ok(length @ 1..) = usize::try_from(read) else {
            break;
        };
        offset += read as libc::off_t;
        last = buffer[length - 1];
        if !write(&buffer[..length]) {
            return;
        }
    }
    if last != b'\n' {
        write(b"\n");
    }
}

// The side of the zygote and of its children.

/// Whether purba's stdin was a terminal as it forked the zygote.
static TERMINAL: AtomicBool = AtomicBool::new(false);

/// The pid of the zygote that this process is or comes from.
static ZYGOTE: AtomicI32 = AtomicI32::new(0);

/// The held file, while a debugger has the terminal in its place, or -1.
static ASIDE: AtomicI32 = AtomicI32::new(-1);

/// Whether this process reads again what the case read, so nothing shows its text.
static AGAIN: AtomicBool = AtomicBool::new(false);

fn point(file: RawFd, targets: &[RawFd]) {
    for &target in targets {
        // SAFETY: both descriptors are open, and `dup2` only points `target` at `file`.
        unsafe { libc::dup2(file, target) };
    }
}

/// In a new zygote, before anything of the module runs: gives it an empty stdin, and
/// points its stdout and its stderr at `held`.
pub fn start(py: Python<'_>, held: &Held) {
    // SAFETY: `isatty` only reads.
    let terminal = unsafe { libc::isatty(libc::STDIN_FILENO) } == 1;
    TERMINAL.store(terminal, Ordering::SeqCst);
    ZYGOTE.store(pid(), Ordering::SeqCst);
    if let Ok(null) = File::open("/dev/null") {
        point(null.as_raw_fd(), &[libc::STDIN_FILENO]);
    }
    point(
        held.0.as_raw_fd(),
        &[libc::STDOUT_FILENO, libc::STDERR_FILENO],
    );
    // Python picked how it buffers stdout as purba started, so set it for the order.
    let lines = PyDict::new(py);
    drop(lines.set_item("line_buffering", true).and_then(|()| {
        py.import("sys")?
            .getattr("stdout")?
            .call_method("reconfigure", (), Some(&lines))
    }));
    drop(py.import("sys").and_then(|sys| {
        sys.getattr("addaudithook")?
            .call1((wrap_pyfunction!(audit, py)?,))
    }));
}

/// In a replay and in a reader: nothing shows what it writes, and no debugger stops.
pub fn again(py: Python<'_>) {
    AGAIN.store(true, Ordering::SeqCst);
    if let Ok(null) = File::options().read(true).write(true).open("/dev/null") {
        let own = null.as_raw_fd();
        point(
            own,
            &[libc::STDIN_FILENO, libc::STDOUT_FILENO, libc::STDERR_FILENO],
        );
    }
    drop(kept_pdb(py, |_, kept| {
        if kept
            .getattr("stdin")?
            .is(&py.import("sys")?.getattr("stdin")?)
        {
            kept.setattr("set_trace", wrap_pyfunction!(skip, py)?)?;
        }
        Ok(())
    }));
}

/// Hands `takes` the class `Pdb` and the `Pdb` that `pdb.set_trace` starts again with
/// no event, from 3.13 on:
/// <https://github.com/python/cpython/blob/v3.14.0/Lib/pdb.py#L2694>
fn kept_pdb(
    py: Python<'_>,
    takes: impl FnOnce(&Bound<'_, PyAny>, &Bound<'_, PyAny>) -> PyResult<()>,
) -> PyResult<()> {
    let modules = py.import("sys")?.getattr("modules")?;
    let Ok(pdb) = modules.get_item("pdb") else {
        return Ok(());
    };
    let class = pdb.getattr("Pdb")?;
    let kept = class.getattr("_last_pdb_instance")?;
    if kept.is_none() {
        return Ok(());
    }
    takes(&class, &kept)
}

/// Called just before `CPython` writes a warning or an ignored exception.
pub fn spoke() {
    if !AGAIN.load(Ordering::SeqCst) {
        pids().spoke.store(true, Ordering::SeqCst);
    }
}

/// After the load in a zygote: takes back the terminal that a debugger had in it.
pub fn take_back(py: Python<'_>) {
    // A test's process that loads the module again is the case's, so it keeps it.
    if ZYGOTE.load(Ordering::SeqCst) != pid() {
        return;
    }
    let aside = ASIDE.swap(-1, Ordering::SeqCst);
    if aside < 0 {
        return;
    }
    flush(py);
    if let Ok(null) = File::open("/dev/null") {
        point(null.as_raw_fd(), &[libc::STDIN_FILENO]);
    }
    point(aside, &[libc::STDOUT_FILENO, libc::STDERR_FILENO]);
    // SAFETY: only `ASIDE` held the descriptor.
    unsafe { libc::close(aside) };
    // Else no event comes as a test starts it again.
    drop(kept_pdb(py, |class, _| {
        class.setattr("_last_pdb_instance", py.None())
    }));
}

/// In a test's process that loaded the module again: the first load wrote this once.
pub fn forget_load(py: Python<'_>) {
    if AGAIN.load(Ordering::SeqCst) {
        return;
    }
    flush(py);
    pids().spoke.store(false, Ordering::SeqCst);
    // SAFETY: a terminal in place of the held file refuses it.
    unsafe { libc::ftruncate(libc::STDOUT_FILENO, 0) };
}

/// Puts the terminal on the descriptors 0, 1 and 2, and shows there what the case
/// wrote so far. Does nothing where purba's stdin was no terminal.
fn give_back(py: Python<'_>) {
    if AGAIN.load(Ordering::SeqCst)
        || !TERMINAL.load(Ordering::SeqCst)
        || ASIDE.load(Ordering::SeqCst) >= 0
    {
        return;
    }
    let Ok(mut terminal) = OpenOptions::new().read(true).write(true).open("/dev/tty") else {
        return;
    };
    flush(py);
    // SAFETY: `fcntl` copies descriptor 1 to a free number.
    let held = unsafe { libc::fcntl(libc::STDOUT_FILENO, libc::F_DUPFD_CLOEXEC, 3) };
    let (mut chunk, mut at) = ([0_u8; 4096], 0);
    loop {
        // SAFETY: `pread` writes at most the length of `chunk` into it.
        let read = unsafe { libc::pread(held, chunk.as_mut_ptr().cast(), chunk.len(), at) };
        let Ok(length @ 1..) = usize::try_from(read) else {
            break;
        };
        at += read as libc::off_t;
        drop(terminal.write_all(&chunk[..length]));
    }
    // SAFETY: `held` is the held file, which purba empties after the case too.
    unsafe { libc::ftruncate(held, 0) };
    ASIDE.store(held, Ordering::SeqCst);
    let own = terminal.as_raw_fd();
    point(
        own,
        &[libc::STDIN_FILENO, libc::STDOUT_FILENO, libc::STDERR_FILENO],
    );
}

/// Sees `breakpoint()` and each `pdb.Pdb` that reads the stdin of the process:
/// <https://github.com/python/cpython/blob/v3.12.0/Lib/pdb.py#L235>
/// The wheel holds only the stable ABI, which leaves out `PySys_AddAuditHook`.
#[pyfunction]
fn audit(event: &str, args: &Bound<'_, PyAny>) {
    if event == "pdb.Pdb" {
        drop(starts_pdb(args.py()));
    } else if event == "builtins.breakpoint" {
        drop(starts_hook(args));
    }
}

/// `args` holds `sys.breakpointhook`. Python's own hook starts a `Pdb`, which gives an
/// event too, unless `PYTHONBREAKPOINT` names another debugger or is `0`.
fn starts_hook(args: &Bound<'_, PyAny>) -> PyResult<()> {
    let py = args.py();
    let own = py.import("sys")?.getattr("__breakpointhook__")?;
    let named = std::env::var_os("PYTHONBREAKPOINT").unwrap_or_default();
    if !args.get_item(0)?.is(&own) || !(named.is_empty() || named == "0") {
        give_back(py);
    }
    Ok(())
}

/// `Pdb.__init__` runs, and `doctest` for one gives it a stdout of its own.
fn starts_pdb(py: Python<'_>) -> PyResult<()> {
    let Some(frame) = crate::watch::running(py) else {
        return Ok(());
    };
    let locals = frame.getattr("f_locals")?;
    if !locals.get_item("stdin")?.is_none() || !locals.get_item("stdout")?.is_none() {
        return Ok(());
    }
    if AGAIN.load(Ordering::SeqCst) {
        return locals
            .get_item("self")?
            .setattr("set_trace", wrap_pyfunction!(skip, py)?);
    }
    give_back(py);
    Ok(())
}

/// Takes the place of `set_trace` of a `Pdb` in a process that reads again.
#[pyfunction]
#[pyo3(signature = (*_args, **_kwargs))]
const fn skip(_args: &Bound<'_, PyTuple>, _kwargs: Option<&Bound<'_, PyDict>>) {}
