//! What the processes of a module write: one file with no name, which takes the place of
//! their stdout and stderr. purba opens it before it forks the zygote, and each process that
//! the zygote forks inherits it. purba reads it after each case, and then empties it.

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileExt, MetadataExt};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use pyo3::Python;
use pyo3::types::{PyAnyMethods, PyDict};

use super::flush;
use super::guard::page;
use super::terminal;

/// The file that holds what the processes of one module write.
pub struct Held(Arc<File>);

/// What a case or a load wrote to stdout and stderr, to read from its start. purba empties
/// the file before the next case runs.
#[derive(Debug)]
pub struct Wrote {
    file: Arc<File>,
    at: u64,
    /// Where the file ended as purba took the text. A child that a killed case left can write
    /// on, and a read up to the end of the file then never ends.
    end: u64,
    /// Whether `CPython` itself wrote a warning or an ignored exception in it.
    pub by_cpython: bool,
}

impl Read for Wrote {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let left = usize::try_from(self.end - self.at).unwrap_or(usize::MAX);
        let wanted = into.len().min(left);
        let length = self.file.read_at(&mut into[..wanted], self.at)?;
        self.at += length as u64;
        Ok(length)
    }
}

impl Held {
    /// A new file in `folder`.
    pub fn open(folder: &Path) -> io::Result<Self> {
        unnamed(folder).map(|file| Self(Arc::new(file)))
    }

    /// The file that purba sent to a holder.
    pub fn of(file: File) -> Self {
        Self(Arc::new(file))
    }

    /// Writes a text that `CPython` showed elsewhere.
    pub fn write(&self, text: &str) {
        drop((&*self.0).write_all(text.as_bytes()));
        page().by_cpython.store(true, Ordering::SeqCst);
    }

    pub fn fd(&self) -> RawFd {
        self.0.as_raw_fd()
    }

    /// Says that a case or a load writes from now on.
    pub fn starts() {
        page().by_cpython.store(false, Ordering::SeqCst);
    }

    /// What the case or the load wrote, or `None` when it wrote nothing.
    pub fn text(&self) -> Option<Wrote> {
        let end = self.0.metadata().map_or(0, |file| file.len());
        (end > 0).then(|| Wrote {
            file: Arc::clone(&self.0),
            at: 0,
            end,
            by_cpython: page().by_cpython.load(Ordering::SeqCst),
        })
    }

    /// Empties the file, so that the next case starts a text of its own.
    pub fn empty(&self) {
        drop(self.0.set_len(0));
    }

    /// Points each descriptor of `targets` at the file.
    pub fn takes(&self, targets: &[RawFd]) {
        point(&*self.0, targets);
    }

    fn inode(&self) -> Option<Inode> {
        self.0.metadata().ok().map(|file| (file.dev(), file.ino()))
    }
}

// The crate `libc` has no `mkostemp` of macOS, whose C library has one:
// https://github.com/apple-oss-distributions/Libc/blob/71bbe350ab/stdio/FreeBSD/mktemp.c#L120
#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn mkostemp(template: *mut libc::c_char, flags: libc::c_int) -> libc::c_int;
}
#[cfg(not(target_os = "macos"))]
use libc::mkostemp;

