//! The file descriptors that a process holds, each by the file that it reaches.

use std::fs;
use std::mem::MaybeUninit;
use std::os::fd::RawFd;

/// A descriptor's number, and the device and the inode of the file that it
/// reaches, as `fstat` gives them.
pub type Descriptor = (RawFd, libc::dev_t, libc::ino_t);

/// Each descriptor that this process holds, but one that reaches a folder.
/// The list reads `/dev/fd` through a descriptor of its own, which reaches a
/// folder. Gives `None` when it cannot read `/dev/fd`. It takes the device and
/// the inode of each number by `fstat`, since on macOS a name under `/dev/fd`
/// gives the device of `/dev`:
/// <https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/bsd/vfs/kpi_vfs.c#L3057-L3064>
pub fn listed() -> Option<Vec<Descriptor>> {
    let entries = fs::read_dir("/dev/fd").ok()?;
    Some(
        entries
            .filter_map(|entry| {
                let fd = entry.ok()?.file_name().to_str()?.parse().ok()?;
                // A descriptor that closed since the read of its name gives nothing.
                let reached = reached(fd)?;
                ((reached.st_mode & libc::S_IFMT) != libc::S_IFDIR).then_some((
                    fd,
                    reached.st_dev,
                    reached.st_ino,
                ))
            })
            .collect(),
    )
}

/// What `fstat` gives for `fd`, or `None` when `fd` is not open.
fn reached(fd: RawFd) -> Option<libc::stat> {
    let mut reached = MaybeUninit::<libc::stat>::uninit();
    // SAFETY: `fstat` reads only the number `fd`, and writes into `reached`.
    if unsafe { libc::fstat(fd, reached.as_mut_ptr()) } != 0 {
        return None;
    }
    // SAFETY: `fstat` gave 0, so it wrote each field of `reached`.
    Some(unsafe { reached.assume_init() })
}

#[cfg(test)]
mod tests {
    use super::{listed, reached};
    use std::fs::File;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::MetadataExt;

    #[test]
    fn the_list_holds_a_file_that_this_process_opened_by_its_device_and_inode() {
        let file = File::open("Cargo.toml").expect("the crate holds its manifest");
        let fd = file.as_raw_fd();
        let stat = reached(fd).expect("fstat reads a file that this test holds open");
        let metadata = file.metadata().expect("an open file has its metadata");
        assert_eq!(
            stat.st_ino,
            metadata.ino(),
            "fstat gives the inode that the metadata of the file gives"
        );
        let held = (fd, stat.st_dev, stat.st_ino);
        let list = listed().expect("this process reads /dev/fd");
        assert!(
            list.contains(&held),
            "the list {list:?} names {held:?}, the file that this test opened"
        );
    }

    #[test]
    fn the_list_leaves_out_a_folder() {
        let folder = File::open(".").expect("a process can open its working folder");
        let fd = folder.as_raw_fd();
        assert!(
            listed()
                .expect("this process reads /dev/fd")
                .iter()
                .all(|&(held, _, _)| held != fd),
            "the list leaves out descriptor {fd}, a folder"
        );
    }
}
