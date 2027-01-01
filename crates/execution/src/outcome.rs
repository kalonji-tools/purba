//! The outcome of a case, and each reading that purba needs before it. From
//! what a child of the zygote sent, [`first`] and [`Reading::gave`] name the
//! next expectation that a replay reads, alone or in order, or give the
//! outcome. This module reads no Python and starts no process, so its caller
//! makes each reading.

use std::ops::RangeInclusive;

use purba_assertion::{Reads, Verdict};
use purba_errors::Shown;

use crate::facts::{Called, Expectation, Facts, Found, How, Line, Step};
use crate::limit::Past;
use crate::process::{gone, lost};
use crate::run::Marks;
use crate::{Error, ErrorKind, Kind, Quote, SUPPRESSIBLE, Suppressed, Warning};

/// What a child of the zygote sent, up to its end: the facts of a test, what a
/// replay read, the zygote's refusal to fork it or its word that a wait
/// of the module took it, each error that it sent or that a frame held, whether
/// the first interrupt landed in it, whether purba saw that interrupt arrive as
/// it ran, and each line beside the outcome.
/// Its end is the wait status of the child, or the wait status of the module's
/// process, which ended first.
#[derive(Debug)]
pub struct Sent {
    pub facts: Option<Facts>,
    pub found: Option<Found>,
    pub refused: Option<String>,
    pub taken: bool,
    pub errors: Vec<Error>,
    pub landed: bool,
    pub arrived: bool,
    pub lines: Vec<Line>,
    pub end: Result<libc::c_int, libc::c_int>,
    /// What the time limit did to the child, or to a reader of it.
    pub past: Option<Past>,
}

impl Sent {
    /// What a child that sent nothing before its `end` gave.
    pub const fn nothing(end: Result<libc::c_int, libc::c_int>) -> Self {
        Self {
            facts: None,
            found: None,
            refused: None,
            taken: false,
            errors: Vec::new(),
            landed: false,
            arrived: false,
            lines: Vec::new(),
            end,
            past: None,
        }
    }
}

/// What purba does next for a case.
#[derive(Debug)]
pub enum Next<'a> {
    /// It makes the reading, and hands what came back to `Reading::gave`.
    Read(Box<Reading<'a>>),
    /// It hands on the outcome.
    Decided(Decided),
}

/// A case that waits for a replay to read one of its expectations.
#[derive(Debug)]
pub struct Reading<'a> {
    case: Case,
    /// The place of the expectation among those of the facts.
    at: usize,
    /// Whether this is an extra run, and no replay that the case owes.
    extra: bool,
    /// The index of the expectation in the module.
    pub index: usize,
    pub text: String,
    pub reads: Reads,
    marks: &'a Marks<'a>,
}

/// What each extra run reads. When two readings of an expectation differ,
/// these runs tell a test that does not repeat from an expectation that
/// changes what the next one reads. The decision:
/// `docs/decisions/a-test-that-does-not-repeat-is-a-breach-of-its-case.md`
const EXTRA: [Reads; 6] = [
    Reads::InOrder,
    Reads::Alone,
    Reads::Alone,
    Reads::InOrder,
    Reads::InOrder,
    Reads::Alone,
];

/// What the case of a test with `marks` needs next, after its process sent
/// `sent`.
pub fn first<'a>(sent: Sent, marks: &'a Marks<'a>) -> Next<'a> {
    let mut case = Case {
        facts: sent.facts,
        errors: sent.errors,
        landed: sent.landed,
        arrived: sent.arrived,
        end: sent.end,
        refusal: None,
        alone: Vec::new(),
        extra: Vec::new(),
        lines: sent.lines,
        past: sent.past,
    };
    if case.facts.is_none() && case.errors.is_empty() && sent.taken {
        case.errors.push(Error::project(REAPED.to_owned()));
    }
    case.next(0, marks, || None)
}

impl<'a> Reading<'a> {
    /// What the case needs next, after the replay that read the expectation
    /// sent `sent`.
    ///
    /// What the time limit did to the replay always counts. Beside it, the first of
    /// these counts: an internal error, an interrupt, a project error, then, in a replay
    /// within its limit, what it read or what kept that away. A replay that ended with no
    /// word of what it read counts as one that raised. When no reading is left, `after` gives
    /// a last line of the case.
    pub fn gave(self, mut sent: Sent, after: impl FnOnce() -> Option<Line>) -> Next<'a> {
        let Self {
            mut case,
            at,
            extra,
            text,
            marks,
            ..
        } = self;
        case.adds(std::mem::take(&mut sent.lines));
        case.past = sent.past.take();
        let error = sent.errors.pop();
        let decided = error.is_some() || sent.arrived || case.past.is_some();
        case.errors.extend(error);
        case.landed |= sent.arrived;
        if !decided {
            let found = match (sent.taken, sent.refused, sent.found, sent.end) {
                (true, _, Some(found), _) | (false, None, Some(found), _) => Ok(found),
                (true, _, None, _) => Err(Refusal::Taken(text)),
                (false, Some(refused), _, _) => Err(Refusal::Fork(refused)),
                (false, None, None, Ok(_)) => Ok(Found::Raises(None)),
                (false, None, None, Err(status)) => Err(Refusal::End(status)),
            };
            match found {
                Ok(found) if extra => case.judge(at, found),
                Ok(found) => case.alone.push((at, found)),
                Err(refusal) => case.refusal = Some(refusal),
            }
        }
        case.next(if extra { usize::MAX } else { at + 1 }, marks, after)
    }
}

/// The project error of a test whose process a wait of its module took before
/// the process sent its facts or an error.
const REAPED: &str = "[reaped] a wait in the module took the test's process that purba forked; \
                      leave purba's children unwaited";

/// What a case met: its facts, and what the test's process, its replays and
/// purba's process saw besides them.
#[derive(Debug)]
struct Case {
    /// The facts, when the test's call ran.
    facts: Option<Facts>,
    /// Each error that the case met, in the order that purba read it: the
    /// step's own error, a panic that the hook noted, a frame that holds no
    /// message, the error of a replay.
    errors: Vec<Error>,
    /// The first interrupt landed in the test's step, or arrived during its
    /// replays.
    landed: bool,
    /// An interrupt arrived as the case ran.
    arrived: bool,
    /// The wait status of the test's process, or `Err` with the wait status of
    /// the module's process when it ended first.
    end: Result<libc::c_int, libc::c_int>,
    /// Why no replay read a later expectation alone, when purba's process
    /// refused one.
    refusal: Option<Refusal>,
    /// What each replay that the case owed read, beside the place of its
    /// expectation among those of the facts.
    alone: Vec<(usize, Found)>,
    /// What each extra run read.
    extra: Vec<Found>,
    /// Each line beside the outcome, in the order that purba read it.
    lines: Vec<Line>,
    /// What the time limit did to a process of the case.
    past: Option<Past>,
}

/// Why no replay read an expectation alone: the zygote could not fork it, the
/// module's process ended before its verdict, or a wait of the module took it
/// before its verdict.
#[derive(Debug)]
enum Refusal {
    /// The words of the zygote's refusal to fork it.
    Fork(String),
    /// The wait status of the module's process.
    End(libc::c_int),
    /// The text of the expectation of the replay that the wait took.
    Taken(String),
}

impl Refusal {
    /// The words of the refusal.
    fn words(&self) -> String {
        match self {
            Self::Fork(words) => words.clone(),
            Self::End(status) => gone(*status),
            Self::Taken(text) => format!(
                "[reaped] a wait in the module took the process that purba forked to read {text} \
                 alone; leave purba's children unwaited"
            ),
        }
    }
}

impl Case {
    /// Adds the `lines` of a replay. A line of what it left goes when an earlier
    /// process of the case left the same kind: one change of the test mends both.
    fn adds(&mut self, lines: Vec<Line>) {
        const LEFT: [&str; 4] = [
            "process-left-alive",
            "task-left-pending",
            "temporary-directory-left",
            "file-changed-in-tree",
        ];
        // A task that ends near the return of the test raises in one run, and is pending in
        // another.
        let kind = |line: &Line| match line.check.as_deref() {
            Some("task-raised") => Some("task-left-pending"),
            check => LEFT.into_iter().find(|left| check == Some(*left)),
        };
        // One replay can leave several tasks.
        let before = self.lines.len();
        for line in lines {
            let left = kind(&line);
            let mut earlier = self.lines.iter_mut().take(before);
            let known = earlier.find(|known| left.is_some() && kind(known) == left);
            match known {
                Some(known) => known.ends_replays |= line.ends_replays,
                None => self.lines.push(line),
            }
        }
    }

    /// The next expectation that a replay must read alone, from the place
    /// `from` on, then the next extra run, or the outcome when none is left or
    /// something ended the readings.
    fn next<'a>(
        mut self,
        from: usize,
        marks: &'a Marks<'a>,
        after: impl FnOnce() -> Option<Line>,
    ) -> Next<'a> {
        let owed = self
            .facts
            .iter()
            .filter(|_| !self.ends_the_readings())
            .flat_map(|facts| facts.expectations.iter().enumerate().skip(from))
            .find(|(_, expectation)| expectation.replay)
            .map(|(at, _)| (at, false, Reads::Alone));
        let asked = owed.or_else(|| {
            self.extra_run(&marks.suppressions)
                .map(|(at, reads)| (at, true, reads))
        });
        if let (Some((at, extra, reads)), Some(facts)) = (asked, &self.facts) {
            let expectation = &facts.expectations[at];
            return Next::Read(Box::new(Reading {
                at,
                extra,
                index: expectation.index,
                text: expectation.text.clone(),
                reads,
                marks,
                case: self,
            }));
        }
        self.adds(after().into_iter().collect());
        let decided = order(self, &marks.suppressions);
        Next::Decided(Decided {
            own: marked(decided.own, marks.known_failure),
            ..decided
        })
    }

    /// The place of the first expectation whose two readings differ, and what
    /// the next extra run reads. `None` when no two readings differ, when an
    /// earlier step of [`order`] gives the case its line, when each extra run
    /// was made, or when something ended the readings, such as a fork that the
    /// test's own process could not make.
    fn extra_run(&mut self, suppressions: &[(&str, &str)]) -> Option<(usize, Reads)> {
        if self.ends_the_readings() {
            return None;
        }
        self.settle();
        let facts = self.facts.as_ref()?;
        let at = differing(facts)?;
        let reads = *EXTRA.get(self.extra.len())?;
        let decided = above_the_readings(facts, &mut Suppressing::of(suppressions)).is_some();
        (facts.refused.is_none() && !decided).then_some((at, reads))
    }

    /// Puts the verdict of each replay that the case owed into the facts.
    fn settle(&mut self) {
        if let Some(facts) = self.facts.as_mut() {
            for (at, found) in &self.alone {
                facts.expectations[*at].alone = Some(found.verdict());
            }
        }
    }

    /// Judges what the last extra run `found` at the place `at`. When it read
    /// otherwise than the case did in the same way, the case does not repeat.
    /// Then the readings in order stand, and a line beside the outcome names
    /// the breach. An assert that only this run reached is a project error.
    fn judge(&mut self, at: usize, found: Found) {
        let Some(facts) = self.facts.as_mut() else {
            return;
        };
        let expectation = &facts.expectations[at];
        let (Some(held), Some(alone)) = (expectation.in_order, expectation.alone) else {
            return;
        };
        if found == Found::Refused {
            self.errors.push(Error::project(format!(
                "[assert-in-reading] {} {REFUSED_AGAIN}",
                expectation.text
            )));
            return;
        }
        let in_order = if held { Verdict::Holds } else { Verdict::Fails };
        let before = match EXTRA[self.extra.len()] {
            Reads::Alone => alone,
            Reads::InOrder => in_order,
        };
        let repeats = found.verdict() == before;
        self.extra.push(found);
        if repeats {
            return;
        }
        // The first run again that read otherwise than the case did in order.
        let again = self
            .alone
            .iter()
            .filter(|(place, _)| *place == at)
            .map(|(_, found)| found)
            .chain(&self.extra)
            .find(|found| found.verdict() != in_order);
        let line = breach(&expectation.text, held, again, alone);
        self.lines.push(line);
        self.alone.clear();
        for expectation in &mut facts.expectations {
            expectation.alone = None;
        }
    }

    /// Whether purba reads no expectation of the case after what it met: an
    /// error or an interrupt, the end of the module's process, a refusal, or a
    /// line that says so.
    fn ends_the_readings(&self) -> bool {
        !self.errors.is_empty()
            || self.past.is_some()
            || self.landed
            || self.end.is_err()
            || self.refusal.is_some()
            || self.lines.iter().any(|line| line.ends_replays)
    }

    /// The case of a test's process that sent `facts` and met nothing else.
    #[cfg(test)]
    pub(crate) const fn of(facts: Facts) -> Self {
        Self {
            facts: Some(facts),
            errors: Vec::new(),
            landed: false,
            arrived: false,
            end: Ok(0),
            refusal: None,
            alone: Vec::new(),
            extra: Vec::new(),
            lines: Vec::new(),
            past: None,
        }
    }
}