/// A new file in `folder` that has no name, and where each write goes to the end.
fn unnamed(folder: &Path) -> io::Result<File> {
    let template = std::path::absolute(folder)?.join("purba-XXXXXX");
    let mut path = template.as_os_str().as_bytes().to_vec();
    path.push(0);
    // SAFETY: `path` ends in a zero byte, and `mkostemp` writes only over its six `X`. A
    // descriptor that it gives is new, so nothing else owns it.
    let file = unsafe {
        let fd = mkostemp(path.as_mut_ptr().cast(), libc::O_APPEND | libc::O_CLOEXEC);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        File::from_raw_fd(fd)
    };
    // SAFETY: `mkostemp` left in `path` the name of the file, with its zero byte.
    if unsafe { libc::unlink(path.as_ptr().cast()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(file)
}

/// Whether this process reads again what its case read, so nothing shows what it writes.
static AGAIN: AtomicBool = AtomicBool::new(false);

/// The device and the inode of a file.
type Inode = (u64, u64);

/// The held file of this process.
static OWN: Mutex<Option<(Held, Inode)>> = Mutex::new(None);

/// Hands `takes` the held file of this process. The code of a module can point stdout and
/// stderr at a file of its own. It can also close each descriptor and open a file under the
/// same number, so this compares the file first. purba must empty neither.
pub fn with_held(takes: impl FnOnce(&Held)) {
    if let Some((held, file)) = &*OWN.lock().unwrap_or_else(PoisonError::into_inner)
        && held.inode() == Some(*file)
    {
        takes(held);
    }
}

/// In a new zygote, before any code of the module runs: gives it an empty stdin, and
/// `held` as its stdout and its stderr. A debugger that started before purba can stop in the
/// code of the tester, and its prompt needs purba's own streams, so they then stay.
pub fn write_to(py: Python<'_>, held: Held) {
    // A test can run purba, and the file of that test is not the one of this run.
    *OWN.lock().unwrap_or_else(PoisonError::into_inner) = None;
    let prompts = purba_kit::prompts(py);
    terminal::keep(prompts);
    if prompts {
        return;
    }
    if let Ok(null) = File::open("/dev/null") {
        point(&null, &[libc::STDIN_FILENO]);
    }
    held.takes(&[libc::STDOUT_FILENO, libc::STDERR_FILENO]);
    *OWN.lock().unwrap_or_else(PoisonError::into_inner) = held.inode().map(|file| (held, file));
    // Python buffers its stdout by what it was as purba started. Without this, each text of
    // stderr comes before that of stdout.
    let lines = PyDict::new(py);
    drop(lines.set_item("line_buffering", true).and_then(|()| {
        py.import("sys")?
            .getattr("stdout")?
            .call_method("reconfigure", (), Some(&lines))
    }));
}

/// In a zygote that a holder forked: `held` takes the place of the file of the holder. The
/// holder has the empty stdin already, and knows whether purba's was a terminal.
pub fn write_on(held: Held) {
    let mut own = OWN.lock().unwrap_or_else(PoisonError::into_inner);
    if own.is_some() {
        held.takes(&[libc::STDOUT_FILENO, libc::STDERR_FILENO]);
        *own = held.inode().map(|file| (held, file));
    }
}

/// What the held file of this process holds, which it then holds no more.
pub fn taken() -> String {
    let own = OWN.lock().unwrap_or_else(PoisonError::into_inner);
    let mut bytes = Vec::new();
    if let Some((held, _)) = own.as_ref() {
        if let Some(mut text) = held.text() {
            drop(text.read_to_end(&mut bytes));
        }
        held.empty();
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// In a replay, and in a process that reads an expectation alone: nothing shows what it
/// writes, and no `set_trace` of a `Pdb` that reads the stdin of the process stops in it.
pub fn read_again() {
    AGAIN.store(true, Ordering::SeqCst);
    if let Ok(null) = File::options().read(true).write(true).open("/dev/null") {
        let streams = [libc::STDIN_FILENO, libc::STDOUT_FILENO, libc::STDERR_FILENO];
        point(&null, &streams);
    }
}

/// Whether [`read_again`] ran in this process.
pub fn reads_again() -> bool {
    AGAIN.load(Ordering::SeqCst)
}

/// Says that `CPython` itself writes in the text of the case or of the load from now on.
pub fn cpython_writes() {
    if !reads_again() {
        page().by_cpython.store(true, Ordering::SeqCst);
    }
}

/// In a test's process that loaded the module again: forgets what that load wrote, since the
/// first load wrote it too.
pub fn forget_load(py: Python<'_>) {
    if reads_again() {
        return;
    }
    flush(py);
    page().by_cpython.store(false, Ordering::SeqCst);
    with_held(Held::empty);
}

/// Points each descriptor of `targets` at `file`.
pub fn point(file: &impl AsRawFd, targets: &[RawFd]) {
    for &target in targets {
        // SAFETY: `file` is open, and `dup2` only points `target` at it.
        unsafe { libc::dup2(file.as_raw_fd(), target) };
    }
}

/// Opens `/dev/null` in place of each standard stream that the program closed. Else a file
/// that purba opens takes its number, and [`write_to`] writes over it.
pub fn fill_streams() {
    for stream in 0..3 {
        // SAFETY: `fcntl` only reads. `open` takes the lowest free number, which is `stream`.
        unsafe {
            if libc::fcntl(stream, libc::F_GETFD) < 0 {
                libc::open(c"/dev/null".as_ptr(), libc::O_RDWR);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read as _, Write as _};

    use super::Held;

    #[test]
    fn a_text_ends_where_the_file_ended_as_purba_took_it() {
        let held = Held::open(&std::env::temp_dir()).expect("the folder takes a file");
        let writes = |text: &[u8]| (&*held.0).write_all(text).expect("the file takes a write");
        writes(b"of the case");

        let mut text = held.text().expect("the file holds a text");
        writes(b", and of a child that lives on");
        let mut shown = String::new();
        text.read_to_string(&mut shown)
            .expect("the file holds UTF-8");

        assert_eq!(
            shown, "of the case",
            "a child that writes on holds no line of the run"
        );
    }

    #[test]
    fn each_text_starts_at_the_start_of_the_file() {
        let held = Held::open(&std::env::temp_dir()).expect("the folder takes a file");

        assert!(held.text().is_none(), "nothing wrote yet");
        for (text, whole) in [("one", "one"), (" two", "one two")] {
            (&*held.0)
                .write_all(text.as_bytes())
                .expect("the file takes a write");
            let mut shown = String::new();
            held.text()
                .expect("the file holds a text")
                .read_to_string(&mut shown)
                .expect("the file holds UTF-8");
            assert_eq!(shown, whole, "each read starts at the start");
        }
        held.empty();
        assert!(held.text().is_none(), "the next case starts with no text");
    }
}
