//! The clock of each process that has a time limit. The guard turns it, and the
//! processes of the run share it on the page of the guard.
//!
//! `docs/decisions/purba-waits-in-one-loop-and-the-guard-holds-the-clock.md`

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::SeqCst};

use purba_config::Seconds;

/// The time between two turns of a clock, in milliseconds. The guard counts the turns,
/// and reads no clock, since a clock goes on while a Ctrl-Z holds the run.
pub const TURN: libc::c_int = 100;

/// The turns of a second.
const SECOND: u32 = 10;

/// The turns from the ask to SIGKILL, which take 10 s.
const GRACE: u32 = 10 * SECOND;

/// The signal that asks a process to stop.
pub const ASK: libc::c_int = libc::SIGUSR1;

/// What a clock measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timed {
    /// The load of a module in its zygote.
    Load,
    /// The end of a zygote, as Python runs the `atexit` functions of its module.
    End,
    /// The process of a test or of a replay.
    Test,
    /// The process that reads one expectation alone.
    Reader,
    /// One call of a method of a shared stock. purba asks one stock at a time.
    Stock,
}

/// How the time limit stopped a process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stopped {
    /// The limit, in seconds.
    pub limit: u32,
    /// The process went on when the guard asked it to stop, so the guard killed it.
    pub killed: bool,
    /// An interrupt reached the run before the limit.
    pub interrupted: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd)]
enum Stage {
    /// No limit holds.
    Off = 0,
    Runs = 1,
    /// The guard asked the process to stop, and counts the turns to SIGKILL.
    Asked = 2,
    /// The guard asked, and no SIGKILL comes.
    Ended = 3,
    Killed = 4,
}

/// One value of a clock. Each change replaces it whole, and only the value that it read.
/// So the guard never marks a process that started meanwhile.
#[derive(Clone, Copy)]
struct Face {
    pid: libc::pid_t,
    stage: Stage,
    interrupted: bool,
    /// The turns left in this stage.
    left: u32,
}

const LEFT_BITS: u32 = 28;
const MOST: u32 = (1 << LEFT_BITS) - 1;

impl Face {
    fn pack(self) -> u64 {
        let state = self.left.min(MOST)
            | u32::from(self.interrupted) << LEFT_BITS
            | (self.stage as u32) << (LEFT_BITS + 1);
        u64::from(self.pid.unsigned_abs()) << 32 | u64::from(state)
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "each half of the word is one number of 32 bits"
    )]
    const fn of(packed: u64) -> Self {
        let state = packed as u32;
        Self {
            pid: (packed >> 32) as libc::pid_t,
            stage: match state >> (LEFT_BITS + 1) {
                1 => Stage::Runs,
                2 => Stage::Asked,
                3 => Stage::Ended,
                4 => Stage::Killed,
                _ => Stage::Off,
            },
            interrupted: state >> LEFT_BITS & 1 == 1,
            left: state & MOST,
        }
    }

    /// The face of the process `pid` as its `limit` starts.
    const fn runs(pid: libc::pid_t, limit: Seconds) -> Self {
        Self {
            pid,
            stage: Stage::Runs,
            interrupted: false,
            // The first turn can come at once, and one turn more never stops a process early.
            left: limit.get().saturating_mul(SECOND).saturating_add(1),
        }
    }

    /// Whether the guard asked the process to stop.
    fn asked(self) -> bool {
        self.stage > Stage::Runs
    }
}

/// A clock on the page of the guard.
pub struct Clock {
    face: AtomicU64,
    /// The limit, in seconds.
    limit: AtomicU32,
    /// Whether the clock stands still.
    still: AtomicBool,
}

impl Clock {
    pub const fn none() -> Self {
        Self {
            face: AtomicU64::new(0),
            limit: AtomicU32::new(0),
            still: AtomicBool::new(false),
        }
    }

    /// Changes the face, when it is that of the process `pid`.
    fn change(&self, pid: libc::pid_t, to: impl Fn(Face) -> Option<Face>) {
        let _ = self.face.try_update(SeqCst, SeqCst, |packed| {
            let now = Face::of(packed);
            (now.pid == pid).then(|| to(now)).flatten().map(Face::pack)
        });
    }