/// The suppressions of a case, and the warnings that they gave.
struct Suppressing<'a> {
    suppressions: &'a [(&'a str, &'a str)],
    warnings: Vec<Warning>,
    judged: bool,
}

impl<'a> Suppressing<'a> {
    /// The `suppressions` of a case, before any gave a warning.
    const fn of(suppressions: &'a [(&'a str, &'a str)]) -> Self {
        Self {
            suppressions,
            warnings: Vec::new(),
            judged: false,
        }
    }

    /// Gives `words`, a fault of `check`, back as a clause of a project error,
    /// or turns it into a warning when a suppression reaches `check`.
    fn clause(&mut self, check: &str, words: &str) -> Option<String> {
        (!self.reaches(check, words)).then(|| format!("[{check}] {words}"))
    }

    /// Whether a suppression reaches `check`. Then `words`, a fault of it, turn
    /// into a warning.
    fn reaches(&mut self, check: &str, words: &str) -> bool {
        let Some((_, reason)) = self
            .suppressions
            .iter()
            .find(|(named, _)| *named == check && SUPPRESSIBLE.contains(named))
        else {
            return false;
        };
        match self
            .warnings
            .iter_mut()
            .find(|warning| warning.check == check)
        {
            Some(warning) => {
                warning.words.push_str("; ");
                warning.words.push_str(words);
            }
            None => self.warnings.push(Warning {
                check: check.to_owned(),
                words: words.to_owned(),
                reason: (*reason).to_owned(),
            }),
        }
        true
    }
}

/// The shape that a fault of a line of a `try` of another shape names.
const ONE_PATH: &str =
    "a try of one path holds one statement and one except SomeError:, with no else and no finally";

/// The rule that a fault of a path breaks.
const RULE: &str = "the lines before the first expectation take one path";

/// The rule that a warning of the test's call breaks.
const WARNS: &str = "a test expects a warning by warns";

/// The faults of the paths of a case and its warnings, each beside the name of
/// its check and whether it lies in a `try` of another shape than one path. A
/// `with` that swallowed a raise lies there when a line that it skipped does.
/// A fault that reached other code lies in no such `try`, and neither does a
/// warning. The faults sort by their lines, and a `with` sorts by its own line.
/// A fault of a line that a `with` skipped, or of a line in the `except` of a
/// `try` of one path, is no fault, unless the test reached other code from that
/// line. What `CPython` ignored in the load is one fault, and so is what it ignored in the
/// case. [`warnings`] says how the warnings join.
fn path_faults(facts: &Facts) -> Vec<(&'static str, String, bool)> {
    let in_another_try = |lines: RangeInclusive<usize>| {
        facts.tries.iter().any(|attempt| {
            attempt.except.is_none()
                && attempt.lines.start() <= lines.end()
                && lines.start() <= attempt.lines.end()
        })
    };
    let explained = |line: usize| {
        facts
            .swallowed
            .iter()
            .any(|swallow| (swallow.skipped..=swallow.last).contains(&line))
            || facts.tries.iter().any(|attempt| {
                attempt
                    .except
                    .as_ref()
                    .is_some_and(|except| except.contains(&line))
            })
    };
    let mut faults: Vec<_> = facts
        .path
        .iter()
        .filter(|fault| fault.reached.is_some() || !explained(fault.line))
        .map(|fault| {
            let what = match fault.how {
                How::DidNotRun => "did not run",
                How::OneWay => "went one way only",
            };
            let words = match &fault.reached {
                Some((at, name)) => format!(
                    "line {} reaches line {at} of {name}, which {what}, and {RULE}",
                    fault.line
                ),
                None => format!("line {} {what}, and {RULE}", fault.line),
            };
            (
                fault.line,
                fault.reached.as_ref().map(|(at, _)| *at),
                words,
                "second-path",
                fault.reached.is_none() && in_another_try(fault.line..=fault.line),
            )
        })
        .chain(
            facts
                .swallowed
                .iter()
                .filter(|swallow| !swallow.piece)
                .map(|swallow| {
                    (
                        swallow.with,
                        None,
                        format!(
                            "the with at line {} swallowed a raise, and line {} did not run",
                            swallow.with, swallow.skipped
                        ),
                        "swallowed-raise",
                        in_another_try(swallow.skipped..=swallow.last),
                    )
                }),
        )
        .chain(warnings(facts))
        .chain(
            facts
                .ignored
                .iter()
                .map(|(line, words)| (*line, None, words.clone(), "ignored-exception", false)),
        )
        .collect();
    faults.sort();
    faults.dedup();
    faults
        .into_iter()
        .map(|(_, _, words, check, hint)| (check, words, hint))
        .collect()
}

/// A fault of the path as [`path_faults`] sorts it: its line, the line that it reached, its
/// words, its check, and whether a `try` of another path may hold it.
type Sorted = (usize, Option<usize>, String, &'static str, bool);

/// The warnings of the load as one fault, first, and the warnings of the case as one fault,
/// at the line of the first. The rule follows the last one that the call of the test led to,
/// since `warns` reaches no fixture: the build sorts at 0, and the undo at `usize::MAX`.
fn warnings(facts: &Facts) -> impl Iterator<Item = Sorted> {
    let fault = |line, words| (line, None, words, "unexpected-warning", false);
    let loaded = (!facts.loaded.is_empty()).then(|| fault(0, facts.loaded.join("; ")));
    let warned = facts.warned.first().map(|&(line, _)| {
        let last = facts
            .warned
            .iter()
            .rposition(|&(line, _)| line != 0 && line != usize::MAX);
        let warnings: Vec<String> = facts
            .warned
            .iter()
            .enumerate()
            .map(|(at, (_, words))| {
                if last == Some(at) {
                    format!("{words}, and {WARNS}")
                } else {
                    words.clone()
                }
            })
            .collect();
        fault(line, warnings.join("; "))
    });
    loaded.into_iter().chain(warned)
}

/// The words of a reading alone that an assert ran inside.
const REFUSED_ALONE: &str = "reaches an assert when read alone, and only an expectation asserts";

/// The words of an extra run whose reading an assert ran inside.
const REFUSED_AGAIN: &str =
    "reaches an assert when purba runs the test again, and only an expectation asserts";

/// The check of a test that does not repeat.
const NOT_REPEATABLE: &str = "not-repeatable";

/// Where a tester looks for the cause, when no exception tells it.
const LOOK: &str = ": look for a random value, a clock, a race or what the first run left behind";

/// The line beside the outcome of a case that does not repeat: how the
/// expectation of `text` read in the case, where `held` says whether it held,
/// and what a run `again` read. When each new run read as the case did, only a
/// fork of the case read otherwise, and it gave the verdict `forked`.
fn breach(text: &str, held: bool, again: Option<&Found>, forked: Verdict) -> Line {
    let read = if held { "holds" } else { "does not hold" };
    let of_the_fork = match forked {
        Verdict::Holds => Found::Holds,
        Verdict::Fails => Found::Fails(None),
        Verdict::Raises | Verdict::Refused => Found::Raises(None),
    };
    let when = if again.is_some() {
        "purba runs the test again"
    } else {
        "purba reads it again"
    };
    let (gave, look, rows) = match again.unwrap_or(&of_the_fork) {
        Found::Holds => ("holds".to_owned(), LOOK, None),
        Found::Fails(Some(value)) => (format!("reads {value}"), LOOK, None),
        Found::Fails(None) => ("does not hold".to_owned(), LOOK, None),
        Found::Raises(Some(raise)) => {
            let name = raise.exception.split(':').next().unwrap_or_default();
            let rows = purba_kit::under(std::slice::from_ref(&raise.exception), raise.rows.clone());
            (format!("raises {name}"), "", rows)
        }
        Found::Raises(None) | Found::Refused => ("raises".to_owned(), "", None),
    };
    Line {
        check: Some(NOT_REPEATABLE.to_owned()),
        words: format!("{text} {read}, and {gave} when {when}{look}"),
        rows,
        charges: Step::Test,
        ends_replays: false,
    }
}

/// The words of two readings of one expectation that differ, or `None` when
/// they agree.
const fn differs(alone: Verdict, in_order: bool) -> Option<&'static str> {
    Some(match (alone, in_order) {
        (Verdict::Holds, false) => {
            "holds when read alone, and not after the expectations before it"
        }
        (Verdict::Fails, true) => "holds after the expectations before it, and not when read alone",
        (Verdict::Raises, true) => {
            "holds after the expectations before it, and raises when read alone"
        }
        (Verdict::Raises, false) => {
            "does not hold after the expectations before it, and raises when read alone"
        }
        (Verdict::Holds, true) | (Verdict::Fails, false) | (Verdict::Refused, _) => return None,
    })
}

/// What [`order`] decides for a case: its outcome or the error in its place,
/// what its suppressions gave, and whether the end of the module's process
/// took the place of the outcome, in order 9.
#[derive(Debug)]
pub struct Decided {
    pub own: Result<Kind, Error>,
    pub suppressed: Suppressed,
    pub ended: bool,
    pub lines: Vec<Line>,
}

