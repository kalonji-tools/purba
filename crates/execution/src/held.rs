//! PROTOTYPE (#1878, #1808), throwaway: holds what a case and a load write in a
//! file, gives a test an empty stdin, and gives a case at `breakpoint()` the
//! terminal, in turn, below a line that names the case.
//!
//! `PURBA_PROTO_SHOW=1` shows what each case wrote.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::SeqCst};
use std::sync::{Mutex, OnceLock};

use pyo3::types::{PyAnyMethods, PyDict, PyTuple};
use pyo3::{Bound, Py, PyAny, PyResult, Python, pyclass, pymethods};

struct Settings {
    shows: bool,
    folder: PathBuf,
    /// Whether purba's stdin is a terminal.
    terminal: bool,
    names: String,
}

/// Read once, in purba, so that no module's edit of the environment reaches it.
fn settings() -> &'static Settings {
    static SETTINGS: OnceLock<Settings> = OnceLock::new();
    let mut was: libc::termios = unsafe { std::mem::zeroed() };
    if TERMINAL.get().is_none() && unsafe { libc::tcgetattr(0, &mut was) } == 0 {
        let _ = TERMINAL.set(was);
    }
    SETTINGS.get_or_init(|| Settings {
        shows: std::env::var("PURBA_PROTO_SHOW").is_ok_and(|shows| shows == "1"),
        folder: std::env::temp_dir(),
        terminal: unsafe { libc::isatty(0) } == 1,
        names: std::env::var("PURBA_PROTO_NAMES")
            .unwrap_or_else(|_| "{} in the debugger".to_owned()),
    })
}

pub fn shows() -> bool {
    settings().shows
}

fn path(pid: libc::pid_t, what: &str) -> PathBuf {
    settings()
        .folder
        .join(format!("purba-proto-1808-{pid}-{what}"))
}

/// The case, the replay or the zygote whose file takes what this process
/// writes, or 0 when purba drops it.
static OWNER: AtomicI32 = AtomicI32::new(0);

/// Called by purba's hooks, just before CPython writes a text of its own.
pub fn spoke() {
    let owner = OWNER.load(SeqCst);
    if owner > 0 {
        drop(fresh(&path(owner, "spoke")));
    }
}

/// Whether CPython wrote a text of its own in the process `pid`. Forgets it.
pub fn take_spoke(pid: libc::pid_t) -> bool {
    std::fs::remove_file(path(pid, "spoke")).is_ok()
}

