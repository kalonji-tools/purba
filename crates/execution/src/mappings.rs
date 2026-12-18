//! The mappings of memory that a process shares with each process it forks.

/// A mapping: its first address, the address after its last, and the device
/// and the inode of what it maps. On macOS, the device and the inode are 0.
pub type Mapping = (usize, usize, u64, u64);

/// Each mapping that `/proc/self/maps` marks as shared. Gives `None` when it
/// cannot read the file, or one of its rows.
#[cfg(target_os = "linux")]
pub fn listed() -> Option<Vec<Mapping>> {
    shared(&std::fs::read_to_string("/proc/self/maps").ok()?)
}

/// Each mapping that the rows of `/proc/self/maps` mark as shared. Gives `None`
/// when a row does not read. The fourth letter of the permissions of a row is
/// `s` for shared: <https://man7.org/linux/man-pages/man5/proc_pid_maps.5.html>
#[cfg(any(target_os = "linux", test))]
fn shared(rows: &str) -> Option<Vec<Mapping>> {
    let mut list = Vec::new();
    for row in rows.lines() {
        let mut fields = row.split_ascii_whitespace();
        let (start, end) = fields.next()?.split_once('-')?;
        let permissions = fields.next()?;
        let _offset = fields.next()?;
        let (major, minor) = fields.next()?.split_once(':')?;
        let inode = fields.next()?.parse().ok()?;
        let device =
            (u64::from_str_radix(major, 16).ok()? << 32) | u64::from_str_radix(minor, 16).ok()?;
        let mapping = (
            usize::from_str_radix(start, 16).ok()?,
            usize::from_str_radix(end, 16).ok()?,
            device,
            inode,
        );
        if permissions.as_bytes().get(3) == Some(&b's') {
            list.push(mapping);
        }
    }
    Some(list)
}

/// Each region whose inheritance is `VM_INHERIT_SHARE`, which macOS gives a
/// mapping with `MAP_SHARED`. Gives `None` when the kernel refuses a read.
/// <https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/bsd/kern/kern_mman.c#L808-L809>
/// `struct vm_region_basic_info_64` is nine `int`s packed to 4 bytes, and its
/// third is the inheritance:
/// <https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/osfmk/mach/vm_region.h#L57-L102>
#[cfg(target_os = "macos")]
pub fn listed() -> Option<Vec<Mapping>> {
    let mut list = Vec::new();
    let mut address: u64 = 0;
    loop {
        let mut size: u64 = 0;
        let mut info: [libc::c_uint; 9] = [0; 9];
        let mut count: libc::c_uint = 9;
        let mut object: libc::mach_port_t = 0;
        // SAFETY: each pointer reaches a local of the type that the call
        // writes, `count` gives the size of `info` in `int`s, and
        // `MACH_TASK_SELF` is what `mach_task_self()` reads in C.
        let read = unsafe {
            mach_vm_region(
                MACH_TASK_SELF,
                &raw mut address,
                &raw mut size,
                VM_REGION_BASIC_INFO_64,
                info.as_mut_ptr().cast(),
                &raw mut count,
                &raw mut object,
            )
        };
        match read {
            libc::KERN_SUCCESS => {}
            libc::KERN_INVALID_ADDRESS => return Some(list),
            _ => return None,
        }
        let end = address.checked_add(size)?;
        if info[2] == VM_INHERIT_SHARE {
            list.push((
                usize::try_from(address).ok()?,
                usize::try_from(end).ok()?,
                0,
                0,
            ));
        }
        address = end;
    }
}

// The values that XNU's headers give, which `libc` does not declare:
// https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/osfmk/mach/vm_region.h#L87
// https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/osfmk/mach/vm_inherit.h#L85
#[cfg(target_os = "macos")]
const VM_REGION_BASIC_INFO_64: libc::c_int = 9;
#[cfg(target_os = "macos")]
const VM_INHERIT_SHARE: libc::c_uint = 0;

// `libc` declares no `mach_vm_region`, and marks its `mach_task_self_` deprecated.
// Their declarations, as XNU's MIG file and `mach_init.h` L82-L83 give them:
// https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/osfmk/mach/mach_vm.defs#L443-L454
// https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/libsyscall/mach/mach/mach_init.h
#[cfg(target_os = "macos")]
unsafe extern "C" {
    #[link_name = "mach_task_self_"]
    static MACH_TASK_SELF: libc::mach_port_t;

    fn mach_vm_region(
        task: libc::mach_port_t,
        address: *mut u64,
        size: *mut u64,
        flavor: libc::c_int,
        info: *mut libc::c_int,
        count: *mut libc::c_uint,
        object_name: *mut libc::mach_port_t,
    ) -> libc::c_int;
}

/// Whether `now` holds a mapping that `before` lacks: new addresses, or
/// addresses that map another file.
pub fn made(before: &[Mapping], now: &[Mapping]) -> bool {
    now.iter().any(|held| !before.contains(held))
}