    /// Starts the clock of the process `pid`, which may run for `limit`. A clock of
    /// `pid` that already asked goes on.
    pub fn start(&self, pid: libc::pid_t, limit: Seconds) {
        if self.asked(pid) {
            return;
        }
        self.still.store(false, SeqCst);
        self.limit.store(limit.get(), SeqCst);
        self.face.store(Face::runs(pid, limit).pack(), SeqCst);
    }

    /// Starts the clock of the process `pid` from the process that forked it, unless `pid`
    /// did so itself. The fork hooks of a module run before `pid` can.
    pub fn start_forked(&self, pid: libc::pid_t, limit: Seconds) {
        let packed = self.face.load(SeqCst);
        let runs = Face::runs(pid, limit).pack();
        if Face::of(packed).pid != pid
            && self
                .face
                .compare_exchange(packed, runs, SeqCst, SeqCst)
                .is_ok()
        {
            self.limit.store(limit.get(), SeqCst);
        }
    }

    /// Ends the limit of the process `pid`. What the guard asked stays for [`Clock::take`],
    /// and no SIGKILL comes.
    pub fn end(&self, pid: libc::pid_t) {
        self.change(pid, |now| {
            let stage = match now.stage {
                Stage::Runs => Stage::Off,
                Stage::Asked => Stage::Ended,
                _ => return None,
            };
            Some(Face { stage, ..now })
        });
    }

    /// Whether the guard asked the process `pid` to stop.
    pub fn asked(&self, pid: libc::pid_t) -> bool {
        let now = Face::of(self.face.load(SeqCst));
        now.pid == pid && now.asked()
    }

    /// Lets the clock of the process `pid` stand still, or run on.
    pub fn hold(&self, pid: libc::pid_t, still: bool) {
        if Face::of(self.face.load(SeqCst)).pid == pid {
            self.still.store(still, SeqCst);
        }
    }

    /// Takes what the limit did, once the process, or its load, ended.
    pub fn take(&self) -> Option<Stopped> {
        let was = Face::of(self.face.swap(0, SeqCst));
        // A process that was killed as it held its clock left it so.
        self.still.store(false, SeqCst);
        was.asked().then(|| Stopped {
            limit: self.limit.load(SeqCst),
            killed: was.stage == Stage::Killed,
            interrupted: was.interrupted,
        })
    }

    /// One turn, which the guard makes. It gives the process that the guard signals now, and
    /// the signal. `interrupted` says whether an interrupt reached the run.
    pub fn turn(&self, interrupted: bool) -> Option<(libc::pid_t, libc::c_int)> {
        let packed = self.face.load(SeqCst);
        let now = Face::of(packed);
        if self.still.load(SeqCst) || !matches!(now.stage, Stage::Runs | Stage::Asked) {
            return None;
        }
        let left = now.left - 1;
        let (next, signum) = match now.stage {
            _ if left > 0 => (Face { left, ..now }, None),
            Stage::Runs => {
                let asked = Face {
                    stage: Stage::Asked,
                    interrupted,
                    left: GRACE,
                    ..now
                };
                (asked, Some(ASK))
            }
            _ => {
                let stage = Stage::Killed;
                (Face { stage, ..now }, Some(libc::SIGKILL))
            }
        };
        self.face
            .compare_exchange(packed, next.pack(), SeqCst, SeqCst)
            .ok()?;
        signum.map(|signum| (now.pid, signum))
    }
}

#[cfg(test)]
mod tests {
    use purba_config::Seconds;

    use super::{ASK, Clock, Stopped};

    /// Each signal that the guard sends in `turns` turns: the turn, the pid and the signal.
    /// A turn takes 100 ms.
    fn sent(clock: &Clock, turns: u32) -> Vec<(u32, libc::pid_t, libc::c_int)> {
        (1..=turns)
            .filter_map(|turn| {
                let (pid, signum) = clock.turn(false)?;
                Some((turn, pid, signum))
            })
            .collect()
    }

    /// The clock of the process 11, whose limit is 2 seconds.
    fn started() -> Clock {
        let clock = Clock::none();
        clock.start(11, Seconds::new(2));
        clock
    }