/// A new file that each write goes to the end of.
fn fresh(path: &PathBuf) -> Option<File> {
    OpenOptions::new()
        .read(true)
        .append(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .ok()
}

fn point(file: &File, targets: &[RawFd]) {
    for &target in targets {
        unsafe { libc::dup2(file.as_raw_fd(), target) };
    }
}

// --- purba's side -----------------------------------------------------------

/// The file of the load that purba writes out when a second interrupt ends it
/// during that load, or -1. The signal handler reads it.
static AT_THE_END: AtomicI32 = AtomicI32::new(-1);

/// Called by the signal handler, after it killed the children: writes the file
/// of the load to stdout, by calls that a signal handler may make.
pub fn dump() {
    let fd = AT_THE_END.load(SeqCst);
    if fd < 0 {
        return;
    }
    let mut buffer = [0u8; 4096];
    let mut offset = 0;
    let mut last = b'\n';
    loop {
        let read = unsafe { libc::pread(fd, buffer.as_mut_ptr().cast(), buffer.len(), offset) };
        if read <= 0 {
            break;
        }
        offset += read as libc::off_t;
        last = buffer[read as usize - 1];
        unsafe { libc::write(1, buffer.as_ptr().cast(), read as usize) };
    }
    if last != b'\n' {
        unsafe { libc::write(1, b"\n".as_ptr().cast(), 1) };
    }
}

/// The file of a load. purba opens it before it forks the zygote, and removes
/// its name at once.
pub fn for_load() -> Option<File> {
    static NEXT: AtomicI32 = AtomicI32::new(0);
    let path = path(
        crate::fork::pid(),
        &format!("load{}", NEXT.fetch_add(1, SeqCst)),
    );
    let file = fresh(&path);
    drop(std::fs::remove_file(path));
    if let Some(file) = &file {
        AT_THE_END.store(file.as_raw_fd(), SeqCst);
    }
    file
}

pub fn text_of(mut file: File) -> Vec<u8> {
    forget(&file);
    let mut text = Vec::new();
    drop(file.seek(SeekFrom::Start(0)));
    drop(file.read_to_end(&mut text));
    text
}

pub fn forget(file: &File) {
    let _ = AT_THE_END.compare_exchange(file.as_raw_fd(), -1, SeqCst, SeqCst);
}

/// What a case writes, as purba holds it.
pub struct Holding {
    pid: libc::pid_t,
    file: File,
}

impl Holding {
    /// Opens the file that the process `pid` made before it sent its pid.
    pub fn open(pid: libc::pid_t) -> Option<Self> {
        let path = path(pid, "case");
        let file = File::open(&path).ok();
        drop(std::fs::remove_file(path));
        file.map(|file| Self { pid, file })
    }

    /// What the case wrote so far, after what its own load wrote when that
    /// load did not pass.
    pub fn take(mut self) -> Vec<u8> {
        let mut text = std::fs::read(path(self.pid, "load")).unwrap_or_default();
        drop(self.file.read_to_end(&mut text));
        text
    }

    pub fn spoke(&self) -> bool {
        take_spoke(self.pid)
    }
}

impl Drop for Holding {
    fn drop(&mut self) {
        take_spoke(self.pid);
        drop(std::fs::remove_file(path(self.pid, "load")));
    }
}

// --- the side of the zygote and of its children -----------------------------

/// Whether a `breakpoint()` gave this process the terminal.
static GIVEN: AtomicBool = AtomicBool::new(false);

/// What the descriptor 1 reached before a `breakpoint()` in a load took the
/// terminal, or -1.
static BEFORE: AtomicI32 = AtomicI32::new(-1);

/// In the zygote, once its load ended: takes back the terminal that a
/// `breakpoint()` in the load got. Else the load looks as if it opened a file,
/// and each case loads the module, and stops there, again.
pub fn take_back(py: Python<'_>) {
    let before = BEFORE.swap(-1, SeqCst);
    if before >= 0 {
        crate::fork::flush(py);
        point(&unsafe { File::from_raw_fd(before) }, &[1, 2]);
        empty_stdin();
    }
}

/// How the terminal was as purba started, when its stdin is one.
static TERMINAL: OnceLock<libc::termios> = OnceLock::new();

/// In purba's native handler: ends the row that holds `^C` or a prompt.
pub fn new_row() {
    if TERMINAL.get().is_some() {
        unsafe { libc::write(2, b"\n".as_ptr().cast(), 1) };
    }
}

/// In purba, as an interrupt ends it: `pdb` can leave the terminal with no echo.
pub fn mend_the_terminal() {
    if let Some(was) = TERMINAL.get() {
        unsafe { libc::tcsetattr(0, libc::TCSANOW, was) };
    }
}

/// Whether `breakpoint()` returns at once: in a replay and in a reader.
static SKIPS: AtomicBool = AtomicBool::new(false);

/// The case that this process runs, as its line names it.
static NAME: Mutex<String> = Mutex::new(String::new());

pub fn name(case: String) {
    if let Ok(mut name) = NAME.lock() {
        *name = case;
    }
}

pub fn skip_breakpoints() {
    SKIPS.store(true, SeqCst);
}

/// In a new reader: nothing shows what it writes, as for a replay.
pub fn drop_the_rest() {
    skip_breakpoints();
    OWNER.store(0, SeqCst);
    let path = path(crate::fork::pid(), "reader");
    if let Some(file) = fresh(&path) {
        point(&file, &[1, 2]);
    }
    drop(std::fs::remove_file(path));
}

/// Gives the process an empty stdin.
fn empty_stdin() {
    GIVEN.store(false, SeqCst);
    if let Ok(null) = File::open("/dev/null") {
        point(&null, &[0]);
    }
}

/// PROTOTYPE (#1903): in a holder, before it imports a library: the same, with
/// no hook, since each zygote takes the hooks itself.
pub fn point_away(written: Option<&File>) {
    OWNER.store(0, SeqCst);
    empty_stdin();
    if let Some(written) = written {
        point(written, &[1, 2]);
    }
}

/// In a new zygote, before anything of the module runs: points the descriptor
/// 0 at `/dev/null`, and 1 and 2 at `load`.
pub fn start(py: Python<'_>, load: Option<File>) {
    // The load has the terminal with no turn, since no case runs.
    OWNER.store(0, SeqCst);
    empty_stdin();
    if let Some(load) = load {
        point(&load, &[1, 2]);
    }
    hook(py).expect("PROTOTYPE: hook");
}

/// What a child made to hold what it writes, before it sends its pid.
pub fn make(own: libc::pid_t) -> Option<File> {
    fresh(&path(own, "case"))
}

/// Points stdout and stderr at what `make` made, after the child sent its pid.
pub fn hold(own: libc::pid_t, made: Option<File>) {
    OWNER.store(own, SeqCst);
    // A `breakpoint()` in the load left the zygote with the terminal.
    empty_stdin();
    if let Some(file) = made {
        point(&file, &[1, 2]);
    }
}

/// Runs `load`, the load of the module in a child, with a file of its own for
/// what it writes. The file goes when `passed` holds for what `load` gave.
pub fn apart<R>(own: libc::pid_t, load: impl FnOnce() -> R, passed: impl Fn(&R) -> bool) -> R {
    let case = unsafe { libc::fcntl(1, libc::F_DUPFD_CLOEXEC, 100) };
    let path = path(own, "load");
    if let Some(file) = fresh(&path) {
        point(&file, &[1, 2]);
    }
    let given = load();
    if case >= 0 {
        Python::attach(crate::fork::flush);
        point(&unsafe { File::from_raw_fd(case) }, &[1, 2]);
    }
    if passed(&given) {
        take_spoke(own);
        drop(std::fs::remove_file(path));
    }
    given
}

/// Whether `breakpoint()` runs now. It calls `pdb.set_trace`, which may not name
/// the case again.
static INSIDE: AtomicBool = AtomicBool::new(false);

/// Takes the place of `builtins.breakpoint` and of `pdb.set_trace`. Python runs
/// it with no frame of its own, so `pdb` stops in the frame of the test.
/// `sys.breakpointhook` stays, since an expectation can read it.
#[pyclass(frozen)]
struct Debugger {
    real: Py<PyAny>,
    /// Whether it is `breakpoint`, which reads the hook and the variable.
    named: bool,
}

#[pymethods]
impl Debugger {
    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(
        &self,
        py: Python<'_>,
        args: &Bound<'_, PyTuple>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<Py<PyAny>> {
        if INSIDE.load(SeqCst) {
            return self.real.call(py, args, kwargs);
        }
        let variable = std::env::var("PYTHONBREAKPOINT").unwrap_or_default();
        if SKIPS.load(SeqCst) {
            let sys = py.import("sys")?;
            let own_hook = !sys
                .getattr("breakpointhook")?
                .is(&sys.getattr("__breakpointhook__")?);
            if !(self.named && (own_hook || !variable.is_empty())) {
                return Ok(py.None());
            }
        } else if !(self.named && variable == "0") {
            give(py)?;
        }
        INSIDE.store(true, SeqCst);
        let called = self.real.call(py, args, kwargs);
        INSIDE.store(false, SeqCst);
        called
    }
}

fn hook(py: Python<'_>) -> PyResult<()> {
    let lines = PyDict::new(py);
    lines.set_item("line_buffering", true)?;
    py.import("sys")?
        .getattr("stdout")?
        .call_method("reconfigure", (), Some(&lines))?;
    for (module, name, named) in [
        ("builtins", "breakpoint", true),
        ("pdb", "set_trace", false),
    ] {
        let module = py.import(module)?;
        let real = module.getattr(name)?.unbind();
        module.setattr(name, Py::new(py, Debugger { real, named })?)?;
    }
    Ok(())
}

/// Waits for the case's turn, puts `/dev/tty` on the descriptors 0, 1 and 2,
/// names the case there, and shows what it wrote so far. Does nothing when
/// purba's stdin is no terminal.
fn give(py: Python<'_>) -> PyResult<()> {
    if !settings().terminal {
        return Ok(());
    }
    let Ok(mut tty) = OpenOptions::new().read(true).write(true).open("/dev/tty") else {
        return Ok(());
    };
    if GIVEN.load(SeqCst) {
        crate::fork::flush(py);
        name_the_case(&mut tty);
        return Ok(());
    }
    let owner = OWNER.load(SeqCst);
    if owner > 0 {
        crate::turn::take(py, owner)?;
    } else {
        BEFORE.store(
            unsafe { libc::fcntl(1, libc::F_DUPFD_CLOEXEC, 100) },
            SeqCst,
        );
    }
    GIVEN.store(true, SeqCst);
    crate::fork::flush(py);
    let mut wrote = Vec::new();
    let mut held = unsafe { File::from_raw_fd(libc::dup(1)) };
    if held.metadata().is_ok_and(|held| held.is_file()) {
        drop(held.seek(SeekFrom::Start(0)));
        drop(held.read_to_end(&mut wrote));
        drop(held.set_len(0));
    }
    point(&tty, &[0, 1, 2]);
    name_the_case(&mut tty);
    drop(tty.write_all(&wrote));
    Ok(())
}

/// Writes the line that names this process's case, if it runs one.
fn name_the_case(tty: &mut File) {
    let names = &settings().names;
    if let Ok(name) = NAME.lock()
        && !names.is_empty()
        && !name.is_empty()
    {
        drop(writeln!(tty, "{}", names.replace("{}", &name)));
    }
}
