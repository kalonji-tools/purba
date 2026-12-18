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

/// Whether `now` holds a descriptor that `before` lacks: a new number, or a
/// number that reaches another file.
pub fn opened(before: &[Descriptor], now: &[Descriptor]) -> bool {
    now.iter().any(|held| !before.contains(held))
}

#[cfg(test)]
mod tests {
    use super::{listed, opened, reached};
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

    #[test]
    fn a_descriptor_that_the_first_list_lacks_was_opened() {
        let before = [(3, 1, 10)];
        assert!(
            opened(&before, &[(3, 1, 10), (4, 1, 11)]),
            "descriptor 4 is new"
        );
        assert!(
            opened(&before, &[(3, 1, 10), (5, 1, 10)]),
            "descriptor 5 opens the same file again, with an offset of its own"
        );
        assert!(
            opened(&before, &[(3, 1, 12)]),
            "descriptor 3 now reaches another file, so it was opened again"
        );
        assert!(
            opened(&before, &[(3, 2, 10)]),
            "descriptor 3 now reaches a file on another device, so it was opened again"
        );
        assert!(
            opened(&[(3, 1, 10), (4, 1, 11)], &[(5, 1, 12)]),
            "descriptor 5 is new, though the later list is shorter"
        );
        assert!(
            !opened(&before, &[(3, 1, 10)]),
            "the same list holds nothing new"
        );
        assert!(!opened(&before, &[]), "a closed descriptor is nothing new");
    }
}