#[cfg(test)]
mod tests {
    use super::{Mapping, listed, made, shared};
    use std::os::fd::AsRawFd;

    /// The bytes that a test maps. The kernel rounds them up to whole pages.
    const PAGE: usize = 4096;

    /// Maps one page of `fd` with `flags`, and gives its address. An anonymous
    /// page takes `MAP_ANON` in `flags`, and -1 as `fd`.
    fn map(flags: libc::c_int, fd: libc::c_int) -> usize {
        // SAFETY: a mapping that the kernel places reads and changes no memory
        // that this process holds.
        let address = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                PAGE,
                libc::PROT_READ | libc::PROT_WRITE,
                flags,
                fd,
                0,
            )
        };
        assert_ne!(address, libc::MAP_FAILED, "the kernel maps one page");
        address as usize
    }

    /// Unmaps the page at `address`, which `map` gave.
    fn unmap(address: usize) {
        // SAFETY: `map` gave `address`, and no reference into its page lives.
        let unmapped = unsafe { libc::munmap(address as *mut libc::c_void, PAGE) };
        assert_eq!(
            unmapped, 0,
            "the kernel unmaps the page that the test mapped"
        );
    }

    /// Whether a mapping of `list` covers `address`.
    fn covers(list: &[Mapping], address: usize) -> bool {
        list.iter()
            .any(|&(start, end, _, _)| start <= address && address < end)
    }

    #[test]
    fn the_list_holds_a_shared_anonymous_page_and_leaves_out_a_private_one() {
        let shared = map(libc::MAP_SHARED | libc::MAP_ANON, -1);
        let private = map(libc::MAP_PRIVATE | libc::MAP_ANON, -1);
        let list = listed().expect("this process reads its mappings");
        assert!(
            covers(&list, shared),
            "the list {list:?} covers the shared page at {shared:#x}"
        );
        assert!(
            !covers(&list, private),
            "the list {list:?} leaves out the private page at {private:#x}"
        );
        unmap(shared);
        unmap(private);
    }

    #[test]
    fn the_list_holds_a_shared_page_of_a_file_whose_descriptor_closed() {
        let path = std::env::temp_dir().join(format!("purba-mappings-{}", std::process::id()));
        let file = std::fs::File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
            .expect("the test makes a file of its own in the temporary folder");
        std::fs::remove_file(&path).expect("the test removes the file that it made");
        file.set_len(PAGE as u64)
            .expect("the test grows its file to one page");
        let page = map(libc::MAP_SHARED, file.as_raw_fd());
        drop(file);
        let list = listed().expect("this process reads its mappings");
        assert!(
            covers(&list, page),
            "the list {list:?} covers the shared page of a file at {page:#x}"
        );
        unmap(page);
    }

    #[test]
    fn the_rows_give_each_shared_mapping_and_no_list_when_a_row_does_not_read() {
        let rows = "7f00-7f01 rw-s 00000000 00:01 12    /dev/zero (deleted)\n\
                    7f01-7f02 rw-p 00000000 00:00 0\n\
                    7f02-7f03 r--s 00000000 fd:01 34    /dev/shm/sem.a (deleted)\n";
        assert_eq!(
            shared(rows),
            Some(vec![
                (0x7f00, 0x7f01, 1, 12),
                (0x7f02, 0x7f03, (0xfd << 32) | 1, 34)
            ]),
            "the rows give each mapping that they mark as shared, with its device and inode"
        );
        assert_eq!(
            shared(&format!("{rows}7f03-7f04 rw-s\n")),
            None,
            "a row that does not read gives no list"
        );
    }

    #[test]
    fn made_holds_for_a_mapping_that_the_first_list_lacks() {
        let first = [(0x1000, 0x2000, 1, 7)];
        assert!(
            made(&first, &[(0x1000, 0x2000, 1, 7), (0x5000, 0x6000, 1, 8)]),
            "a new mapping counts"
        );
        assert!(
            made(&first, &[(0x1000, 0x2000, 1, 9)]),
            "a mapping at the same addresses of another inode counts"
        );
        assert!(
            made(&first, &[(0x1000, 0x2000, 2, 7)]),
            "a mapping at the same addresses of another device counts"
        );
        assert!(
            made(&first, &[(0x1000, 0x3000, 1, 7)]),
            "a mapping that grew counts"
        );
        assert!(!made(&first, &first), "the same list holds no new mapping");
        assert!(!made(&first, &[]), "a shorter list holds no new mapping");
        let two = [(0x1000, 0x2000, 1, 7), (0x5000, 0x6000, 1, 8)];
        assert!(
            !made(&two, &[(0x5000, 0x6000, 1, 8)]),
            "a list that lost one mapping and kept another holds no new mapping"
        );
    }
}
