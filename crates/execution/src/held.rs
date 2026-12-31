//! PROTOTYPE of #1967, throwaway: one file with no name holds what the processes of
//! a module write. purba opens it before it forks the zygote, so each process that
//! the zygote forks writes to it too. purba reads and empties it after each case.

use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::fs::{FileExt, OpenOptionsExt};
use std::sync::atomic::{AtomicU32, Ordering};

use pyo3::Python;
use pyo3::types::{PyAnyMethods, PyDict};

/// A file that each write goes to the end of, and that has no name.
pub fn open() -> io::Result<File> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let name = format!(
        "purba-wrote-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let path = std::env::temp_dir().join(name);
    let file = OpenOptions::new()
        .read(true)
        .append(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)?;
    std::fs::remove_file(path)?;
    Ok(file)
}

/// Takes what `file` holds, and empties it.
pub fn take(file: &File) -> Vec<u8> {
    let mut text = Vec::new();
    let mut chunk = [0; 65536];
    while let Ok(length @ 1..) = file.read_at(&mut chunk, text.len() as u64) {
        text.extend_from_slice(&chunk[..length]);
    }
    drop(file.set_len(0));
    text
}

fn point(file: &File, targets: &[RawFd]) {
    for &target in targets {
        // SAFETY: both descriptors are open, and `dup2` only points `target` at `file`.
        unsafe { libc::dup2(file.as_raw_fd(), target) };
    }
}

/// In a new zygote, before anything of the module runs: gives it an empty stdin, and
/// points its stdout and its stderr at `file`.
pub fn start(py: Python<'_>, file: &File) {
    if let Ok(null) = File::open("/dev/null") {
        point(&null, &[libc::STDIN_FILENO]);
    }
    point(file, &[libc::STDOUT_FILENO, libc::STDERR_FILENO]);
    // Python picked how it buffers stdout as purba started, so set it for the order.
    let lines = PyDict::new(py);
    drop(lines.set_item("line_buffering", true).and_then(|()| {
        py.import("sys")?
            .getattr("stdout")?
            .call_method("reconfigure", (), Some(&lines))
    }));
}
