//! The processes that this process left alive: its children, and each process below
//! it that purba adopted. It lists them, names them, and ends them. No function here
//! takes the status of a child, so that a wait of the tester's code still gets it.

use std::thread::sleep;
use std::time::{Duration, Instant};

use pyo3::Python;

#[cfg(target_os = "linux")]
use crate::process::purba;
#[cfg(target_os = "macos")]
use crate::process::runs;
use crate::process::{pid, signal};

/// The longest of each wait: for each process to end by itself, for each to end
/// by SIGTERM, and for none to be left after SIGKILL.
const WAIT: Duration = Duration::from_millis(100);

/// The time between two lists in one wait.
const PAUSE: Duration = Duration::from_millis(2);

/// A process that was alive after the first wait.
pub struct Left {
    pub pid: libc::pid_t,
    /// Its pid, and its command or that it is a fork if purba can read its command, as a
    /// line names it.
    pub name: String,
}

/// Marks this process and each process that starts below it. By the mark, [`listed`]
/// finds what purba adopted from this process, and nothing of another case. The mark is
/// the pid of this process, as its soft limit of file locks. Without `on`, or where the
/// hard limit is below the pid, that limit is 0, the pid of no process. A process inherits
/// its limits through `fork` and `exec`, and Linux enforces this one no more:
/// <https://man7.org/linux/man-pages/man2/getrlimit.2.html>
#[cfg(target_os = "linux")]
pub fn mark(on: bool) {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: each call takes a live `rlimit`, and changes only this process.
    unsafe { libc::getrlimit(libc::RLIMIT_LOCKS, &raw mut limit) };
    for mark in [0, if on { pid().unsigned_abs() } else { 0 }] {
        limit.rlim_cur = mark.into();
        // SAFETY: as above.
        unsafe { libc::setrlimit(libc::RLIMIT_LOCKS, &raw const limit) };
    }
}

/// The soft limit of file locks of the process `pid`, also of one that ended. Unlike
/// `prlimit`, the file shows it for a process of another user too.
#[cfg(target_os = "linux")]
fn mark_of(pid: libc::pid_t) -> Option<String> {
    let limits = std::fs::read_to_string(format!("/proc/{pid}/limits")).ok()?;
    let line = limits
        .lines()
        .find_map(|line| line.strip_prefix("Max file locks"))?;
    line.split_ascii_whitespace().next().map(str::to_owned)
}

/// Each process that purba adopted, its zygote and its holders, with each one that ended. A child
/// that the program of purba started has the limit of purba itself, so it is not here.
/// Under a hard limit of 0, each process has that limit, so none is here.
#[cfg(target_os = "linux")]
pub fn adopted() -> Vec<libc::pid_t> {
    let own = mark_of(pid());
    let mut pids = children_of(pid());
    pids.retain(|&pid| mark_of(pid).is_some_and(|mark| own.as_ref() != Some(&mark)));
    pids
}

/// Only Linux lets purba adopt a process, so no process needs a mark elsewhere.
#[cfg(not(target_os = "linux"))]
pub const fn mark(_on: bool) {}

/// Each process that [`listed`] gives and that is alive now.
pub fn alive() -> Vec<libc::pid_t> {
    let look = || -> Vec<_> { listed().into_iter().filter(|&pid| runs(pid)).collect() };
    let now = look();
    // On Linux, a child that ends during the read can hide another one:
    // https://man7.org/linux/man-pages/man5/proc_tid_children.5.html
    if now.is_empty() { look() } else { now }
}