/// The outcome of `case`, and each warning that `suppressions` gave. The first
/// of these wins, numbered as the record's table numbers them:
///
/// 0. the error that purba read last of those that are not a project error;
///    then `timed out` when a process of the case ran past the time limit, unless an
///    interrupt reached the run before that;
/// 1. `interrupted` when the first interrupt landed in the test's step or
///    arrived during its replays;
/// 2. the project error that the test's step or a replay gave, or that purba
///    gave for a test's process that a wait took before it sent anything;
/// 3. a project error for the first fault of each check of the form in turn,
///    then for a reading alone that an assert ran inside;
/// 4. `raised` when the call raised, unless a `with`'s entry or cleanup raised
///    it, or a marked assert that did not hold raised `AssertionError`, which
///    are `failed`;
/// 5. a project error for the faults of the paths and the warnings that no
///    test expects, joined by `; `. The error ends with the shape of a `try`
///    of one path when a fault that it names lies in a `try` of another shape;
/// 6. a project error when the two readings of one expectation differ, and
///    each extra run that purba could make read as the case did;
/// 7. a project error when a fork to read a later expectation alone failed,
///    when a wait took the process that read one alone before its reading, or
///    when the module's process ended before a replay sent its reading;
/// 8. `failed` when a `try` of one path missed, a piece failed, or an
///    expectation did not hold or a `with` swallowed its raise or the raise of a
///    cleanup in its place, then a project error when no expectation and no piece
///    ran, then `passed`;
/// 9. with no facts: a project error when the module's process ended, then
///    `interrupted` when an interrupt arrived, then `raised` that names the
///    signal or the exit code of the test's process.
///
/// The facts of a case that `skip_if` switched off give `skipped` in place of
/// steps 3 to 8, since its call never ran.
///
/// A fault of a check that a suppression reaches gives a warning in place of
/// its project error, and the case goes on to the next of these. When a
/// suppression reaches the check of a line beside the outcome, a warning takes
/// the place of that line. A case that does not repeat has such a line, and
/// step 6 then reads no difference. Each project error of a strict check names
/// its check in brackets before the words of each fault. The order judges each
/// suppression of a check that execution sees only when it reaches step 5.
/// Under step 0, 1 or 2, it still reads the facts for their warnings.
fn order(mut case: Case, suppressions: &[(&str, &str)]) -> Decided {
    if case.errors.is_empty() && !case.landed {
        case.settle();
    }
    if let (Some(facts), Err(status)) = (case.facts.as_ref(), case.end)
        && facts
            .expectations
            .iter()
            .any(|expectation| expectation.replay)
        && facts.refused.is_none()
        && case.refusal.is_none()
    {
        case.refusal = Some(Refusal::End(status));
    }
    let mut suppressing = Suppressing::of(suppressions);
    let of_the_facts = case
        .facts
        .as_ref()
        .map(|facts| steps(facts, case.refusal.as_ref(), &mut suppressing));
    let internal = case
        .errors
        .iter()
        .rposition(|error| error.kind() != ErrorKind::Project);
    let mut ended = false;
    let own = if let Some(at) = internal {
        Err(case.errors.swap_remove(at))
    } else if let Some(past) = case.past.take_if(|past| !past.interrupted) {
        Ok(Kind::TimedOut {
            limit: past.limit,
            killed: past.killed,
            rows: past.rows,
        })
    } else if case.landed || case.past.is_some() {
        Ok(Kind::Interrupted)
    } else if let Some(error) = case.errors.pop() {
        Err(error)
    } else if let Some((own, refused)) = of_the_facts {
        ended = refused && matches!(case.refusal, Some(Refusal::End(_)));
        own
    } else {
        match case.end {
            Ok(_) if case.arrived => Ok(Kind::Interrupted),
            Ok(status) => Ok(Kind::Raised {
                exception: lost(status, "its outcome"),
                whence: None,
            }),
            Err(status) => {
                ended = true;
                Err(Error::project(gone(status)))
            }
        }
    };
    case.lines.retain(|line| {
        line.check
            .as_deref()
            .is_none_or(|check| !suppressing.reaches(check, &line.words))
    });
    Decided {
        own,
        suppressed: Suppressed {
            warnings: suppressing.warnings,
            judged: suppressing.judged,
        },
        ended,
        lines: case.lines,
    }
}

/// `own`, read under the known failure that the test carries with its reason,
/// if any. Only `failed` and `passed` turn: the first to a known failure, and
/// the second to a known failure that passed. Each other outcome and each
/// error keeps its place.
fn marked(own: Result<Kind, Error>, known_failure: Option<&str>) -> Result<Kind, Error> {
    match (known_failure, own) {
        (Some(reason), Ok(Kind::Failed { .. })) => Ok(Kind::KnownFailure {
            reason: reason.to_owned(),
        }),
        (Some(_), Ok(Kind::Passed)) => Ok(Kind::KnownFailurePassed),
        (_, own) => own,
    }
}

/// The steps of [`order`] that read the facts, in turn, and whether a refusal,
/// in step 7, gave the outcome. Step 7 reads purba's `refusal` of a replay,
/// then the refusal in the facts, which the test's process wrote.
fn steps(
    facts: &Facts,
    refusal: Option<&Refusal>,
    suppressing: &mut Suppressing<'_>,
) -> (Result<Kind, Error>, bool) {
    if let Called::Skipped(reason) = &facts.called {
        return (
            Ok(Kind::Skipped {
                reason: reason.clone(),
            }),
            false,
        );
    }
    if let Some(own) = above_the_readings(facts, suppressing) {
        return (own, false);
    }
    if let Some(differ) = differing(facts).and_then(|at| differ(&facts.expectations[at])) {
        return (Err(Error::project(differ)), false);
    }
    if let Some(refusal) = refusal {
        return (Err(Error::project(refusal.words())), true);
    }
    if let Some(refused) = &facts.refused {
        return (Err(Error::project(refused.clone())), true);
    }
    (of_the_readings(facts), false)
}

/// The place of the first expectation whose two readings differ, among those
/// of `facts`.
fn differing(facts: &Facts) -> Option<usize> {
    facts
        .expectations
        .iter()
        .position(|expectation| differ(expectation).is_some())
}

/// The words of the two readings of `expectation`, when they differ.
fn differ(expectation: &Expectation) -> Option<String> {
    let differ = differs(expectation.alone?, expectation.in_order?)?;
    Some(format!("[readings-differ] {} {differ}", expectation.text))
}

/// Steps 3 to 5 of [`order`], in turn. `None` when none of them gives the
/// outcome.
fn above_the_readings(
    facts: &Facts,
    suppressing: &mut Suppressing<'_>,
) -> Option<Result<Kind, Error>> {
    for (check, words) in &facts.form {
        if let Some(clause) = suppressing.clause(check, words) {
            return Some(Err(Error::project(clause)));
        }
    }
    if let Some(refused) = facts
        .expectations
        .iter()
        .find(|expectation| expectation.alone == Some(Verdict::Refused))
    {
        return Some(Err(Error::project(format!(
            "[assert-in-reading] {} {REFUSED_ALONE}",
            refused.text
        ))));
    }
    if let Called::Raised {
        exception,
        notes,
        whence,
        assertion,
    } = &facts.called
    {
        if let Some(with) = &facts.with {
            return Some(Ok(Kind::Failed {
                asserts: vec![Quote {
                    assert: with.clone(),
                    shown: (!notes.is_empty()).then(|| Shown::Notes(notes.clone())),
                }],
            }));
        }
        if let Some((assert, false)) = &facts.mark
            && *assertion
        {
            return Some(Ok(Kind::Failed {
                asserts: vec![Quote::alone(assert.clone())],
            }));
        }
        return Some(Ok(Kind::Raised {
            exception: exception.clone(),
            whence: purba_kit::under(notes, whence.clone()),
        }));
    }
    suppressing.judged = true;
    let mut in_another_try = false;
    let path: Vec<String> = path_faults(facts)
        .into_iter()
        .filter_map(|(check, words, hint)| {
            let clause = suppressing.clause(check, &words)?;
            in_another_try |= hint;
            Some(clause)
        })
        .collect();
    if !path.is_empty() {
        let mut line = path.join("; ");
        if in_another_try {
            line.push_str("; ");
            line.push_str(ONE_PATH);
        }
        return Some(Err(Error::project(line)));
    }
    None
}

