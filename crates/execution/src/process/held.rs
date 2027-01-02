//! What the processes of a module write: a file with no name for each case that can run at
//! once, which takes the place of their stdout and stderr. purba opens each one before it
//! forks the zygote, and each process that the zygote forks inherits it. purba reads the file
//! of a case once the case ended, and then empties it.

use std::fs::{File, Metadata};
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileExt, MetadataExt};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use pyo3::Python;
use pyo3::types::{PyAnyMethods, PyDict};

use super::guard::page;
use super::terminal;
use super::{flush, seat};

/// The file that holds what the processes of one seat write, one case after the other.
#[derive(Clone)]
pub struct Held {
    file: Arc<File>,
    seat: usize,
}

/// What a case or a load wrote to stdout and stderr, to read from its start. purba empties
/// the file before the next case writes there, or once each text that `Held::keeps` put
/// there is out.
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
    /// A new file in `folder`, for `seat`.
    pub fn open(folder: &Path, seat: usize) -> io::Result<Self> {
        unnamed(folder).map(|file| Self {
            file: Arc::new(file),
            seat,
        })
    }

    /// The file that purba sent to a holder, for `seat`.
    pub fn of(file: File, seat: usize) -> Self {
        let file = Arc::new(file);
        Self { file, seat }
    }

    /// Adds `text`, and marks what the file holds as `CPython`'s, so that purba shows it.
    pub fn shows(&self, text: &[u8]) {
        drop((&*self.file).write_all(text));
        let by_cpython = &page().seats[self.seat].by_cpython;
        by_cpython.store(true, Ordering::SeqCst);
    }

    /// Says that a case or a load writes from now on.
    pub fn starts(&self) {
        let by_cpython = &page().seats[self.seat].by_cpython;
        by_cpython.store(false, Ordering::SeqCst);
    }

    /// What the case or the load wrote, or `None` when it wrote nothing.
    pub fn text(&self) -> Option<Wrote> {
        let end = self.len();
        (end > 0).then(|| Wrote {
            file: Arc::clone(&self.file),
            at: 0,
            end,
            by_cpython: page().seats[self.seat].by_cpython.load(Ordering::SeqCst),
        })
    }

    /// Adds `wrote` to this file, where it stays while another case writes to its own. A full
    /// disk cuts it short.
    pub fn keeps(&self, mut wrote: Wrote) -> Wrote {
        let at = self.len();
        drop(io::copy(&mut wrote, &mut &*self.file));
        Wrote {
            file: Arc::clone(&self.file),
            at,
            end: self.len(),
            by_cpython: wrote.by_cpython,
        }
    }

    fn len(&self) -> u64 {
        self.file.metadata().map_or(0, |file| file.len())
    }

    /// Empties the file, so that the next case starts a text of its own.
    pub fn empty(&self) {
        drop(self.file.set_len(0));
    }

    /// Points each descriptor of `targets` at the file.
    pub fn takes(&self, targets: &[RawFd]) {
        point(&*self.file, targets);
    }

    fn inode(&self) -> Option<Inode> {
        self.file.metadata().ok().map(|file| inode_of(&file))
    }
}

impl AsRawFd for Held {
    fn as_raw_fd(&self) -> RawFd {
        self.file.as_raw_fd()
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

fn inode_of(file: &Metadata) -> Inode {
    (file.dev(), file.ino())
}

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

/// In a new zygote or holder, before any code of the tester runs: gives it an empty stdin, and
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

/// In a zygote: points each stream that still goes to the file of the last case at `held`. The
/// code of the module can have pointed one at a file of its own.
pub fn sit(held: &Held) {
    let mut own = OWN.lock().unwrap_or_else(PoisonError::into_inner);
    let (Some((_, last)), Some(next)) = (&*own, held.inode()) else {
        return;
    };
    if *last == next {
        return;
    }
    let goes = |&stream: &RawFd| {
        // SAFETY: `fstat` writes the one live `stat`, whose fields can each be zero.
        let (told, stat) = unsafe {
            let mut stat = std::mem::zeroed::<libc::stat>();
            (libc::fstat(stream, &raw mut stat), stat)
        };
        #[allow(
            clippy::cast_sign_loss,
            clippy::unnecessary_cast,
            reason = "macOS has an i32"
        )]
        let inode = (stat.st_dev as u64, stat.st_ino as u64);
        told == 0 && inode == *last
    };
    let streams = [libc::STDOUT_FILENO, libc::STDERR_FILENO];
    let streams: Vec<RawFd> = streams.into_iter().filter(goes).collect();
    held.takes(&streams);
    *own = Some((held.clone(), next));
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
        page().seats[seat()]
            .by_cpython
            .store(true, Ordering::SeqCst);
    }
}

/// In a test's process that loaded the module again: forgets what that load wrote, since the
/// first load wrote it too.
pub fn forget_load(py: Python<'_>) {
    if reads_again() {
        return;
    }
    flush(py);
    page().seats[seat()]
        .by_cpython
        .store(false, Ordering::SeqCst);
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
    use std::io::{self, Read as _, Write as _};

    use super::Held;

    #[test]
    fn a_text_ends_where_the_file_ended_as_purba_took_it() {
        let held = Held::open(&std::env::temp_dir(), 0).expect("the folder takes a file");
        let writes = |text: &[u8]| {
            (&*held.file)
                .write_all(text)
                .expect("the file takes a write");
        };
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
    fn a_text_that_waits_stays_whole_while_the_next_case_writes() {
        let open = || Held::open(&std::env::temp_dir(), 0).expect("the folder takes a file");
        let (of_the_seat, waits) = (open(), open());

        let kept = ["the first case", "the second"].map(|text| {
            (&*of_the_seat.file)
                .write_all(text.as_bytes())
                .expect("the file takes a write");
            let kept = waits.keeps(of_the_seat.text().expect("the file holds a text"));
            of_the_seat.empty();
            kept
        });

        assert_eq!(
            kept.map(|text| io::read_to_string(text).expect("the file holds UTF-8")),
            ["the first case", "the second"]
        );
    }

    #[test]
    fn each_text_starts_at_the_start_of_the_file() {
        let held = Held::open(&std::env::temp_dir(), 0).expect("the folder takes a file");

        assert!(held.text().is_none(), "nothing wrote yet");
        for (text, whole) in [("one", "one"), (" two", "one two")] {
            (&*held.file)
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
