//! Prototype only: what purba does with a process that a module's load leaves
//! alive. `PURBA_PROTO_LOAD` picks a candidate:
//!
//! - `main` (or unset): today.
//! - `nothing`: the zygote sees nothing; each case's process checks its own
//!   children, as the record of a child left alive says.
//! - `share`: the tests share the process; each zygote checks its children at
//!   its end, prints the breach of the load on stderr, and ends them.
//!   `PURBA_PROTO_LOAD_ATEXIT=first` runs the zygote's `atexit` functions before
//!   that check.
//! - `each`: a child alive after the load makes each test load the module; the
//!   first zygote ends its children before its `atexit` functions.
//! - `refuse`: a child alive after the load is a project error of the module.
//!
//! Every mode but `main` checks each case's children.
//! `PURBA_PROTO_LOAD_LINE=load` makes a case's line name the load of its
//! module for each child alive just after the case's process loaded it.

use std::time::{Duration, Instant};

/// The candidate that `PURBA_PROTO_LOAD` names.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Main,
    Nothing,
    Share,
    Each,
    Refuse,
}

pub(crate) fn mode() -> Mode {
    match std::env::var("PURBA_PROTO_LOAD").as_deref() {
        Ok("nothing") => Mode::Nothing,
        Ok("share") => Mode::Share,
        Ok("each") => Mode::Each,
        Ok("refuse") => Mode::Refuse,
        Ok("main") => Mode::Main,
        _ => Mode::Each,
    }
}

/// Whether the zygote sees the processes of its load.
pub(crate) fn zygote_sees() -> bool {
    matches!(mode(), Mode::Share | Mode::Each | Mode::Refuse)
}

/// Whether a case's process checks its children.
pub(crate) fn case_checks() -> bool {
    mode() != Mode::Main
}

/// Whether the zygote of `share` runs its `atexit` functions before its check.
pub(crate) fn atexit_first() -> bool {
    std::env::var("PURBA_PROTO_LOAD_ATEXIT").as_deref() == Ok("first")
}

/// Makes this process a subreaper, so that a double fork becomes its child.
pub(crate) fn subreaper() {
    // SAFETY: `PR_SET_CHILD_SUBREAPER` takes one integer, and changes only this process.
    #[cfg(target_os = "linux")]
    unsafe {
        libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0);
    }
}

/// Each child of this process that is alive. A child that ended is reaped.
fn alive() -> Vec<libc::pid_t> {
    let mut pids = Vec::new();
    let Ok(tasks) = std::fs::read_dir("/proc/self/task") else {
        return pids;
    };
    for task in tasks.flatten() {
        let Ok(text) = std::fs::read_to_string(task.path().join("children")) else {
            continue;
        };
        for pid in text.split_whitespace().filter_map(|pid| pid.parse().ok()) {
            if !pids.contains(&pid) {
                pids.push(pid);
            }
        }
    }
    pids.retain(|&pid| !ended(pid));
    pids
}

/// Whether `pid` ended. A zombie is reaped.
fn ended(pid: libc::pid_t) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return true;
    };
    let state = stat
        .rsplit_once(')')
        .and_then(|(_, rest)| rest.trim_start().chars().next());
    if state == Some('Z') {
        // SAFETY: `pid` is a child of this process, and `waitpid` writes nothing.
        unsafe { libc::waitpid(pid, std::ptr::null_mut(), libc::WNOHANG) };
        return true;
    }
    false
}

/// Waits at most `limit` for each child to end, and gives each one still alive.
fn wait_for(limit: Duration) -> Vec<libc::pid_t> {
    let start = Instant::now();
    loop {
        let pids = alive();
        if pids.is_empty() || start.elapsed() >= limit {
            return pids;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Whether a child of this process is alive after a wait of 100 ms.
pub(crate) fn left_alive() -> bool {
    !wait_for(WAIT).is_empty()
}

const WAIT: Duration = Duration::from_millis(100);

/// The command of `pid`, its arguments split by spaces.
fn command(pid: &str) -> String {
    std::fs::read(format!("/proc/{pid}/cmdline"))
        .map(|bytes| {
            bytes
                .split(|byte| *byte == 0)
                .filter(|part| !part.is_empty())
                .map(String::from_utf8_lossy)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

/// Each child alive just after a case's process loaded its module.
pub(crate) fn listed() -> Vec<libc::pid_t> {
    alive()
}

/// Whether a case's line names the load that started a child:
/// `PURBA_PROTO_LOAD_LINE=load`.
pub(crate) fn names_load() -> bool {
    std::env::var("PURBA_PROTO_LOAD_LINE").as_deref() != Ok("case")
}

/// The name of each child in `pids`: its pid and its command.
fn names(pids: &[libc::pid_t], whose: &str) -> Vec<String> {
    let own = command("self");
    pids.iter()
        .map(|pid| match command(&pid.to_string()) {
            line if line.is_empty() || line == own => {
                format!("pid {pid}: a fork of {whose}'s process")
            }
            line => format!("pid {pid}: {line}"),
        })
        .collect()
}

/// The line of a breach of `subject`, for the children that `names` names.
fn line(subject: &str, names: &[String], place: &str) -> String {
    let what = if names.len() == 1 {
        "a process"
    } else {
        "processes"
    };
    format!(
        "[process-left-alive] {subject} left {what} alive{place} ({}), which is ended",
        names.join("; ")
    )
}

/// The check of a case whose process loaded its module: as `check`, but a
/// child in `from_load` gets a line that names the load of `module`.
pub(crate) fn check_case(from_load: &[libc::pid_t], module: &str) -> Vec<String> {
    let left = wait_for(WAIT);
    if left.is_empty() {
        return Vec::new();
    }
    let (load, case): (Vec<_>, Vec<_>) = left.iter().partition(|pid| from_load.contains(pid));
    let mut lines = Vec::new();
    if !load.is_empty() {
        let subject = format!("the load of {module}");
        lines.push(line(&subject, &names(&load, "the case"), " in the case"));
    }
    if !case.is_empty() {
        lines.push(line("the case", &names(&case, "the case"), ""));
    }
    end(&left);
    lines
}

/// The check: waits 100 ms for each child to end, then ends each child still
/// alive by SIGTERM, a wait of 100 ms, then SIGKILL to each one alive, a new
/// one too. Gives the line of the breach of `whose`, when a child was alive.
pub(crate) fn check(whose: &str) -> Option<String> {
    let left = wait_for(WAIT);
    if left.is_empty() {
        return None;
    }
    let named = names(&left, whose);
    end(&left);
    Some(line(whose, &named, ""))
}

/// Ends each child in `left` by SIGTERM, a wait of 100 ms, then SIGKILL to
/// each one alive, a new one too.
fn end(left: &[libc::pid_t]) {
    for &pid in left {
        // SAFETY: `pid` is a child of this process.
        unsafe { libc::kill(pid, libc::SIGTERM) };
    }
    let start = Instant::now();
    let mut still = wait_for(WAIT);
    while !still.is_empty() && start.elapsed() < WAIT * 3 {
        for &pid in &still {
            // SAFETY: `pid` is a child of this process.
            unsafe { libc::kill(pid, libc::SIGKILL) };
        }
        std::thread::sleep(Duration::from_millis(2));
        still = alive();
    }
}