    #[test]
    fn a_process_past_its_limit_gets_the_ask_and_a_sigkill_10_seconds_later() {
        let clock = started();

        // The first turn can come right after the start, so only 21 turns take 2 s.
        assert_eq!(
            sent(&clock, 1_000),
            [(21, 11, ASK), (121, 11, libc::SIGKILL)]
        );
        assert_eq!(
            clock.take(),
            Some(Stopped {
                limit: 2,
                killed: true,
                interrupted: false
            })
        );
        assert_eq!(clock.take(), None, "purba hears of each stop once");
    }

    #[test]
    fn a_process_that_ends_before_its_limit_gets_no_signal() {
        let clock = started();

        assert_eq!(sent(&clock, 20), []);
        clock.end(11);

        assert_eq!(sent(&clock, 1_000), []);
        assert_eq!(clock.take(), None);
    }

    #[test]
    fn a_process_reads_after_its_end_whether_the_ask_came_first() {
        for (turns, asked) in [(20, false), (21, true)] {
            let clock = started();
            let _ = sent(&clock, turns);

            clock.end(11);

            assert_eq!(clock.asked(11), asked, "{turns} turns");
            assert_eq!(sent(&clock, 1_000), [], "{turns} turns");
            assert_eq!(clock.asked(11), asked, "no turn changes it after the end");
        }
    }

    #[test]
    fn a_process_that_ends_after_the_ask_gets_no_sigkill() {
        let clock = started();

        assert_eq!(sent(&clock, 120), [(21, 11, ASK)]);
        clock.end(11);

        assert_eq!(sent(&clock, 1_000), []);
        assert_eq!(
            clock.take(),
            Some(Stopped {
                limit: 2,
                killed: false,
                interrupted: false
            })
        );
    }

    #[test]
    fn a_clock_that_stands_still_counts_no_turn() {
        let clock = started();

        assert_eq!(sent(&clock, 20), []);
        clock.hold(11, true);
        assert_eq!(sent(&clock, 1_000), []);
        clock.hold(11, false);

        assert_eq!(sent(&clock, 1), [(1, 11, ASK)]);
    }

    #[test]
    fn a_process_that_died_as_its_clock_stood_still_leaves_the_next_clock_running() {
        let clock = started();
        clock.hold(11, true);
        assert_eq!(clock.take(), None);

        clock.start_forked(12, Seconds::new(2));

        assert_eq!(sent(&clock, 21), [(21, 12, ASK)]);
    }

    #[test]
    fn a_process_that_ended_changes_nothing_on_the_clock_of_the_next() {
        let clock = started();
        clock.start(12, Seconds::new(2));

        clock.end(11);
        clock.hold(11, true);

        assert_eq!(sent(&clock, 21), [(21, 12, ASK)]);
        assert!(!clock.asked(11), "the guard asked the process 12 alone");
        assert!(clock.asked(12));
    }

    #[test]
    fn a_process_and_the_one_that_forked_it_start_one_clock() {
        let clock = started();
        assert_eq!(sent(&clock, 15), []);

        clock.start_forked(11, Seconds::new(2));

        assert_eq!(sent(&clock, 6), [(6, 11, ASK)]);
    }

    #[test]
    fn a_second_start_gives_a_process_its_whole_limit_until_the_ask() {
        let clock = started();
        assert_eq!(sent(&clock, 15), []);

        clock.start(11, Seconds::new(1));
        assert_eq!(sent(&clock, 11), [(11, 11, ASK)]);
        clock.start(11, Seconds::new(1));

        assert_eq!(sent(&clock, 100), [(100, 11, libc::SIGKILL)]);
    }

    #[test]
    fn an_interrupt_counts_when_it_comes_before_the_limit() {
        let stopped = |before, after| {
            let clock = started();
            for turn in 1..=121 {
                clock.turn(if turn <= 21 { before } else { after });
            }
            clock.take().map(|stopped| stopped.interrupted)
        };

        assert_eq!(stopped(true, true), Some(true));
        assert_eq!(stopped(false, true), Some(false), "it came after the ask");
    }
}