/// The outcome of a case from the readings of its expectations in order and
/// each `try` of one path that missed: `failed`, with each missed `try` and
/// failed piece, then each expectation that did not hold or whose raise a
/// `with` swallowed, or the raise of a cleanup in its place, a project error when no
/// expectation and no piece ran, or else `passed`.
fn of_the_readings(facts: &Facts) -> Result<Kind, Error> {
    let failed: Vec<Quote> = facts
        .missed
        .iter()
        .map(|words| Quote::alone(words.clone()))
        .chain(
            facts
                .expectations
                .iter()
                .filter(|expectation| {
                    // A swallowed raise shows, and gives no reading in order.
                    expectation.in_order == Some(false) || expectation.shown.is_some()
                })
                .map(|failed| Quote {
                    assert: failed.text.clone(),
                    shown: failed.shown.clone(),
                }),
        )
        .collect();
    if !failed.is_empty() {
        Ok(Kind::Failed { asserts: failed })
    } else if facts
        .expectations
        .iter()
        .any(|expectation| expectation.in_order.is_some())
        || facts.pieces > 0
    {
        Ok(Kind::Passed)
    } else if !facts.stated {
        Err(Error::project(
            "[no-expectation] no expectation stated".to_owned(),
        ))
    } else {
        Err(Error::project(
            "[no-expectation] no expectation ran".to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::iter;
    use std::ops::RangeInclusive;

    use purba_assertion::{Swallowed, Try};

    use super::*;
    use crate::facts::{PathFault, Raise};

    /// The line that `order` gives for `facts` with no suppression, as text a
    /// row can compare.
    fn line(facts: &Facts) -> String {
        shown(order(Case::of(facts.clone()), &[]).own)
    }

    /// What `warned` gives: the line, each warning as `[<check>] <words>`, and
    /// whether the order judged the suppressions.
    type Warned = (String, Vec<String>, bool);

    /// A row of a test of suppressions: what it checks, the facts of a case,
    /// its suppressions, and what `warned` gives.
    type Row<'a> = (&'a str, Facts, &'a [(&'a str, &'a str)], Warned);

    /// What `order` gives for `facts` under `suppressions`.
    fn warned(facts: &Facts, suppressions: &[(&str, &str)]) -> Warned {
        let Decided {
            own, suppressed, ..
        } = order(Case::of(facts.clone()), suppressions);
        let warnings = suppressed
            .warnings
            .iter()
            .map(|warning| format!("[{}] {}", warning.check, warning.words))
            .collect();
        (shown(own), warnings, suppressed.judged)
    }

    /// An outcome or an error as the text of its line.
    fn shown(own: Result<Kind, Error>) -> String {
        match own {
            Ok(Kind::Passed) => "passed".to_owned(),
            Ok(Kind::Failed { asserts }) => format!(
                "failed: {}",
                asserts
                    .iter()
                    .map(|quote| quote.assert.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Ok(Kind::Raised { exception, .. }) => format!("raised: {exception}"),
            Ok(Kind::KnownFailure { reason }) => format!("known failure: {reason}"),
            Ok(Kind::KnownFailurePassed) => "a known failure passed".to_owned(),
            Ok(Kind::Skipped { reason }) => format!("skipped: {reason}"),
            Ok(Kind::TimedOut { limit, .. }) => format!("timed out: {limit} s"),
            Ok(Kind::Interrupted) => "interrupted".to_owned(),
            Err(error) => error.line(),
        }
    }

    /// The facts of a case whose call raised `exception`.
    fn raised(exception: &str) -> Called {
        Called::Raised {
            exception: exception.to_owned(),
            notes: vec![],
            whence: None,
            assertion: false,
        }
    }

    /// A fault of the line `line` of the test, which did not run.
    fn not_run(line: usize) -> PathFault {
        PathFault {
            line,
            reached: None,
            how: How::DidNotRun,
        }
    }

    /// A fault of the branch on the line `line` of the test, which went one
    /// way only.
    fn one_way(line: usize) -> PathFault {
        PathFault {
            line,
            reached: None,
            how: How::OneWay,
        }
    }

    /// A fault of the line `at` of `name`, which the line `line` of the test
    /// reached, and which did not run.
    fn reached(line: usize, at: usize, name: &str) -> PathFault {
        PathFault {
            line,
            reached: Some((at, name.to_owned())),
            how: How::DidNotRun,
        }
    }

    /// The `with` on the line `with`, which swallowed a raise, and skipped the
    /// lines from `skipped` to `last`.
    const fn swallowed(with: usize, skipped: usize, last: usize) -> Swallowed {
        Swallowed {
            with,
            skipped,
            last,
            piece: false,
        }
    }

    /// A `try` of another shape than one path, on `lines`.
    const fn another_shape(lines: RangeInclusive<usize>) -> Try {
        Try {
            lines,
            except: None,
        }
    }

    /// A `try` of one path, on `lines`, whose `except` is on `except`.
    const fn one_path(lines: RangeInclusive<usize>, except: RangeInclusive<usize>) -> Try {
        Try {
            lines,
            except: Some(except),
        }
    }

    /// The record of the expectation at `index`, which no process read.
    fn unread(index: usize) -> Expectation {
        let text = if index == 1 {
            "assert x == 1"
        } else {
            "assert check() is True"
        };
        Expectation::unread(index, text)
    }

    /// The record of the expectation at `index`, which held when the case
    /// read it in order, or did not.
    fn read(index: usize, held: bool) -> Expectation {
        Expectation {
            in_order: Some(held),
            ..unread(index)
        }
    }

    /// The record of the expectation at `index`, which a replay must read
    /// alone.
    fn owed(index: usize) -> Expectation {
        Expectation {
            replay: true,
            ..unread(index)
        }
    }

    /// A row of a test of the order: what it checks, the facts of a case, and
    /// the line that `order` gives.
    type Line<'a> = (&'a str, Facts, &'a str);

    #[test]
    fn each_step_of_the_order_beats_each_step_below_it() {
        let of_the_facts = rows_of_the_call()
            .into_iter()
            .chain(rows_of_the_readings())
            .chain(rows_read_alone_only())
            .chain(rows_of_a_fork())
            .map(|(row, facts, gives)| (row, Case::of(facts), gives));
        for (row, case, gives) in rows_of_the_case()
            .into_iter()
            .chain(rows_of_the_end())
            .chain(of_the_facts)
        {
            assert_eq!(shown(order(case, &[]).own), gives, "{row}");
        }
    }

    /// An internal error that execution found, with `message`.
    fn internal(message: &str) -> Error {
        crate::internal(crate::panic::Caught {
            part: "execution".to_owned(),
            message: message.to_owned(),
        })
    }

    /// The facts of a case whose one expectation held.
    fn held() -> Facts {
        Facts {
            expectations: vec![read(1, true)],
            stated: true,
            ..Facts::default()
        }
    }

    /// The case of a test's process that sent no facts, and met nothing else.
    fn no_facts() -> Case {
        Case {
            facts: None,
            ..Case::of(Facts::default())
        }
    }

    /// The rows of steps 0, 1 and 2, which read what the case met besides its
    /// facts.
    fn rows_of_the_case() -> Vec<(&'static str, Case, &'static str)> {
        vec![
            // fails when: the check of `landed` moves above the check of an
            // internal error
            (
                "an internal error beats an interrupt",
                Case {
                    errors: vec![internal("boom")],
                    landed: true,
                    ..Case::of(held())
                },
                "internal error: execution: boom",
            ),
            // fails when: step 0 takes the first error that purba read
            (
                "an internal error that purba read later hides one before it",
                Case {
                    errors: vec![internal("own"), internal("panic")],
                    ..Case::of(held())
                },
                "internal error: execution: panic",
            ),
            // fails when: step 0 takes the last error of any kind
            (
                "an internal error beats a project error that purba read after it",
                Case {
                    errors: vec![
                        internal("frame"),
                        Error::project("x.py did not load".to_owned()),
                    ],
                    ..no_facts()
                },
                "internal error: execution: frame",
            ),
            // fails when: the facts are read above an internal error
            (
                "an internal error beats an expectation that did not hold",
                Case {
                    errors: vec![internal("frame")],
                    ..Case::of(Facts {
                        expectations: vec![read(1, false), owed(2)],
                        ..held()
                    })
                },
                "internal error: execution: frame",
            ),
            // fails when: the facts are read above the check of `landed`
            (
                "an interrupt beats a raise",
                Case {
                    landed: true,
                    ..Case::of(Facts {
                        called: raised("ValueError: v"),
                        ..held()
                    })
                },
                "interrupted",
            ),
            // fails when: the step's own error moves above the check of `landed`
            (
                "an interrupt beats the step's own project error",
                Case {
                    errors: vec![Error::project("x.py did not load".to_owned())],
                    landed: true,
                    ..no_facts()
                },
                "interrupted",
            ),
            // fails when: the form is read above the error that a replay gave
            (
                "the project error that a replay gave beats a fault of the form",
                Case {
                    errors: vec![Error::project("x.py did not load".to_owned())],
                    ..Case::of(Facts {
                        form: vec![(
                            "assert-before-expectation".to_owned(),
                            "assert ready runs before the first expectation".to_owned(),
                        )],
                        ..held()
                    })
                },
                "project error: x.py did not load",
            ),
            // fails when: the facts are read above the error that a replay gave
            (
                "the project error that a replay gave beats a raise",
                Case {
                    errors: vec![Error::project("x.py did not load".to_owned())],
                    ..Case::of(Facts {
                        called: raised("ValueError: v"),
                        ..held()
                    })
                },
                "project error: x.py did not load",
            ),
        ]
    }

    /// The rows that read `arrived` and `end`: steps 2 and 8 over an
    /// interrupt that arrived, step 8 over the end of the test's process,
    /// step 7 when the module's process ended, and step 9, which reads a case
    /// with no facts.
    fn rows_of_the_end() -> Vec<(&'static str, Case, &'static str)> {
        vec![
            // fails when: the check of `arrived` moves above the facts
            (
                "an interrupt that arrived but did not land leaves the facts to the order",
                Case {
                    arrived: true,
                    ..Case::of(held())
                },
                "passed",
            ),
            // fails when: the end of the test's process is read above the facts
            (
                "a test's process that died by a signal after it sent its facts leaves them \
                 to the order",
                Case {
                    end: Ok(libc::SIGABRT),
                    ..Case::of(held())
                },
                "passed",
            ),
            // fails when: the order no longer puts the end of the module's
            // process in place of a refusal
            (
                "a module's process that ended before a replay beats an expectation \
                 that did not hold",
                Case {
                    end: Err(libc::SIGKILL),
                    ..Case::of(Facts {
                        expectations: vec![read(1, false), owed(2)],
                        ..held()
                    })
                },
                "project error: the module's process died by SIGKILL",
            ),
            // fails when: the end of the module's process replaces a refusal
            // that a replay gave
            (
                "a refusal that a replay gave beats the end of the module's process",
                Case {
                    end: Err(libc::SIGKILL),
                    refusal: Some(Refusal::Fork(
                        "purba cannot fork to read an expectation alone: EAGAIN".to_owned(),
                    )),
                    ..Case::of(Facts {
                        expectations: vec![read(1, true), owed(2)],
                        ..held()
                    })
                },
                "project error: purba cannot fork to read an expectation alone: EAGAIN",
            ),
            // fails when: the check of `arrived` moves above the step's own error
            (
                "the step's own error beats an interrupt that arrived",
                Case {
                    errors: vec![Error::project("x.py did not load".to_owned())],
                    arrived: true,
                    ..no_facts()
                },
                "project error: x.py did not load",
            ),
            // fails when: the check of `arrived` is deleted
            (
                "with no facts, an interrupt that arrived beats the end of the test's process",
                Case {
                    arrived: true,
                    ..no_facts()
                },
                "interrupted",
            ),
            // fails when: an exit code reads as a signal
            (
                "with no facts, a test's process that exited gives raised with its code",
                Case {
                    end: Ok(3 << 8),
                    ..no_facts()
                },
                "raised: its process exited 3 before its outcome",
            ),
            // fails when: a signal reads as an exit code
            (
                "with no facts, a test's process that died by a signal gives raised with \
                 the signal",
                Case {
                    end: Ok(libc::SIGABRT),
                    ..no_facts()
                },
                "raised: its process died by SIGABRT",
            ),
            // fails when: the check of `arrived` moves above the end of the
            // module's process
            (
                "with no facts, the end of the module's process gives a project error",
                Case {
                    arrived: true,
                    end: Err(libc::SIGKILL),
                    ..no_facts()
                },
                "project error: the module's process died by SIGKILL",
            ),
        ]
    }

    #[test]
    fn a_replay_is_asked_only_when_no_step_above_the_facts_decides() {
        /// What a row checks, its case, and the index and the text of the
        /// expectation that the case asks for, if any.
        type Row = (&'static str, Case, Vec<(usize, String)>);
        let later = || Facts {
            expectations: vec![read(1, true), owed(2)],
            ..held()
        };
        let rows: Vec<Row> = vec![
            // fails when: `next` asks for nothing
            (
                "a case that met nothing",
                Case::of(later()),
                vec![(2, "assert check() is True".to_owned())],
            ),
            // fails when: `ends_the_readings` does not read `errors`
            (
                "a case that met an error",
                Case {
                    errors: vec![internal("boom")],
                    ..Case::of(later())
                },
                Vec::new(),
            ),
            // fails when: `ends_the_readings` does not read `landed`
            (
                "a case that an interrupt landed in",
                Case {
                    landed: true,
                    ..Case::of(later())
                },
                Vec::new(),
            ),
            // fails when: `ends_the_readings` does not read `end`
            (
                "a case whose module's process ended",
                Case {
                    end: Err(libc::SIGKILL),
                    ..Case::of(later())
                },
                Vec::new(),
            ),
        ];
        for (row, case, asks) in rows {
            let asked = match case.next(0, &Marks::default(), || None) {
                Next::Read(reading) => vec![(reading.index, reading.text)],
                Next::Decided(_) => Vec::new(),
            };
            assert_eq!(asked, asks, "{row}");
        }
    }

    /// The index of each expectation that a case of `facts` asks for, as what
    /// each of `replays` sent comes back in turn, and what the case then
    /// decides.
    fn readings(facts: Facts, replays: Vec<Sent>, marks: &Marks<'_>) -> (Vec<usize>, Decided) {
        let mut replays = replays.into_iter();
        let mut asked = Vec::new();
        let sent = Sent {
            facts: Some(facts),
            ..Sent::nothing(Ok(0))
        };
        let mut next = first(sent, marks);
        loop {
            match next {
                Next::Read(reading) => {
                    asked.push(reading.index);
                    let Some(sent) = replays.next() else {
                        panic!("the case asks for more readings than the test holds: {asked:?}");
                    };
                    next = reading.gave(sent, || None);
                }
                Next::Decided(decided) => return (asked, decided),
            }
        }
    }

    /// A replay that sent what it `found`, and ended.
    fn replay(found: Found) -> Sent {
        Sent {
            found: Some(found),
            ..Sent::nothing(Ok(0))
        }
    }

    #[test]
    fn the_next_expectation_comes_after_the_last_that_was_read() {
        let facts = Facts {
            expectations: vec![read(0, true), read(1, true), owed(2), owed(3)],
            ..held()
        };
        let replays = vec![replay(Found::Holds), replay(Found::Holds)];
        let (asked, _) = readings(facts, replays, &Marks::default());
        assert_eq!(
            asked,
            [2, 3],
            "one reading came back when the case asks for the expectation at 3"
        );
    }

    #[test]
    fn an_interrupt_in_a_replay_beats_its_project_error_and_yields_to_its_internal_error() {
        for (error, gives) in [
            (
                Error::project("x.py did not load".to_owned()),
                "interrupted",
            ),
            (internal("boom"), "internal error: execution: boom"),
        ] {
            let facts = Facts {
                expectations: vec![read(1, true), owed(2)],
                ..held()
            };
            let sent = Sent {
                errors: vec![error],
                arrived: true,
                ..Sent::nothing(Ok(0))
            };
            let (_, decided) = readings(facts, vec![sent], &Marks::default());
            assert_eq!(shown(decided.own), gives);
        }
    }

    #[test]
    fn a_case_with_one_expectation_asks_for_no_reading() {
        let facts = Facts {
            expectations: vec![read(1, true)],
            ..held()
        };
        let (asked, decided) = readings(facts, Vec::new(), &Marks::default());
        assert_eq!(
            (asked, shown(decided.own)),
            (vec![], "passed".to_owned()),
            "the case read its one expectation in order, so no replay owes it"
        );
    }

    /// The facts of a case whose second expectation held in order when `held`
    /// says so, and which a replay must read alone. A third holds.
    fn two_readings(held: bool) -> Facts {
        Facts {
            expectations: vec![
                read(0, true),
                Expectation {
                    in_order: Some(held),
                    ..owed(1)
                },
                read(2, true),
            ],
            stated: true,
            ..Facts::default()
        }
    }

    /// What each reading of a case asks for, as what each of `replays` found
    /// comes back in turn, and what the case then decides: its outcome, then
    /// each line beside it.
    fn runs(facts: Facts, replays: Vec<Sent>, marks: &Marks<'_>) -> (Vec<Reads>, Vec<String>) {
        let mut replays = replays.into_iter();
        let mut asked = Vec::new();
        let sent = Sent {
            facts: Some(facts),
            ..Sent::nothing(Ok(0))
        };
        let mut next = first(sent, marks);
        loop {
            match next {
                Next::Read(reading) => {
                    assert_eq!(
                        (reading.index, reading.text.as_str()),
                        (1, "assert x == 1"),
                        "each run is of the first expectation whose readings differ"
                    );
                    asked.push(reading.reads);
                    let Some(sent) = replays.next() else {
                        panic!("the case asks for more runs than the test holds: {asked:?}");
                    };
                    next = reading.gave(sent, || None);
                }
                Next::Decided(decided) => {
                    let lines = decided
                        .lines
                        .into_iter()
                        .map(|line| shown(Err(line.error())));
                    return (asked, iter::once(shown(decided.own)).chain(lines).collect());
                }
            }
        }
    }

    #[test]
    fn a_replay_adds_no_breach_that_its_case_said_but_ends_the_replays_as_that_breach_does() {
        let line = |check: Option<&str>, words: &str, ends_replays| crate::facts::Line {
            check: check.map(str::to_owned),
            words: words.to_owned(),
            rows: None,
            charges: Step::Test,
            ends_replays,
        };
        let mut case = Case::of(held());
        case.lines = vec![line(Some("process-left-alive"), "of the case", false)];
        case.adds(vec![
            line(Some("process-left-alive"), "of the replay", true),
            line(Some("temporary-directory-left"), "of the replay", false),
            line(None, "a discard raised", false),
        ]);
        case.adds(vec![
            line(Some("temporary-directory-left"), "of a later replay", false),
            line(None, "a discard raised", false),
        ]);
        let lines = case.lines.into_iter();
        assert_eq!(
            lines
                .map(|line| (line.ends_replays, line.error().line()))
                .collect::<Vec<_>>(),
            [
                (
                    true,
                    "project error: [process-left-alive] of the case".to_owned()
                ),
                (
                    false,
                    "project error: [temporary-directory-left] of the replay".to_owned()
                ),
                (false, "project error: a discard raised".to_owned()),
                (false, "project error: a discard raised".to_owned()),
            ],
            "the first line of each breach stays, and each line of no breach stays"
        );
    }

    #[test]
    fn a_replay_adds_a_line_for_each_task_that_it_alone_leaves() {
        let line = |check: &str, words: &str| crate::facts::Line {
            check: Some(check.to_owned()),
            words: words.to_owned(),
            rows: None,
            charges: Step::Test,
            ends_replays: false,
        };
        let mut case = Case::of(held());
        case.adds(vec![
            line("task-left-pending", "the first"),
            line("task-left-pending", "the second"),
            line("task-raised", "the third"),
        ]);
        case.adds(vec![line("task-left-pending", "of a later replay")]);
        let lines = case.lines.into_iter().map(|line| line.error().line());
        assert_eq!(
            lines.collect::<Vec<_>>(),
            [
                "project error: [task-left-pending] the first",
                "project error: [task-left-pending] the second",
                "project error: [task-raised] the third",
            ],
        );
    }

    #[test]
    fn a_replay_adds_no_line_of_a_task_when_its_case_has_one_of_either_check() {
        let line = |check: &str, words: &str| crate::facts::Line {
            check: Some(check.to_owned()),
            words: words.to_owned(),
            rows: None,
            charges: Step::Test,
            ends_replays: false,
        };
        let checks = ["task-left-pending", "task-raised"];
        for (first, later) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let mut case = Case::of(held());
            case.adds(vec![line(checks[first], "of the case")]);
            case.adds(vec![
                line(checks[later], "of the replay"),
                line("process-left-alive", "of the replay"),
            ]);
            let lines = case.lines.into_iter().map(|line| line.error().line());
            assert_eq!(
                lines.collect::<Vec<_>>(),
                [
                    format!("project error: [{}] of the case", checks[first]),
                    "project error: [process-left-alive] of the replay".to_owned(),
                ],
                "{} after {}",
                checks[later],
                checks[first]
            );
        }
    }

    /// The error of the case of [`two_readings`] whose every run repeats, when
    /// it held in order and not alone.
    const CAUSE: &str = "project error: [readings-differ] assert x == 1 holds after the \
                         expectations before it, and not when read alone";

    /// A run that read what the case of [`two_readings`] read in the same way,
    /// when it held in order and not alone.
    fn repeats(reads: Reads) -> Sent {
        replay(match reads {
            Reads::Alone => Found::Fails(None),
            Reads::InOrder => Found::Holds,
        })
    }

    #[test]
    fn a_case_whose_every_run_repeats_gets_the_replay_that_it_owes_and_six_extra_runs() {
        let (alone, in_order) = (Reads::Alone, Reads::InOrder);
        let replays = iter::once(alone).chain(EXTRA).map(repeats).collect();
        assert_eq!(
            runs(two_readings(true), replays, &Marks::default()),
            (
                vec![alone, in_order, alone, alone, in_order, in_order, alone],
                vec![CAUSE.to_owned()]
            ),
            "the expectation is the cause, so its error takes the place of the outcome"
        );
    }

    #[test]
    fn each_case_ends_within_six_extra_runs_and_keeps_its_outcome_when_one_reads_otherwise() {
        let each = [
            Found::Holds,
            Found::Fails(None),
            Found::Raises(None),
            Found::Refused,
        ];
        for held in [true, false] {
            for runs_of in 0..4_usize.pow(7) {
                let found: Vec<Found> = (0..7)
                    .map(|place| each[runs_of / 4_usize.pow(place) % 4].clone())
                    .collect();
                let in_order = if held { Verdict::Holds } else { Verdict::Fails };
                let alone = found[0].verdict();
                // The place of the first extra run that reads otherwise.
                let other = found[1..].iter().zip(EXTRA).position(|(found, reads)| {
                    found.verdict()
                        != match reads {
                            Reads::Alone => alone,
                            Reads::InOrder => in_order,
                        }
                });
                let own = if held {
                    "passed"
                } else {
                    "failed: assert x == 1"
                };
                let row = format!("held in order: {held}, then {found:?}");
                let replays = found.iter().cloned().map(replay).collect();
                let (asked, gave) = runs(two_readings(held), replays, &Marks::default());
                match (alone == Verdict::Refused || alone == in_order, other) {
                    (true, _) => assert_eq!(asked.len(), 1, "no reading differs: {row}"),
                    (false, None) => {
                        assert_eq!(asked.len(), 7, "each run repeats: {row}");
                        assert!(gave[0].contains("[readings-differ]"), "{row}: {gave:?}");
                        assert_eq!(gave.len(), 1, "{row}: {gave:?}");
                    }
                    (false, Some(at)) => {
                        assert_eq!(asked.len(), at + 2, "the runs end at the first: {row}");
                        if found[at + 1] == Found::Refused {
                            assert!(gave[0].contains("[assert-in-reading]"), "{row}: {gave:?}");
                            assert_eq!(gave.len(), 1, "{row}: {gave:?}");
                        } else {
                            assert_eq!(gave[0], own, "the case keeps its outcome: {row}");
                            assert!(gave[1].contains("[not-repeatable]"), "{row}: {gave:?}");
                            assert_eq!(gave.len(), 2, "{row}: {gave:?}");
                        }
                    }
                }
            }
        }
    }

    /// The line of an undo that raised.
    fn of_an_undo() -> crate::facts::Line {
        crate::facts::Line {
            check: None,
            words: "Rows.restore raised OSError: down".to_owned(),
            rows: None,
            charges: Step::Test,
            ends_replays: true,
        }
    }

    /// What ends the runs of a case with no reading of the last extra run, or
    /// after it, and the lines of the case.
    fn ends_of_a_run() -> Vec<(&'static str, Sent, Vec<&'static str>)> {
        let beside = "project error: Rows.restore raised OSError: down";
        vec![
            // fails when: an extra run follows a run whose undo raised
            (
                "a run that repeats, and whose undo raises",
                Sent {
                    lines: vec![of_an_undo()],
                    ..repeats(Reads::InOrder)
                },
                vec![CAUSE, beside],
            ),
            // fails when: the line of the undo keeps the breach away
            (
                "a run that reads otherwise, and whose undo raises",
                Sent {
                    lines: vec![of_an_undo()],
                    ..replay(Found::Raises(None))
                },
                vec![
                    "passed",
                    beside,
                    "project error: [not-repeatable] assert x == 1 holds, and does not hold when \
                     purba runs the test again: look for a random value, a clock, a race or what \
                     the first run left behind",
                ],
            ),
            // fails when: a refused fork takes the place of the difference
            (
                "a run that the zygote cannot fork",
                Sent {
                    refused: Some("purba cannot fork: EAGAIN".to_owned()),
                    ..Sent::nothing(Ok(0))
                },
                vec![CAUSE],
            ),
            // fails when: a run that a wait took counts as one that raised
            (
                "a run that a wait of the module took",
                Sent {
                    taken: true,
                    ..Sent::nothing(Ok(0))
                },
                vec![CAUSE],
            ),
            // fails when: the end of the module's process counts as a raise
            (
                "a run that the end of the module's process ended",
                Sent::nothing(Err(libc::SIGKILL)),
                vec![CAUSE],
            ),
            // fails when: the error of a run is dropped
            (
                "a run whose stock cannot be built",
                Sent {
                    errors: vec![Error::project("Rows.open raised OSError: down".to_owned())],
                    ..Sent::nothing(Ok(0))
                },
                vec!["project error: Rows.open raised OSError: down"],
            ),
            // fails when: an interrupt lets the next extra run start
            (
                "a run that an interrupt arrives in",
                Sent {
                    arrived: true,
                    ..repeats(Reads::InOrder)
                },
                vec!["interrupted"],
            ),
            // fails when: an assert counts as a reading that does not hold
            (
                "a run whose reading reaches an assert",
                replay(Found::Refused),
                vec![
                    "project error: [assert-in-reading] assert x == 1 reaches an assert when \
                     purba runs the test again, and only an expectation asserts",
                ],
            ),
        ]
    }

    #[test]
    fn each_end_of_an_extra_run_ends_the_readings_with_its_line() {
        for (row, sent, gives) in ends_of_a_run() {
            let replays = vec![repeats(Reads::Alone), sent];
            assert_eq!(
                runs(two_readings(true), replays, &Marks::default()),
                (
                    vec![Reads::Alone, Reads::InOrder],
                    gives.into_iter().map(str::to_owned).collect()
                ),
                "{row}"
            );
        }
    }

    #[test]
    fn a_case_that_an_earlier_step_decides_gets_no_extra_run() {
        let marks = Marks {
            suppressions: vec![("second-path", "a reason")],
            ..Marks::default()
        };
        for (row, facts, lines, runs_of) in [
            (
                "a case that raised",
                Facts {
                    called: raised("ValueError: v"),
                    ..two_readings(true)
                },
                Vec::new(),
                1,
            ),
            (
                "a case with an unexpected warning",
                Facts {
                    warned: vec![loud(3)],
                    ..two_readings(true)
                },
                Vec::new(),
                1,
            ),
            (
                "a case with a fault that a suppression reaches",
                Facts {
                    path: vec![not_run(3)],
                    ..two_readings(true)
                },
                Vec::new(),
                2,
            ),
            (
                "a case whose own process could not fork a reader",
                Facts {
                    refused: Some("purba cannot fork: EAGAIN".to_owned()),
                    ..two_readings(true)
                },
                Vec::new(),
                1,
            ),
            (
                "a case whose replay ends the replays",
                two_readings(true),
                vec![of_an_undo()],
                1,
            ),
        ] {
            let differs = Sent {
                lines,
                ..repeats(Reads::Alone)
            };
            let breaks = replay(Found::Fails(None));
            let (asked, _) = runs(facts, vec![differs, breaks], &marks);
            assert_eq!(asked.len(), runs_of, "{row}");
        }
    }

    /// The line of the breach of a case whose expectation held in order when
    /// `held` says so, as each run read what `found` holds, in turn. The first
    /// is what a fork read when `forked` says so, and else what the replay of
    /// the case read.
    fn breach_of(held: bool, forked: bool, found: &[Found]) -> (String, Option<String>) {
        let mut facts = two_readings(held);
        let mut replays: Vec<Sent> = found.iter().cloned().map(replay).collect();
        if forked {
            facts.expectations[1].replay = false;
            facts.expectations[1].alone = Some(found[0].verdict());
            replays.remove(0);
        }
        let (_, mut decided) = readings(facts, replays, &Marks::default());
        let line = decided.lines.pop().expect("the case does not repeat");
        assert_eq!(line.check.as_deref(), Some("not-repeatable"), "{found:?}");
        let words = line
            .words
            .strip_prefix("assert x == 1 ")
            .expect("the line starts with its expectation");
        (words.to_owned(), line.rows)
    }

    #[test]
    fn the_line_of_a_breach_says_what_the_first_run_again_that_read_otherwise_gave() {
        let (holds, fails) = (Found::Holds, Found::Fails(None));
        let reads = |value: &str| Found::Fails(Some(value.to_owned()));
        let raises = Found::Raises(Some(Raise {
            exception: "OSError: [Errno 17] File exists: 'a:b'".to_owned(),
            rows: Some("raised in down() at x.py:1".to_owned()),
        }));
        let rows = "OSError: [Errno 17] File exists: 'a:b'\nraised in down() at x.py:1";
        let ended = Found::Raises(None);
        for (held, forked, found, words, look, under) in [
            // A replay of the case read otherwise, and so did a later run.
            (
                true,
                false,
                vec![reads("2"), reads("3")],
                "holds, and reads 2 when purba runs the test again",
                true,
                None,
            ),
            (
                true,
                false,
                vec![fails.clone(), reads("3")],
                "holds, and does not hold when purba runs the test again",
                true,
                None,
            ),
            (
                false,
                false,
                vec![holds.clone(), holds.clone()],
                "does not hold, and holds when purba runs the test again",
                true,
                None,
            ),
            (
                false,
                false,
                vec![raises.clone(), ended.clone()],
                "does not hold, and raises OSError when purba runs the test again",
                false,
                Some(rows),
            ),
            (
                true,
                false,
                vec![ended.clone(), raises.clone()],
                "holds, and raises when purba runs the test again",
                false,
                None,
            ),
            // The first run again of a fork's case that read otherwise is not the
            // one that ends the runs.
            (
                true,
                true,
                vec![fails.clone(), holds.clone(), reads("2"), raises],
                "holds, and reads 2 when purba runs the test again",
                true,
                None,
            ),
            // Only a fork of the case read otherwise.
            (
                true,
                true,
                vec![fails.clone(), holds.clone(), holds.clone()],
                "holds, and does not hold when purba reads it again",
                true,
                None,
            ),
            (
                false,
                true,
                vec![holds, fails.clone(), fails],
                "does not hold, and holds when purba reads it again",
                true,
                None,
            ),
            (
                true,
                true,
                vec![ended, Found::Holds, Found::Holds],
                "holds, and raises when purba reads it again",
                false,
                None,
            ),
        ] {
            let look = if look {
                ": look for a random value, a clock, a race or what the first run left behind"
            } else {
                ""
            };
            assert_eq!(
                breach_of(held, forked, &found),
                (format!("{words}{look}"), under.map(str::to_owned)),
                "held in order: {held}, read by a fork: {forked}, then {found:?}"
            );
        }
    }

    #[test]
    fn an_internal_error_of_a_replay_beats_an_interrupt_and_an_interrupt_drops_each_verdict() {
        let facts = Facts {
            path: vec![not_run(3)],
            expectations: vec![read(1, true), owed(2), owed(3), owed(4)],
            ..held()
        };
        let marks = Marks {
            suppressions: vec![("second-path", "a reason")],
            ..Marks::default()
        };
        let boom = shown(Err(internal("boom")));
        for (errors, gives) in [
            (vec![internal("boom")], boom.as_str()),
            (Vec::new(), "interrupted"),
        ] {
            let last = Sent {
                arrived: true,
                errors,
                ..replay(Found::Holds)
            };
            let replays = vec![replay(Found::Refused), last];
            let (asked, decided) = readings(facts.clone(), replays, &marks);
            assert_eq!(asked, [2, 3], "no replay follows, though one is owed");
            assert_eq!(
                (
                    shown(decided.own).as_str(),
                    decided.suppressed.warnings.len()
                ),
                (gives, 1),
                "an assert that the first replay reached would hide the warning, so its verdict \
                 is dropped"
            );
        }
    }

    #[test]
    fn a_wait_that_took_the_tests_process_beats_an_interrupt_that_arrived() {
        let sent = Sent {
            taken: true,
            arrived: true,
            ..Sent::nothing(Ok(0))
        };
        let marks = Marks::default();
        let Next::Decided(decided) = first(sent, &marks) else {
            panic!("a case with no facts owes no reading");
        };
        assert_eq!(
            shown(decided.own),
            format!("project error: {REAPED}"),
            "the process sent nothing because the wait took it, and not because of the interrupt"
        );
    }

    /// The rows of steps 3 and 4, which read the form and the call.
    fn rows_of_the_call() -> Vec<Line<'static>> {
        vec![
            // fails when: the check of `called` moves above the check of `alone`
            (
                "a reading alone that reached an assert beats a raise",
                Facts {
                    called: raised("ValueError: v"),
                    expectations: vec![
                        read(1, true),
                        Expectation {
                            alone: Some(Verdict::Refused),
                            ..unread(2)
                        },
                    ],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [assert-in-reading] assert check() is True \
                 reaches an assert when read alone, and only an expectation asserts",
            ),
            // fails when: the check of `alone` moves above the check of `form`
            (
                "a fault of the form beats a reading alone that reached an assert",
                Facts {
                    form: vec![(
                        "assert-before-expectation".to_owned(),
                        "assert ready runs before the first expectation".to_owned(),
                    )],
                    expectations: vec![
                        read(1, true),
                        Expectation {
                            alone: Some(Verdict::Refused),
                            ..unread(2)
                        },
                    ],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [assert-before-expectation] assert ready runs \
                 before the first expectation",
            ),
            // fails when: the check of `with` is deleted
            (
                "a raise from a with's entry or cleanup is failed, not raised",
                Facts {
                    called: raised("OSError: no such file"),
                    with: Some("with opened(path) as handle:".to_owned()),
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "failed: with opened(path) as handle:",
            ),
            // fails when: the check of `mark` is deleted
            (
                "a marked assert that did not hold is failed, not raised",
                Facts {
                    called: Called::Raised {
                        exception: "AssertionError".to_owned(),
                        notes: vec![],
                        whence: None,
                        assertion: true,
                    },
                    mark: Some(("assert ready".to_owned(), false)),
                    stated: true,
                    ..Facts::default()
                },
                "failed: assert ready",
            ),
            // fails when: the check of `path` moves above the check of `called`
            (
                "a raise beats a fault of the paths",
                Facts {
                    called: raised("ValueError: v"),
                    path: vec![one_way(4)],
                    stated: true,
                    ..Facts::default()
                },
                "raised: ValueError: v",
            ),
            // fails when: the check of `warned` moves above the check of `called`
            (
                "a raise beats an unexpected warning",
                Facts {
                    called: raised("ValueError: v"),
                    warned: vec![loud(3)],
                    stated: true,
                    ..Facts::default()
                },
                "raised: ValueError: v",
            ),
            // fails when: the check of `warned` moves above the check of `form`
            (
                "a fault of the form beats an unexpected warning",
                Facts {
                    form: vec![(
                        "assert-before-expectation".to_owned(),
                        "assert ready runs before the first expectation".to_owned(),
                    )],
                    warned: vec![loud(3)],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [assert-before-expectation] assert ready runs \
                 before the first expectation",
            ),
        ]
    }

    /// A `UserWarning` that the line `line` of a test led to, as the facts
    /// hold it.
    fn loud(line: usize) -> (usize, String) {
        (
            line,
            format!("line {line} gave UserWarning: loud (test_x.py:2)"),
        )
    }

    /// The line of a case whose one warning is [`loud`] of line 3.
    const LOUD: &str = "project error: [unexpected-warning] line 3 gave UserWarning: loud \
                        (test_x.py:2), and a test expects a warning by warns";

    /// The rows of steps 5, 6 and 8, which read the paths and the readings.
    fn rows_of_the_readings() -> Vec<Line<'static>> {
        vec![
            // fails when: the check of the readings that differ moves above the
            // check of `path`
            (
                "two faults of the paths, joined, beat two readings that differ",
                Facts {
                    path: vec![one_way(4)],
                    swallowed: vec![swallowed(6, 7, 7)],
                    expectations: vec![Expectation {
                        alone: Some(Verdict::Fails),
                        ..read(1, true)
                    }],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [second-path] line 4 went one way only, and the lines \
                 before the first expectation take one path; [swallowed-raise] the with \
                 at line 6 swallowed a raise, and line 7 did not run",
            ),
            // fails when: the check of the readings that differ is deleted
            (
                "two readings that differ beat an expectation that did not hold",
                Facts {
                    expectations: vec![
                        Expectation {
                            alone: Some(Verdict::Fails),
                            ..read(1, true)
                        },
                        read(2, false),
                    ],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [readings-differ] assert x == 1 holds after the \
                 expectations before it, and not when read alone",
            ),
            // fails when: the check of the readings that differ moves above the
            // check of `warned`
            (
                "an unexpected warning beats two readings that differ",
                Facts {
                    warned: vec![loud(3)],
                    expectations: vec![Expectation {
                        alone: Some(Verdict::Fails),
                        ..read(1, true)
                    }],
                    stated: true,
                    ..Facts::default()
                },
                LOUD,
            ),
            // fails when: `warned` is read below the readings in order
            (
                "an unexpected warning beats an expectation that did not hold",
                Facts {
                    warned: vec![loud(3)],
                    expectations: vec![read(1, false)],
                    stated: true,
                    ..Facts::default()
                },
                LOUD,
            ),
            // fails when: `of_the_readings` quotes the expectations before the
            // missed `try`s
            (
                "a missed try and an expectation that did not hold are quoted, the try first",
                Facts {
                    expectations: vec![read(1, false)],
                    missed: vec![
                        "the try at line 3 expects KeyError, and the statement did not raise it"
                            .to_owned(),
                    ],
                    stated: true,
                    ..Facts::default()
                },
                "failed: the try at line 3 expects KeyError, and the statement did not \
                 raise it, assert x == 1",
            ),
            // fails when: `of_the_readings` gives "no expectation ran" whatever
            // `stated` holds
            (
                "a test that states no expectation and runs none is a project error",
                Facts::default(),
                "project error: [no-expectation] no expectation stated",
            ),
            // fails when: `of_the_readings` gives `passed` when no expectation
            // ran, in place of the project error
            (
                "a test that states an expectation and runs none is a project error",
                Facts {
                    stated: true,
                    ..Facts::default()
                },
                "project error: [no-expectation] no expectation ran",
            ),
            // fails when: `of_the_readings` quotes each expectation, held or not
            (
                "a case whose expectations each held passed",
                Facts {
                    expectations: vec![read(1, true), read(2, true)],
                    stated: true,
                    ..Facts::default()
                },
                "passed",
            ),
        ]
    }

    /// The rows of an expectation that a reader or a replay read alone, and
    /// that the case did not read in order: steps 6 and 8.
    fn rows_read_alone_only() -> Vec<Line<'static>> {
        vec![
            // fails when: a reading alone of an expectation with no reading in
            // order counts as a reading that differs
            (
                "a reading alone of an expectation that the case did not read in order \
                 differs from none",
                Facts {
                    expectations: vec![
                        read(1, true),
                        Expectation {
                            alone: Some(Verdict::Holds),
                            ..unread(2)
                        },
                    ],
                    stated: true,
                    ..Facts::default()
                },
                "passed",
            ),
            // fails when: `of_the_readings` counts a reading alone or a replay
            // as an expectation that ran
            (
                "a test whose expectations were read only alone, or wait for a replay, ran none",
                Facts {
                    expectations: vec![
                        Expectation {
                            alone: Some(Verdict::Holds),
                            ..unread(1)
                        },
                        owed(2),
                    ],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [no-expectation] no expectation ran",
            ),
        ]
    }

    /// The rows of a fork that failed, which step 7 reads after the paths and
    /// the readings that differ.
    fn rows_of_a_fork() -> Vec<Line<'static>> {
        vec![
            // fails when: the check of `refused` is deleted
            (
                "a fork that failed beats an expectation that did not hold",
                Facts {
                    refused: Some(
                        "purba cannot fork to read an expectation alone: EAGAIN".to_owned(),
                    ),
                    expectations: vec![read(1, false), owed(2)],
                    stated: true,
                    ..Facts::default()
                },
                "project error: purba cannot fork to read an expectation alone: EAGAIN",
            ),
            // fails when: the check of `refused` moves above the check of `path`
            (
                "a fault of the paths beats a fork that failed",
                Facts {
                    path: vec![one_way(4)],
                    refused: Some(
                        "purba cannot fork to read an expectation alone: EAGAIN".to_owned(),
                    ),
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [second-path] line 4 went one way only, and the lines \
                 before the first expectation take one path",
            ),
            // fails when: the check of `refused` moves above the check of
            // `warned`
            (
                "an unexpected warning beats a fork that failed",
                Facts {
                    warned: vec![loud(3)],
                    refused: Some(
                        "purba cannot fork to read an expectation alone: EAGAIN".to_owned(),
                    ),
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                LOUD,
            ),
            // fails when: the check of `refused` moves above the check of the
            // readings that differ
            (
                "two readings that differ beat a fork that failed",
                Facts {
                    refused: Some(
                        "purba cannot fork to read an expectation alone: EAGAIN".to_owned(),
                    ),
                    expectations: vec![
                        Expectation {
                            alone: Some(Verdict::Fails),
                            ..read(1, true)
                        },
                        owed(2),
                    ],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [readings-differ] assert x == 1 holds after the \
                 expectations before it, and not when read alone",
            ),
        ]
    }

    #[test]
    fn a_fault_that_another_fact_explains_gives_no_clause() {
        for (row, facts, gives) in rows_of_the_filter()
            .into_iter()
            .chain(rows_of_the_sort())
            .chain(rows_of_the_warnings())
        {
            assert_eq!(line(&facts), gives, "{row}");
        }
    }

    /// The rows of the faults that another fact explains.
    fn rows_of_the_filter() -> Vec<Line<'static>> {
        vec![
            // fails when: the check of `swallowed` is deleted from the filter
            (
                "a line that a swallowing with skipped gives only the clause of the with",
                Facts {
                    path: vec![not_run(7), not_run(8)],
                    swallowed: vec![swallowed(6, 7, 8)],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [swallowed-raise] the with at line 6 swallowed a raise, \
                 and line 7 did not run",
            ),
            // fails when: the check of `except` is deleted from the filter
            (
                "a line in the except of a try of one path gives no clause",
                Facts {
                    path: vec![not_run(6)],
                    tries: vec![one_path(4..=6, 6..=6)],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "passed",
            ),
            // fails when: the filter drops a fault that reached other code
            (
                "a line that a swallowing with skipped keeps a fault that it reached in a helper",
                Facts {
                    path: vec![reached(7, 2, "key")],
                    swallowed: vec![swallowed(6, 7, 7)],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [swallowed-raise] the with at line 6 swallowed a raise, \
                 and line 7 did not run; [second-path] line 7 reaches line 2 of key, \
                 which did not run, and the lines before the first expectation take one \
                 path",
            ),
            // fails when: the filter of an `except` drops a fault that reached
            // other code
            (
                "an except of a try of one path keeps a fault that it reached in a helper",
                Facts {
                    path: vec![reached(6, 2, "key")],
                    tries: vec![one_path(4..=6, 6..=6)],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [second-path] line 6 reaches line 2 of key, which did not \
                 run, and the lines before the first expectation take one path",
            ),
            // fails when: the filter drops a fault of the line after the last
            // line that a swallowing with skipped
            (
                "a fault of the line after the last line that a with skipped stays",
                Facts {
                    path: vec![one_way(9)],
                    swallowed: vec![swallowed(6, 8, 8)],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [swallowed-raise] the with at line 6 swallowed a raise, \
                 and line 8 did not run; [second-path] line 9 went one way only, and the \
                 lines before the first expectation take one path",
            ),
        ]
    }

    /// The rows of the order of the faults, and of their repeats.
    fn rows_of_the_sort() -> Vec<Line<'static>> {
        vec![
            // fails when: the faults are not sorted by their lines
            (
                "the faults come in the order of their lines",
                Facts {
                    path: vec![not_run(9), one_way(3)],
                    swallowed: vec![swallowed(6, 7, 7)],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [second-path] line 3 went one way only, and the lines \
                 before the first expectation take one path; [swallowed-raise] the with \
                 at line 6 swallowed a raise, and line 7 did not run; [second-path] line \
                 9 did not run, and the lines before the first expectation take one path",
            ),
            // fails when: the repeats of a fault are not dropped
            (
                "a fault that the facts hold twice gives one clause",
                Facts {
                    path: vec![not_run(3), not_run(3)],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [second-path] line 3 did not run, and the lines before \
                 the first expectation take one path",
            ),
            // fails when: a swallowing with sorts at the first line that it
            // skipped
            (
                "a swallowing with sorts at its own line, before a fault of the line that raised",
                Facts {
                    path: vec![one_way(7)],
                    swallowed: vec![swallowed(6, 8, 8)],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [swallowed-raise] the with at line 6 swallowed a raise, \
                 and line 8 did not run; [second-path] line 7 went one way only, and the \
                 lines before the first expectation take one path",
            ),
            // fails when: the sort leaves out the line that a fault reached
            (
                "two faults of one line sort by the lines that they reached, as numbers",
                Facts {
                    path: vec![reached(5, 12, "key"), reached(5, 9, "key")],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [second-path] line 5 reaches line 9 of key, which did not \
                 run, and the lines before the first expectation take one path; \
                 [second-path] line 5 reaches line 12 of key, which did not run, and the \
                 lines before the first expectation take one path",
            ),
        ]
    }

    /// The rows of the order of the warnings, among the faults of the paths.
    fn rows_of_the_warnings() -> Vec<Line<'static>> {
        vec![
            // fails when: the warnings sort after each fault of the paths,
            // whatever their line
            (
                "a warning above a fault of the paths comes first",
                Facts {
                    warned: vec![loud(3)],
                    path: vec![one_way(5)],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [unexpected-warning] line 3 gave UserWarning: loud \
                 (test_x.py:2), and a test expects a warning by warns; [second-path] line \
                 5 went one way only, and the lines before the first expectation take one \
                 path",
            ),
            // fails when: each warning sorts at its own line, as a clause of
            // its own
            (
                "the warnings join as one clause at the line of the first, around a fault of \
                 the paths",
                Facts {
                    warned: vec![loud(3), loud(9)],
                    path: vec![one_way(5)],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [unexpected-warning] line 3 gave UserWarning: loud \
                 (test_x.py:2); line 9 gave UserWarning: loud (test_x.py:2), and a test \
                 expects a warning by warns; [second-path] line 5 went one way only, and the \
                 lines before the first expectation take one path",
            ),
            // fails when: the warnings sort by their words
            (
                "two warnings of one line keep their turn",
                Facts {
                    warned: vec![
                        (4, "line 4 gave UserWarning: a (test_x.py:2)".to_owned()),
                        (
                            4,
                            "line 4 gave DeprecationWarning: b (test_x.py:3)".to_owned(),
                        ),
                    ],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                "project error: [unexpected-warning] line 4 gave UserWarning: a \
                 (test_x.py:2); line 4 gave DeprecationWarning: b (test_x.py:3), and a test \
                 expects a warning by warns",
            ),
        ]
    }

    #[test]
    fn a_suppressed_fault_gives_a_warning_and_the_case_goes_on() {
        let words = "the with at line 3 swallowed a raise, and line 4 did not run";
        let rows: Vec<Row<'_>> = vec![
            // fails when: `clause` gives back the clause of a check that a
            // suppression reaches, in place of the warning
            (
                "a suppressed fault of the paths gives a warning, and the case passes",
                Facts {
                    swallowed: vec![swallowed(3, 4, 4)],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                &[("swallowed-raise", "the act once swallowed a raise")],
                (
                    "passed".to_owned(),
                    vec![format!("[swallowed-raise] {words}")],
                    true,
                ),
            ),
            // fails when: `judged` is set before the check of `called`
            (
                "a raise stops the order before it judges a suppression",
                Facts {
                    called: raised("ValueError: v"),
                    swallowed: vec![swallowed(3, 4, 4)],
                    stated: true,
                    ..Facts::default()
                },
                &[("swallowed-raise", "the act once swallowed a raise")],
                ("raised: ValueError: v".to_owned(), vec![], false),
            ),
            // fails when: the warnings of the load take the rule, or come after
            // the warnings of the case
            (
                "a suppression joins the warnings of the load and of the case in one warning",
                Facts {
                    loaded: vec![
                        "importing the file gave UserWarning: early (test_x.py:1)".to_owned(),
                    ],
                    warned: vec![loud(3)],
                    expectations: vec![read(1, true)],
                    stated: true,
                    ..Facts::default()
                },
                &[(
                    "unexpected-warning",
                    "the module loads a library that warns",
                )],
                (
                    "passed".to_owned(),
                    vec![
                        "[unexpected-warning] importing the file gave UserWarning: early \
                         (test_x.py:1); line 3 gave UserWarning: loud (test_x.py:2), and a \
                         test expects a warning by warns"
                            .to_owned(),
                    ],
                    true,
                ),
            ),
        ];
        for (row, facts, suppressions, gives) in rows {
            assert_eq!(warned(&facts, suppressions), gives, "{row}");
        }
    }

    #[test]
    fn a_suppression_reaches_a_line_beside_the_outcome() {
        let left = "the case left a process alive (pid 7: sleep 20), which is ended";
        let reason: &[(&str, &str)] = &[("process-left-alive", "the driver stays up")];
        let called = |called| Facts {
            called,
            expectations: vec![read(1, true)],
            stated: true,
            ..Facts::default()
        };
        // Each row: the check of the line, the facts, the suppressions, the
        // lines that stay, and the warnings.
        for (row, check, facts, suppressions, lines, warnings) in [
            (
                "a line whose check no suppression names stays a project error",
                Some("process-left-alive"),
                called(Called::Returned),
                &[][..],
                vec![format!("project error: [process-left-alive] {left}")],
                vec![],
            ),
            (
                "a suppression of its check turns the line into a warning",
                Some("process-left-alive"),
                called(Called::Returned),
                reason,
                vec![],
                vec![format!("[process-left-alive] {left}")],
            ),
            (
                "so it does beside a raise, where the order judges no suppression",
                Some("process-left-alive"),
                called(raised("ValueError: v")),
                reason,
                vec![],
                vec![format!("[process-left-alive] {left}")],
            ),
            (
                "a line with no check stays",
                None,
                called(Called::Returned),
                reason,
                vec![format!("project error: {left}")],
                vec![],
            ),
            (
                "a line of a check that no suppression reaches stays",
                Some("stock-left-changed"),
                called(Called::Returned),
                &[("stock-left-changed", "the stock is slow")],
                vec![format!("project error: [stock-left-changed] {left}")],
                vec![],
            ),
        ] {
            let mut case = Case::of(facts);
            case.lines.push(crate::facts::Line {
                check: check.map(str::to_owned),
                words: left.to_owned(),
                rows: None,
                charges: Step::Test,
                ends_replays: false,
            });
            let decided = order(case, suppressions);
            let stays: Vec<String> = decided
                .lines
                .into_iter()
                .map(|line| line.error().line())
                .collect();
            let gives: Vec<String> = decided
                .suppressed
                .warnings
                .iter()
                .map(|warning| format!("[{}] {}", warning.check, warning.words))
                .collect();

            assert_eq!((stays, gives), (lines, warnings), "{row}");
        }
    }

    /// The line of a project error of `clause`.
    fn error(clause: &str) -> String {
        format!("project error: {clause}")
    }

    /// The line of a project error of `clause` that ends with the shape of a
    /// `try` of one path.
    fn hinted(clause: &str) -> String {
        format!("project error: {clause}; {ONE_PATH}")
    }

    #[test]
    fn a_known_failure_turns_only_failed_and_passed() {
        let reason = Some("parser #487");
        let failed = || {
            Ok(Kind::Failed {
                asserts: vec![Quote::alone("assert 1 == 2".to_owned())],
            })
        };
        let raised = || {
            Ok(Kind::Raised {
                exception: "KeyError: 'k'".to_owned(),
                whence: None,
            })
        };
        let error = || Err(Error::project("[readings-differ] assert x == 1".to_owned()));
        for (row, own, known_failure, gives) in [
            (
                "failed under the mark",
                failed(),
                reason,
                "known failure: parser #487",
            ),
            (
                "passed under the mark",
                Ok(Kind::Passed),
                reason,
                "a known failure passed",
            ),
            (
                "a raise under the mark",
                raised(),
                reason,
                "raised: KeyError: 'k'",
            ),
            (
                "skipped under the mark",
                Ok(Kind::Skipped {
                    reason: "the parser is off".to_owned(),
                }),
                reason,
                "skipped: the parser is off",
            ),
            (
                "an interrupt under the mark",
                Ok(Kind::Interrupted),
                reason,
                "interrupted",
            ),
            (
                "a project error under the mark",
                error(),
                reason,
                "project error: [readings-differ] assert x == 1",
            ),
            (
                "failed with no mark",
                failed(),
                None,
                "failed: assert 1 == 2",
            ),
            ("passed with no mark", Ok(Kind::Passed), None, "passed"),
        ] {
            assert_eq!(shown(marked(own, known_failure)), gives, "{row}");
        }
    }

    #[test]
    fn the_hint_ends_a_line_only_for_a_fault_it_names_in_a_try_of_another_shape() {
        for (row, facts, suppressions, gives) in hint_rows_of_a_line()
            .into_iter()
            .chain(hint_rows_of_a_branch())
            .chain(hint_rows_of_a_with())
            .chain(hint_rows_of_a_with_across_a_try())
        {
            assert_eq!(warned(&facts, suppressions), gives, "{row}");
        }
    }

    /// The rows of the hint for a branch of the test that went one way only.
    fn hint_rows_of_a_branch() -> Vec<Row<'static>> {
        vec![
            // fails when: the hint reads only a line that did not run
            (
                "a branch of a try of another shape that went one way gives the hint",
                Facts {
                    path: vec![one_way(5)],
                    tries: vec![another_shape(4..=7)],
                    stated: true,
                    ..Facts::default()
                },
                &[],
                (
                    hinted(&format!(
                        "[second-path] line 5 went one way only, and {RULE}"
                    )),
                    vec![],
                    true,
                ),
            ),
            // fails when: the hint reads only the first try that holds the line
            (
                "a line of a try of one path inside a try of another shape gives the hint",
                Facts {
                    path: vec![one_way(4)],
                    tries: vec![one_path(3..=6, 5..=6), another_shape(2..=9)],
                    stated: true,
                    ..Facts::default()
                },
                &[],
                (
                    hinted(&format!(
                        "[second-path] line 4 went one way only, and {RULE}"
                    )),
                    vec![],
                    true,
                ),
            ),
        ]
    }

    /// The rows of the hint for a swallowing `with` whose skipped lines and a
    /// `try` of another shape only partly overlap.
    fn hint_rows_of_a_with_across_a_try() -> Vec<Row<'static>> {
        let with_at = |skipped: usize| {
            hinted(&format!(
                "[swallowed-raise] the with at line 6 swallowed a raise, and line {skipped} \
                 did not run"
            ))
        };
        vec![
            // fails when: a swallowing with gives the hint only when the try
            // holds the last line that it skipped
            (
                "a with whose skipped lines start inside a try of another shape gives the hint",
                Facts {
                    swallowed: vec![swallowed(6, 9, 12)],
                    tries: vec![another_shape(7..=11)],
                    stated: true,
                    ..Facts::default()
                },
                &[],
                (with_at(9), vec![], true),
            ),
            // fails when: a swallowing with gives the hint only when the try
            // holds the first line that it skipped
            (
                "a with whose skipped lines hold a try of another shape gives the hint",
                Facts {
                    swallowed: vec![swallowed(6, 8, 13)],
                    tries: vec![another_shape(10..=12)],
                    stated: true,
                    ..Facts::default()
                },
                &[],
                (with_at(8), vec![], true),
            ),
            // fails when: the lines that a swallowing with skipped must overlap
            // a try by more than one line
            (
                "a with whose first skipped line is the last line of a try gives the hint",
                Facts {
                    swallowed: vec![swallowed(6, 11, 12)],
                    tries: vec![another_shape(7..=11)],
                    stated: true,
                    ..Facts::default()
                },
                &[],
                (with_at(11), vec![], true),
            ),
            // fails when: a swallowing with gives no hint for a try that starts
            // on the last line that it skipped
            (
                "a with whose last skipped line is the first line of a try gives the hint",
                Facts {
                    swallowed: vec![swallowed(6, 8, 10)],
                    tries: vec![another_shape(10..=12)],
                    stated: true,
                    ..Facts::default()
                },
                &[],
                (with_at(8), vec![], true),
            ),
            // fails when: the hint reads the lines of a swallowing with from the
            // line of the with, or from the line after it
            (
                "a try between a with and the first line that it skipped gives no hint",
                Facts {
                    swallowed: vec![swallowed(6, 11, 11)],
                    tries: vec![another_shape(7..=10)],
                    stated: true,
                    ..Facts::default()
                },
                &[],
                (
                    error(
                        "[swallowed-raise] the with at line 6 swallowed a raise, and line 11 \
                         did not run",
                    ),
                    vec![],
                    true,
                ),
            ),
        ]
    }

    /// The rows of the hint for a fault of a line of the test.
    fn hint_rows_of_a_line() -> Vec<Row<'static>> {
        vec![
            // fails when: the order never adds the hint
            (
                "a line of a try of another shape that did not run gives the hint",
                Facts {
                    path: vec![not_run(5)],
                    tries: vec![another_shape(4..=7)],
                    stated: true,
                    ..Facts::default()
                },
                &[],
                (
                    hinted(&format!("[second-path] line 5 did not run, and {RULE}")),
                    vec![],
                    true,
                ),
            ),
            // fails when: the check of `except.is_none()` is deleted from the hint
            (
                "a line of a try of one path that did not run gives no hint",
                Facts {
                    path: vec![not_run(5)],
                    tries: vec![one_path(4..=7, 6..=7)],
                    stated: true,
                    ..Facts::default()
                },
                &[],
                (
                    error(&format!("[second-path] line 5 did not run, and {RULE}")),
                    vec![],
                    true,
                ),
            ),
            // fails when: the check of `reached` is deleted from the hint
            (
                "a fault that a line of a try of another shape reached in a helper gives no hint",
                Facts {
                    path: vec![reached(5, 2, "key")],
                    tries: vec![another_shape(4..=6)],
                    stated: true,
                    ..Facts::default()
                },
                &[],
                (
                    error(&format!(
                        "[second-path] line 5 reaches line 2 of key, which did not run, and {RULE}"
                    )),
                    vec![],
                    true,
                ),
            ),
            // fails when: the hint reads a fault of the paths that a suppression
            // took
            (
                "a suppressed fault in a try of another shape gives no hint to a swallowing with",
                Facts {
                    path: vec![not_run(9), not_run(14)],
                    swallowed: vec![swallowed(12, 14, 14)],
                    tries: vec![another_shape(7..=11)],
                    stated: true,
                    ..Facts::default()
                },
                &[("second-path", "the loop once read names")],
                (
                    error(
                        "[swallowed-raise] the with at line 12 swallowed a raise, and line 14 \
                         did not run",
                    ),
                    vec![format!("[second-path] line 9 did not run, and {RULE}")],
                    true,
                ),
            ),
        ]
    }

    /// The rows of the hint for a `with` that swallowed a raise.
    fn hint_rows_of_a_with() -> Vec<Row<'static>> {
        vec![
            // fails when: the hint reads a swallowing with that a suppression took
            (
                "a suppressed with that skipped a try of another shape gives no hint",
                Facts {
                    path: vec![not_run(2), not_run(9)],
                    swallowed: vec![swallowed(6, 8, 11)],
                    tries: vec![another_shape(8..=11)],
                    stated: true,
                    ..Facts::default()
                },
                &[("swallowed-raise", "the act once swallowed a raise")],
                (
                    error(&format!("[second-path] line 2 did not run, and {RULE}")),
                    vec![
                        "[swallowed-raise] the with at line 6 swallowed a raise, and line 8 \
                         did not run"
                            .to_owned(),
                    ],
                    true,
                ),
            ),
            // fails when: a swallowing with is read at the line of the with, in
            // place of the lines that it skipped
            (
                "a with that skipped a whole try of another shape gives the hint",
                Facts {
                    path: vec![not_run(8), not_run(9), not_run(11)],
                    swallowed: vec![swallowed(6, 8, 11)],
                    tries: vec![another_shape(8..=11)],
                    stated: true,
                    ..Facts::default()
                },
                &[],
                (
                    hinted(
                        "[swallowed-raise] the with at line 6 swallowed a raise, and line 8 \
                         did not run",
                    ),
                    vec![],
                    true,
                ),
            ),
            // fails when: a swallowing with gives the hint only when the try lies
            // inside the lines that it skipped
            (
                "a with inside a try of another shape gives the hint",
                Facts {
                    swallowed: vec![swallowed(6, 8, 8)],
                    tries: vec![another_shape(5..=10)],
                    stated: true,
                    ..Facts::default()
                },
                &[],
                (
                    hinted(
                        "[swallowed-raise] the with at line 6 swallowed a raise, and line 8 \
                         did not run",
                    ),
                    vec![],
                    true,
                ),
            ),
            // fails when: a swallowing with gives the hint whatever its lines
            (
                "a with that skipped no line of a try of another shape gives no hint",
                Facts {
                    swallowed: vec![swallowed(6, 8, 9)],
                    tries: vec![another_shape(2..=4), another_shape(10..=12)],
                    stated: true,
                    ..Facts::default()
                },
                &[],
                (
                    error(
                        "[swallowed-raise] the with at line 6 swallowed a raise, and line 8 \
                         did not run",
                    ),
                    vec![],
                    true,
                ),
            ),
        ]
    }
}