/// Waits for each process that [`listed`] gives to end, and ends each one that
/// outlives the wait, by SIGTERM and then by SIGKILL. Gives each one that outlived it.
/// A process that joins the list after SIGTERM gets SIGKILL alone. The threads of
/// Python run during each wait.
pub fn end(py: Python<'_>) -> Vec<Left> {
    py.detach(|| {
        let outlived = still_alive_after(WAIT);
        if outlived.is_empty() {
            return Vec::new();
        }
        let own = command(pid());
        let left = outlived
            .iter()
            .map(|&pid| Left {
                pid,
                name: named(pid, &command(pid), &own),
            })
            .collect();
        for pid in outlived {
            signal(pid, libc::SIGTERM);
        }
        let mut still = still_alive_after(WAIT);
        let limit = Instant::now() + WAIT;
        // Each list can show a process whose parent the last round ended.
        while !still.is_empty() && Instant::now() < limit {
            for pid in still {
                signal(pid, libc::SIGKILL);
            }
            sleep(PAUSE);
            still = alive();
        }
        left
    })
}

/// Waits until no process that [`listed`] gives is alive, for at most `limit`, and
/// gives each one that still is.
fn still_alive_after(limit: Duration) -> Vec<libc::pid_t> {
    let limit = Instant::now() + limit;
    loop {
        let pids = alive();
        if pids.is_empty() || Instant::now() >= limit {
            return pids;
        }
        sleep(PAUSE);
    }
}

/// The words of the processes in `left`, where `by_load` are the pids of those
/// that were alive just after the load of `module`.
pub fn words(left: &[Left], module: &str, by_load: &[libc::pid_t]) -> String {
    let (load, case): (Vec<&Left>, Vec<&Left>) =
        left.iter().partition(|left| by_load.contains(&left.pid));
    [
        clause(&format!("the load of {module}"), " in the case", &load),
        clause("the case", "", &case),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join("; ")
}

/// Says that `subject` left the processes in `left` alive, if there are any.
fn clause(subject: &str, place: &str, left: &[&Left]) -> Option<String> {
    let (what, end) = match left.len() {
        0 => return None,
        1 => ("a process".to_owned(), "which is ended"),
        many => (format!("{many} processes"), "which are ended"),
    };
    let names: Vec<&str> = left.iter().map(|left| left.name.as_str()).collect();
    Some(format!(
        "{subject} left {what} alive{place} ({}), {end}",
        names.join("; ")
    ))
}

/// The name of the process `pid` whose command is `command`, which is empty when it
/// has none that purba can read. A fork that ran no other program has the command
/// of this process, `own`.
fn named(pid: libc::pid_t, command: &str, own: &str) -> String {
    if command.is_empty() {
        format!("pid {pid}")
    } else if command == own {
        format!("pid {pid}: a fork of the case's process")
    } else {
        format!("pid {pid}: {command}")
    }
}

/// `arguments` with a space between each two, and with none at the end, where a
/// program that writes a title over its arguments leaves empty ones.
fn spaced<'a>(arguments: impl Iterator<Item = &'a [u8]>) -> String {
    arguments
        .map(String::from_utf8_lossy)
        .collect::<Vec<_>>()
        .join(" ")
        .trim_end()
        .to_owned()
}

/// Each child of this process, and each process below it that purba adopted, with each
/// one that ended and that nothing waited for.
#[cfg(target_os = "linux")]
fn listed() -> Vec<libc::pid_t> {
    let own = pid();
    let mut pids = children_of(own);
    // purba adopts a child of a process that ends as that process ends, so the second
    // list holds each one that the first one came too early for.
    let mark = Some(own.to_string());
    let others = children_of(purba()).into_iter();
    pids.extend(others.filter(|&pid| pid != own && mark_of(pid) == mark));
    pids
}

/// Each child of the process `pid`. It is empty when the kernel lists no children, as
/// one built without `CONFIG_PROC_CHILDREN` does.
#[cfg(target_os = "linux")]
fn children_of(pid: libc::pid_t) -> Vec<libc::pid_t> {
    let Ok(tasks) = std::fs::read_dir(format!("/proc/{pid}/task")) else {
        return Vec::new();
    };
    tasks
        .flatten()
        .filter_map(|task| std::fs::read_to_string(task.path().join("children")).ok())
        .flat_map(|pids| {
            pids.split_ascii_whitespace()
                .filter_map(|pid| pid.parse().ok())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Whether the process `pid` has not ended. The state follows the name of the
/// program, which can hold a `)` itself, and which can be no UTF-8:
/// <https://man7.org/linux/man-pages/man5/proc_pid_stat.5.html>
#[cfg(target_os = "linux")]
fn runs(pid: libc::pid_t) -> bool {
    let stat = std::fs::read(format!("/proc/{pid}/stat")).unwrap_or_default();
    let state = stat.rsplit(|&byte| byte == b')').next();
    matches!(state, Some([b' ', state, ..]) if !b"ZX".contains(state))
}

/// The arguments that the process `pid` shows now, or nothing when it ended or
/// shows none.
#[cfg(target_os = "linux")]
fn command(pid: libc::pid_t) -> String {
    let bytes = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
    spaced(bytes.split(|&byte| byte == 0))
}

/// Each child of this process, with each one that ended and that nothing waited
/// for. `proc_listchildpids` gives how many pids it wrote, as `libproc.c` L87-L97
/// in `libsyscall/wrappers/libproc` says:
/// <https://github.com/apple-oss-distributions/xnu/tree/ac9718fb>
#[cfg(target_os = "macos")]
fn listed() -> Vec<libc::pid_t> {
    let mut pids: Vec<libc::pid_t> = vec![0; 64];
    loop {
        let size = libc::c_int::try_from(size_of_val(pids.as_slice())).unwrap_or(libc::c_int::MAX);
        // SAFETY: the call writes at most `size` bytes, the length of `pids`.
        let held = unsafe { libc::proc_listchildpids(pid(), pids.as_mut_ptr().cast(), size) };
        let held = usize::try_from(held).unwrap_or(0);
        if held < pids.len() {
            pids.truncate(held);
            return pids;
        }
        pids.resize(pids.len() * 2, 0);
    }
}

/// The arguments that the process `pid` shows now, or nothing when the kernel does not
/// give them. The buffer holds the most that a process can have. In a smaller one, the
/// kernel can put the end of what does not fit, which holds the environment:
/// <https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/bsd/kern/kern_sysctl.c#L1702>
#[cfg(target_os = "macos")]
fn command(pid: libc::pid_t) -> String {
    let read = |mut name: [libc::c_int; 3], words, buffer: *mut libc::c_void, size: &mut usize| {
        // SAFETY: `name` holds at least `words` integers, and the call writes at most
        // `size` bytes, the length of `buffer`.
        unsafe {
            libc::sysctl(
                name.as_mut_ptr(),
                words,
                buffer,
                size,
                std::ptr::null_mut(),
                0,
            ) == 0
        }
    };
    let mut most: libc::c_int = 0;
    let mut size = size_of_val(&most);
    let name = [libc::CTL_KERN, libc::KERN_ARGMAX, 0];
    if !read(name, 2, (&raw mut most).cast(), &mut size) {
        return String::new();
    }
    let mut bytes = vec![0; usize::try_from(most).unwrap_or(0)];
    let mut size = bytes.len();
    let name = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
    if !read(name, 3, bytes.as_mut_ptr().cast(), &mut size) {
        return String::new();
    }
    bytes.truncate(size);
    of_procargs(&bytes)
}

/// The arguments in what `KERN_PROCARGS2` gives: their number, the path of the
/// program, NULs up to a multiple of 8 bytes, and then each argument and each
/// variable of the environment with a NUL after it:
/// <https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/bsd/kern/kern_exec.c#L6742>
/// For a program that hides its arguments, the kernel gives the path again after 2 NULs:
/// <https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/bsd/kern/kern_sysctl.c#L1370>
#[cfg(any(target_os = "macos", test))]
fn of_procargs(bytes: &[u8]) -> String {
    let Some((count, rest)) = bytes.split_first_chunk() else {
        return String::new();
    };
    let count = usize::try_from(i32::from_ne_bytes(*count)).unwrap_or(0);
    let path = rest
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(rest.len());
    let nuls = rest[path..].iter().take_while(|&&byte| byte == 0).count();
    let hidden = count == 1 && nuls == 2 && rest[path + 2..].starts_with(&rest[..path]);
    let start = if hidden {
        path + 2
    } else {
        (path + nuls).min((path + 1).next_multiple_of(8))
    };
    let arguments = rest.get(start..).unwrap_or_default();
    spaced(arguments.split(|&byte| byte == 0).take(count))
}

#[cfg(test)]
mod tests {
    use std::process::Command;
    use std::time::{Duration, Instant};

    use super::{named, of_procargs, spaced};

    #[test]
    fn the_arguments_of_a_process_on_macos_leave_out_its_path_and_its_environment() {
        let given = |strings: &[u8]| [&2_i32.to_ne_bytes(), strings].concat();
        let one = |strings: &[u8]| [&1_i32.to_ne_bytes(), strings].concat();

        assert_eq!(
            of_procargs(&given(b"/bin/sleep\0\0\0\0\0\0sleep\x0020\0HOME=/root\0")),
            "sleep 20",
            "only the arguments show, since a variable of the environment can hold a secret"
        );
        assert_eq!(
            of_procargs(&given(b"/bin/sleep\0\0\0\0\0\0\x0020\0HOME=/root\0")),
            " 20",
            "an empty first argument is no padding of the path"
        );
        assert_eq!(
            of_procargs(&given(b"/bin/cat\0\0\0\0\0\0\0\0cat\0-\0HOME=/root\0")),
            "cat -",
            "a path of 8 bytes gets 7 bytes of padding after its NUL"
        );
        assert_eq!(
            of_procargs(&one(b"/usr/bin/x\0\0/usr/bin/x\0")),
            "/usr/bin/x",
            "a program that hides its arguments has 2 NULs after its path"
        );
        assert_eq!(
            of_procargs(&one(b"/bin/ls\0\0/bin/ls\0")),
            "/bin/ls",
            "a path of 7 bytes needs no padding, so its second NUL is no empty argument"
        );
        assert_eq!(
            of_procargs(&one(b"/bin/ls\0\0HOME=/root\0")),
            "",
            "a program with one empty argument does not hide its arguments"
        );
        assert_eq!(of_procargs(b"\x01"), "", "a cut answer gives no argument");
    }

    #[test]
    fn a_child_that_runs_no_more_has_its_status() {
        for round in 0..200 {
            let mut child = Command::new("sleep")
                .arg("20")
                .spawn()
                .expect("a sleep starts");
            let pid = libc::pid_t::try_from(child.id()).expect("a pid fits");
            assert!(super::runs(pid), "round {round}: the sleep runs");
            child.kill().expect("the sleep takes the signal");
            let limit = Instant::now() + Duration::from_secs(10);
            while super::runs(pid) {
                assert!(Instant::now() < limit, "round {round}: the sleep ends");
            }
            let status = child.try_wait().expect("nothing took the status");
            assert!(status.is_some(), "round {round}: a wait gives the status");
        }
    }

    #[test]
    fn a_command_that_a_program_padded_ends_with_its_last_word() {
        let padded = b"worker: idle\0\0\0\0";

        assert_eq!(
            spaced(padded.split(|&byte| byte == 0)),
            "worker: idle",
            "a program that writes a title over its arguments fills the rest with NULs"
        );
    }

    #[test]
    fn only_a_process_with_the_command_of_the_case_is_named_a_fork() {
        assert_eq!(
            named(7, "purba test_x.py", "purba test_x.py"),
            "pid 7: a fork of the case's process",
            "a fork that ran no other program has the command of its parent"
        );
        assert_eq!(
            named(7, "", "purba test_x.py"),
            "pid 7",
            "a process whose command purba cannot read can be any program"
        );
    }
}
