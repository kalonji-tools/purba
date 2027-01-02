//! The run: purba's side of each module and of each of its tests. For each
//! module, purba or the holder of its libraries forks a zygote, which loads the module once
//! and then forks a process for each test that purba names to it. Each process writes what it
//! found to purba as frames, on a pipe for each case that can run at once. The code that runs
//! in those processes is in `worker.rs`.
//!
//! When a Python thread other than the main one, or a process, is alive after the load,
//! or the load left a file descriptor or a shared mapping that the zygote did not hold
//! before it, the zygote forks no test. The module then gets a zygote that loads
//! nothing, and each test's process loads the module before its test.
//!
//! purba waits in one loop, [`Zygote::event`]. A load, the cases that run and the end of a
//! zygote each take what it gives, one [`Event`] at a time. Outside the loop, purba waits for
//! the process of a stock that the cases of a run share, in `shared.rs`. It also waits there
//! for a holder, in `process/holder.rs`: for its libraries, its answer and its end.
//!
//! [`hand`] hands on what each test's process gives, each module that stopped
//! before its tests, the tests that the end of their module's process blocked, and
//! each line beside an outcome or a load. It also hands on each test that an
//! interrupt left unreached.

use std::collections::{BTreeMap, VecDeque};
use std::fmt::Display;
use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::ops::ControlFlow;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

use purba_assertion::Reads;
use purba_config::{FromRoot, Seconds};
use purba_errors::{Error, Outcome, Suppressed};
use purba_fixtures::Changed;
use purba_fixtures::shared::Want;

use crate::facts::{Called, Facts, Line, Step};
use crate::frame::{Message, Share};
use crate::limit;
use crate::outcome::{Next, Reading, Sent};
use crate::process::{
    Child, Forked, Held, Holders, Role, Timed, Wake, Wrote, fork, gone, lost, waiting, wake,
    write_to,
};
use crate::worker::{self, directory};
use crate::{Dials, Module, Purba, interrupt, outcome, process};

mod shared;
mod tree;

use shared::{Beside, Differing, Gives, Seen, Shared, Taker};
use tree::{Span, Tree};

/// A selected test, as its caller hands it: its identity, which comes back
/// beside what the test gave, the name of its function, and what it carries
/// into its run beside each stock that blocks it.
pub struct Test<T> {
    pub id: T,
    pub function: String,
    pub suppressions: Vec<(&'static str, String)>,
    pub known_failure: Option<String>,
    pub case: Option<String>,
    /// The time limit that the test sets for each of its cases, if it sets one.
    pub limit: Option<Seconds>,
    /// The line that the terminal shows each time that the case calls a debugger.
    pub stop_line: String,
}

impl<T> Test<T> {
    /// The test `id`, whose function is `function`, and which carries nothing.
    #[must_use]
    pub fn new(id: T, function: impl Into<String>) -> Self {
        Self {
            id,
            function: function.into(),
            suppressions: Vec::new(),
            known_failure: None,
            case: None,
            limit: None,
            stop_line: String::new(),
        }
    }

    /// What the test carries into its run, beside each stock of `blocked`. `limit` is the
    /// time limit of the run.
    fn marks<'a>(&'a self, blocked: &'a [Changed], limit: Seconds) -> Marks<'a> {
        Marks {
            suppressions: self
                .suppressions
                .iter()
                .map(|(check, reason)| (*check, reason.as_str()))
                .collect(),
            known_failure: self.known_failure.as_deref(),
            case: self.case.as_deref(),
            blocked,
            limit: self.limit.unwrap_or(limit).get(),
            stop_line: &self.stop_line,
            at: 0,
            label: String::new(),
        }
    }
}

/// What `hand` hands on: a test with what it gave, a module that stopped
/// before its tests, a line beside an outcome or a load, or an unreached test.
/// Each test is the identity that its caller gave.
pub enum Handed<T> {
    /// A test that ran, beside its outcome, or the error that it gave in
    /// place of one, and what the suppressions of its case gave.
    Test(T, Result<Outcome, Error>, Suppressed),
    /// A module that stopped before any test of it ran, by its path: the error
    /// that stopped it, the error of each thread that its load took, what the load
    /// wrote, and each of its tests, which no call reached.
    Stopped {
        path: FromRoot,
        error: Error,
        threads: Vec<Error>,
        wrote: Option<Wrote>,
        tests: Vec<T>,
    },
    /// The tests of a module that no call reached, because the module's process
    /// ended after a test of it ran, by its path: the error of that end,
    /// whether the line of that test named it, and each test left.
    Ended {
        path: FromRoot,
        error: Error,
        named: bool,
        tests: Vec<T>,
    },
    /// A line beside an outcome that charges a test, beside the test. It blocks
    /// no test.
    TestLine(T, Error),
    /// A line beside an outcome or a load that charges a module, beside the
    /// module's path. It blocks no test.
    ModuleLine(FromRoot, Error),
    /// A test that the run never reached, because an interrupt stopped the run.
    Unreached(T),
    /// A test that takes a stock that an earlier case left changed or
    /// unchecked, beside the words that block it. It never ran.
    Blocked(T, String),
    /// What the last test that `hand` handed on wrote, after each line of its case.
    Wrote(Wrote),
    /// What a load that passed wrote, after each of its lines, or what the module's own
    /// process wrote as it ended. `lined` says whether a line of the module stands above
    /// it, and `interrupted` whether an interrupt landed in the load.
    LoadWrote {
        wrote: Wrote,
        lined: bool,
        interrupted: bool,
    },
}

/// Asks for a loaded zygote for each module of `modules` that has a test.
/// Runs each of its tests, in order, in a process that the zygote forks.
///
/// The path of each module starts at `root`. `folder` is the folder that the
/// run started in, and `pythonpath` holds the folders that each load puts on
/// `sys.path`. See [`attach`](crate::attach). `dials` holds what the dials of execution set.
///
/// A module runs up to as many cases at once as `dials` says. `each` still takes them in the
/// order of `modules`. A test that takes a stock, or that suppresses `file-changed-in-tree`,
/// runs alone, and so does each test of a module that each test's process loads again. Once
/// `each` breaks while cases run, `hand` interrupts them.
///
/// The zygote loads the module once. When the load leaves a Python thread or a
/// process alive, a file descriptor or a shared mapping, each test's process loads the
/// module again. `each` takes what each test's process gives.
///
/// When a module stops before its tests, `each` takes it once, with its error,
/// the error of each thread that its load took, and its tests, and no test of
/// it runs. A module stops when purba cannot fork its zygote, when its load fails, or
/// when its zygote ends before it is ready. Once `each` breaks, nothing further runs,
/// and `hand` returns the break. Else it returns whether the code of a module ran.
///
/// When the module's process ends after a test of it ran, `each` takes the
/// tests left once, with that end, and no test left runs.
///
/// After each load and each test, `each` takes each line beside it, with the
/// test or the module that the line charges. After a load, they come before
/// the first test.
///
/// Before each load and each test, `hand` asks whether purba's signal handler
/// kept an interrupt. Once it did, `each` takes each test left, of each module
/// left, as unreached. Nothing further loads or runs. When the interrupt lands
/// in a load, `each` takes no project error of the load.
///
/// A panic that crosses the load of a module or the run of a test gives that
/// module or that test an internal error.
///
/// A stock that the `restore` of a case left changed or unchecked blocks each
/// later test that takes it, in this module and in each later one. `each`
/// takes such a test as blocked, with words that name the case.
#[expect(
    clippy::disallowed_methods,
    reason = "hand is the one call of another part for a run"
)]
pub fn hand<T: Clone + Display, B>(
    root: &Path,
    folder: &Path,
    pythonpath: Vec<PathBuf>,
    dials: Dials,
    modules: Vec<(Module, Vec<Test<T>>)>,
    mut each: impl FnMut(Handed<T>) -> ControlFlow<B>,
) -> ControlFlow<B, bool> {
    crate::attach(
        root,
        folder,
        pythonpath,
        dials.seed,
        dials.limit,
        |purba: &Purba<'_>| {
            process::fill_streams();
            interrupt::counts();
            // Under a debugger that started before purba, each case has purba's own streams.
            let prompts = purba_kit::prompts(purba.py);
            let most = if prompts { 1 } else { dials.cases.max(1) };
            let seats = |tests: &Vec<Test<T>>| most.min(tests.len());
            let largest = modules.iter().map(|(_, tests)| seats(tests)).max();
            let _guard = process::Guard::start(largest.unwrap_or(0).max(1));
            let mut shared = Shared::new(purba);
            let mut ran = false;
            let mut blocked = Vec::new();
            let (modules, each_tests): (Vec<Module>, Vec<Vec<Test<T>>>) = modules
                .into_iter()
                .filter(|(_, tests)| !tests.is_empty())
                .unzip();
            let mut holders = Holders::new(purba, &modules);
            for (place, tests) in each_tests.into_iter().enumerate() {
                let module = &modules[place];
                let path = module.path.clone();
                let started = purba.zygote((&mut holders, place), seats(&tests), &mut ran, &shared);
                match started {
                    Started::Loaded(mut zygote, threads, wrote) => {
                        let (lined, interrupted) = (!threads.is_empty(), zygote.interrupted);
                        for error in threads {
                            each(Handed::ModuleLine(path.clone(), error))?;
                        }
                        if let Some(wrote) = wrote {
                            each(Handed::LoadWrote {
                                wrote,
                                lined,
                                interrupted,
                            })?;
                            zygote.seats[0].held.empty();
                        }
                        run(
                            purba,
                            &mut zygote,
                            module,
                            &tests,
                            &mut blocked,
                            &mut shared,
                            &mut each,
                        )?;
                        zygote.seats[0].held.starts();
                        let (past, wrote) = purba.ends(&mut zygote);
                        let lined = past.is_some();
                        if let Some(error) = past {
                            each(Handed::ModuleLine(path, error))?;
                        }
                        if let Some(wrote) = wrote {
                            each(Handed::LoadWrote {
                                wrote,
                                lined,
                                interrupted: false,
                            })?;
                        }
                    }
                    Started::Stopped(Stop {
                        error,
                        threads,
                        wrote,
                    }) => each(Handed::Stopped {
                        path,
                        error,
                        threads,
                        wrote,
                        tests: tests.into_iter().map(|test| test.id).collect(),
                    })?,
                    Started::Unreached(wrote) => {
                        if let Some(wrote) = wrote {
                            each(Handed::LoadWrote {
                                wrote,
                                lined: false,
                                interrupted: true,
                            })?;
                        }
                        for test in tests {
                            each(Handed::Unreached(test.id))?;
                        }
                    }
                }
            }
            shared.ends();
            beside(&mut shared, &[] as &[T], &mut each)?;
            ControlFlow::Continue(ran)
        },
    )
}

/// Hands `each` the error of each thread that the load of the module at `path`
/// took. Then runs each of `tests` in a process that `zygote` forks, and hands
/// `each` what it gives. Once the module's process ended, it hands each test
/// left as blocked by that end. `blocked` holds each stock that a case left
/// changed or unchecked, and gains each stock that a test of this module
/// leaves changed or unchecked, which names that test.
fn run<T: Clone + Display, B>(
    purba: &Purba<'_>,
    zygote: &mut Zygote,
    module: &Module,
    tests: &[Test<T>],
    blocked: &mut Vec<Changed>,
    shared: &mut Shared,
    each: &mut impl FnMut(Handed<T>) -> ControlFlow<B>,
) -> ControlFlow<B> {
    let path = module.path.clone();
    let alone = zygote.alone(purba, tests);
    let ids: Vec<T> = tests.iter().map(|test| test.id.clone()).collect();
    let mut at = 0;
    while let Some(test) = tests.get(at) {
        let beside_others = alone[at..].iter().take_while(|alone| !**alone).count();
        if beside_others > 1 {
            let some = at..at + beside_others;
            let mut group = Group::new(purba, zygote, &path, &tests[some.clone()], at);
            let ended = group.run(each)?;
            group.changed_files(each)?;
            if let Some((first, end)) = ended {
                return each(ended_at(path, end, &ids[first..]));
            }
            at = some.end;
            continue;
        }
        let marks = Marks {
            at,
            label: test.id.to_string(),
            ..test.marks(blocked, purba.limit)
        };
        zygote.seats[0].held.starts();
        let function = &test.function;
        let run = || zygote.run(function, &marks, Some((&mut *shared, module)));
        let gave = waiting(purba.py, run);
        let wrote = zygote.seats[0].held.text();
        match gave {
            Gave::Ended(end) => return each(ended_at(path, end, &ids[at..])),
            Gave::Ran(Ran { ref changed, .. }) => {
                blocked.extend(changed.iter().cloned().map(|stock| stock.left_by(&test.id)));
            }
            Gave::Blocked(_) | Gave::Unreached => {}
        }
        hands(&path, &test.id, gave, wrote, each)?;
        zygote.seats[0].held.empty();
        beside(shared, &ids, each)?;
        at += 1;
    }
    ControlFlow::Continue(())
}

/// The tests `left` of the module at `path`, which no call reached since its process ended.
fn ended_at<T: Clone>(path: FromRoot, end: End, left: &[T]) -> Handed<T> {
    Handed::Ended {
        path,
        error: end.error,
        named: end.named,
        tests: left.to_vec(),
    }
}

/// Hands `each` what the test `id` of the module at `path` gave, and what it `wrote`.
fn hands<T: Clone, B>(
    path: &FromRoot,
    id: &T,
    gave: Gave,
    wrote: Option<Wrote>,
    each: &mut impl FnMut(Handed<T>) -> ControlFlow<B>,
) -> ControlFlow<B> {
    match gave {
        Gave::Ran(ran) => {
            each(Handed::Test(id.clone(), ran.result, ran.suppressed))?;
            for line in ran.lines {
                each(match line.charges {
                    Step::Test => Handed::TestLine(id.clone(), line.error()),
                    Step::Load => Handed::ModuleLine(path.clone(), line.error()),
                })?;
            }
            wrote.map_or(ControlFlow::Continue(()), |wrote| {
                each(Handed::Wrote(wrote))
            })
        }
        Gave::Blocked(words) => each(Handed::Blocked(id.clone(), words)),
        // Its caller hands on each test left at once.
        Gave::Ended(_) => ControlFlow::Continue(()),
        Gave::Unreached => each(Handed::Unreached(id.clone())),
    }
}

/// Tests of a module in a row that take no stock, which run side by side.
///
/// purba starts the next one as a case ends, and hands each on in the order of the tests.
struct Group<'a, T> {
    purba: &'a Purba<'a>,
    zygote: &'a mut Zygote,
    path: &'a FromRoot,
    tests: &'a [Test<T>],
    /// The place of the first of them in the module.
    first: usize,
    /// What each test gave, and wrote, until purba hands it on.
    gave: Vec<Option<(Gave, Option<Wrote>)>>,
    /// Takes what a case wrote, so that the next case of its seat starts a text of its own.
    texts: Option<Held>,
    /// How many tests gave something.
    done: usize,
    /// How many tests purba handed on.
    shown: usize,
    /// The seat of the case that has the debugger.
    turn: Option<usize>,
    /// The seat of each case that waits for it.
    waits: Vec<usize>,
    /// When each case ran, by the place of its test.
    spans: BTreeMap<usize, Span>,
}

impl<'a, T: Clone + Display> Group<'a, T> {
    fn new(
        purba: &'a Purba<'a>,
        zygote: &'a mut Zygote,
        path: &'a FromRoot,
        tests: &'a [Test<T>],
        first: usize,
    ) -> Self {
        Self {
            purba,
            zygote,
            path,
            tests,
            first,
            gave: tests.iter().map(|_| None).collect(),
            texts: None,
            done: 0,
            shown: 0,
            turn: None,
            waits: Vec::new(),
            spans: BTreeMap::new(),
        }
    }

    /// Hands on a line of the module for the files that changed while the cases ran.
    fn changed_files<B>(
        self,
        each: &mut impl FnMut(Handed<T>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        if process::killed() {
            return ControlFlow::Continue(());
        }
        let spans: Vec<Span> = self.spans.into_values().collect();
        let tree = self.zygote.tree.as_mut();
        for words in tree.map_or_else(Vec::new, |tree| tree.beside(&spans)) {
            let line = Line {
                check: Some(CHANGED.to_owned()),
                words,
                rows: None,
                charges: Step::Load,
                ends_replays: false,
            };
            each(Handed::ModuleLine(self.path.clone(), line.error()))?;
        }
        ControlFlow::Continue(())
    }

    /// Runs each test. Gives the place of the first one that no call reached in the module,
    /// when the module's process ended before it.
    fn run<B>(
        &mut self,
        each: &mut impl FnMut(Handed<T>) -> ControlFlow<B>,
    ) -> ControlFlow<B, Option<(usize, End)>> {
        let marks: Vec<Marks<'_>> = self
            .tests
            .iter()
            .enumerate()
            .map(|(at, test)| Marks {
                at: self.first + at,
                label: test.id.to_string(),
                ..test.marks(&[], self.purba.limit)
            })
            .collect();
        let mut cases: Vec<Option<(usize, Case<'_>)>> =
            self.zygote.seats.iter().map(|_| None).collect();
        let mut next = 0;
        loop {
            match self.hands_on(each) {
                ControlFlow::Continue(None) => {}
                ControlFlow::Continue(ended) => return ControlFlow::Continue(ended),
                ControlFlow::Break(refused) => {
                    self.zygote.refused = true;
                    // The shell makes a background job ignore SIGINT.
                    process::reached(libc::SIGTERM);
                    return ControlFlow::Break(refused);
                }
            }
            if self.shown == self.tests.len() {
                return ControlFlow::Continue(None);
            }
            while next < self.tests.len() {
                let Some(seat) = cases.iter().position(Option::is_none) else {
                    break;
                };
                let (at, test) = (next, &self.tests[next]);
                next += 1;
                let mut case = Case::new(&test.function, &marks[at], Some(seat), None);
                let gave = self.zygote.stops().or_else(|| {
                    self.zygote.seats[seat].held.starts();
                    case.starts(self.zygote)
                });
                match gave {
                    None => cases[seat] = Some((at, case)),
                    Some(gave) => {
                        if matches!(gave, Gave::Ended(_)) {
                            next = self.tests.len();
                        }
                        self.takes(at, gave, None);
                    }
                }
            }
            if cases.iter().all(Option::is_none) {
                continue;
            }
            let zygote = &mut *self.zygote;
            let event = waiting(self.purba.py, || zygote.event());
            let of_one = match &event {
                Event::Frame(seat, Message::Stops) => {
                    self.waits.push(*seat);
                    continue;
                }
                Event::Frame(seat, _) => Some(*seat),
                Event::Ended(_) | Event::Interrupt => None,
            };
            let mut event = Some(event);
            for (seat, running) in cases.iter_mut().enumerate() {
                let Some((at, case)) = running else { continue };
                let told = match of_one {
                    Some(one) if one != seat => continue,
                    Some(_) => event.take(),
                    None => event.as_ref().and_then(Event::again),
                };
                let Some(gave) = told.and_then(|event| case.takes(self.zygote, event)) else {
                    continue;
                };
                let at = *at;
                if let Some(start) = case.started.filter(|_| self.zygote.seats[seat].started) {
                    let Test { function, case, .. } = &self.tests[at];
                    let name = case
                        .as_ref()
                        .map_or_else(|| function.clone(), |case| format!("{function}::{case}"));
                    let end = SystemTime::now();
                    self.spans.insert(at, Span { name, start, end });
                }
                *running = None;
                self.waits.retain(|waits| *waits != seat);
                if self.turn == Some(seat) {
                    self.turn = None;
                }
                self.takes(at, gave, Some(seat));
            }
        }
    }

    /// Keeps what the test at the place `at` gave, and what its case wrote at `seat`.
    fn takes(&mut self, at: usize, gave: Gave, seat: Option<usize>) {
        self.done += 1;
        let wrote = seat.and_then(|seat| {
            let held = &self.zygote.seats[seat].held;
            let wrote = held.text()?;
            if self.texts.is_none() {
                let made = directory::made_in_first("file", |folder| Held::open(folder, 0));
                self.texts = made.ok();
            }
            let kept = self.texts.as_ref().map(|texts| texts.keeps(wrote));
            held.empty();
            kept
        });
        self.gave[at] = Some((gave, wrote));
    }

    /// Hands on each test that is next in the order and gave something, while no case has the
    /// debugger. Then gives the debugger to the first case that waits for it. Gives the place
    /// of a test that the end of the module's process left, and that end.
    fn hands_on<B>(
        &mut self,
        each: &mut impl FnMut(Handed<T>) -> ControlFlow<B>,
    ) -> ControlFlow<B, Option<(usize, End)>> {
        if self.turn.is_some() {
            return ControlFlow::Continue(None);
        }
        while let Some((gave, wrote)) = self.gave.get_mut(self.shown).and_then(Option::take) {
            if let Gave::Ended(End { error, .. }) = gave {
                // Each case that met that end is decided now.
                let named = self.zygote.named;
                let first = self.first + self.shown;
                return ControlFlow::Continue(Some((first, End { error, named })));
            }
            hands(self.path, &self.tests[self.shown].id, gave, wrote, each)?;
            self.shown += 1;
        }
        if let Some(texts) = self.texts.as_ref().filter(|_| self.shown == self.done) {
            texts.empty();
        }
        if !self.waits.is_empty() {
            let seat = self.waits.remove(0);
            self.turn = Some(seat);
            process::give_turn(seat, true);
        }
        ControlFlow::Continue(None)
    }
}

/// Hands `each` what stands beside the outcome of no test that runs now: each line of a shared
/// stock, and what that stock wrote. `ids` holds each test of the module that ran.
fn beside<T: Clone, B>(
    shared: &mut Shared,
    ids: &[T],
    each: &mut impl FnMut(Handed<T>) -> ControlFlow<B>,
) -> ControlFlow<B> {
    if let Some(wrote) = shared.wrote.take() {
        each(Handed::Wrote(wrote))?;
    }
    for beside in std::mem::take(&mut shared.beside) {
        each(match beside {
            Beside::Test(at, error) => Handed::TestLine(ids[at].clone(), error),
            Beside::Module(path, error) => Handed::ModuleLine(path, error),
            Beside::Wrote(wrote) => Handed::Wrote(wrote),
        })?;
    }
    ControlFlow::Continue(())
}

/// A zygote that purba or a holder forked, seen from purba. A dropped zygote ends, and
/// purba waits for it.
struct Zygote {
    child: Child,
    wake: &'static Wake,
    /// The pipe of test names, until purba asks for no further test.
    tests: Option<File>,
    /// Each ask for a process that waits until the zygote answered others, with its seat.
    later: VecDeque<(usize, Message)>,
    /// What purba holds for each case that can run at once. The zygote itself, and a case
    /// that runs alone, have the first.
    seats: Vec<Seat>,
    /// The wait status of the zygote, once purba or its holder reaped it.
    reaped: Option<libc::c_int>,
    /// The wait status that `Event::Ended` gave, once it did.
    ended: Option<libc::c_int>,
    /// Whether `Event::Interrupt` came.
    interrupted: bool,
    /// Whether the line of a case names the end of the module's process.
    named: bool,
    /// Whether purba interrupts the cases because nobody takes their lines.
    refused: bool,
    /// The files of the folder where the run starts, once the module loaded.
    tree: Option<Tree>,
}

/// What purba holds for one of the cases that run at once.
struct Seat {
    /// The pipe of frames, until it ends.
    frames: Option<File>,
    /// What purba read from the pipe of frames, and took no message from yet.
    bytes: Vec<u8>,
    /// The error of a frame that holds no message. purba trusts no frame after it.
    unreadable: Option<Error>,
    /// Whether purba asked for a process, and no frame answered yet.
    asked: bool,
    /// Whether the zygote forks a process that did not say yet that it started.
    forking: bool,
    /// Whether a process of the case said that it started.
    started: bool,
    /// What the processes of the case write.
    held: Held,
}

impl Seat {
    fn new(frames: OwnedFd, held: Held) -> Self {
        Self {
            frames: Some(File::from(frames)),
            bytes: Vec::new(),
            unreadable: None,
            asked: false,
            forking: false,
            started: false,
            held,
        }
    }
}

/// What purba waits for in a zygote. The first of them to come ends the wait.
#[derive(Debug)]
enum Event {
    /// A message of the zygote, of a test's process, of a reader or of a replay, and the seat
    /// that it comes from.
    Frame(usize, Message),
    /// The module's process ended, and no process that purba reads from is left. It
    /// holds the wait status of the module's process.
    Ended(libc::c_int),
    /// The first interrupt arrived. It comes once.
    Interrupt,
}

impl Event {
    /// The same event for another case, when it is one of the whole run.
    const fn again(&self) -> Option<Self> {
        match self {
            Self::Frame(..) => None,
            Self::Ended(status) => Some(Self::Ended(*status)),
            Self::Interrupt => Some(Self::Interrupt),
        }
    }
}

/// The end of the module's process, which a case met: its error, and whether
/// the line of the case names it.
#[derive(Debug)]
struct End {
    error: Error,
    named: bool,
}

/// What `Purba::zygote` gives for a module.
enum Started {
    /// The zygote, the error of each thread that the load took, and what it wrote.
    Loaded(Box<Zygote>, Vec<Error>, Option<Wrote>),
    /// What stopped the module before its tests.
    Stopped(Stop),
    /// An interrupt is kept, so the module does not load. Its libraries wrote this.
    Unreached(Option<Wrote>),
}

/// What `Zygote::run` gives for one test.
#[derive(Debug)]
enum Gave {
    /// The test ran.
    Ran(Ran),
    /// An interrupt is kept, so the test does not run.
    Unreached,
    /// The module's process ended at an earlier test, so the test does not run.
    Ended(End),
    /// The test takes a stock that an earlier case left changed or unchecked,
    /// so it does not run: the words that block it.
    Blocked(String),
}

/// A test that ran: its outcome, or the error in its place.
///
/// It also holds what its suppressions gave, each line beside its outcome, in
/// the order that the lines came, and each stock that its `restore` left
/// changed or unchecked.
#[derive(Debug)]
struct Ran {
    result: Result<Outcome, Error>,
    suppressed: Suppressed,
    lines: Vec<Line>,
    changed: Vec<Changed>,
}

/// What a test carries into its run.
///
/// It holds the name of each check that execution sees and that a suppression
/// of the test reaches, beside its reason, the reason of its known failure, if
/// any, and the name of its case, if any. It also holds each stock that an
/// earlier case left changed or unchecked.
#[derive(Debug, Default)]
pub struct Marks<'a> {
    pub suppressions: Vec<(&'a str, &'a str)>,
    pub known_failure: Option<&'a str>,
    pub case: Option<&'a str>,
    pub blocked: &'a [Changed],
    /// The time limit of the case, in seconds.
    pub limit: u32,
    /// The line that the terminal shows each time that the case calls a debugger.
    pub stop_line: &'a str,
    /// The place of the test among those of its module that purba asked for.
    pub at: usize,
    /// The identity of the test, as a line shows it.
    pub label: String,
}

/// What the load of a zygote gave: whether the code of the module ran, its
/// result, the error of each thread that the load left, and whether each test's
/// process loads the module again: a thread or a process alive after the load,
/// or a file descriptor or a shared mapping that the load left.
struct Load {
    ran: bool,
    result: Result<(), Error>,
    threads: Vec<Error>,
    reloads: bool,
}

/// What stopped a module before its tests: the error, and the error of each
/// thread that its load took, and what the load wrote.
struct Stop {
    error: Error,
    threads: Vec<Error>,
    wrote: Option<Wrote>,
}

impl Purba<'_> {
    /// Forks the zygote that forks a process for each test of a module. Gives
    /// the zygote and the error of each thread that the load took, or what
    /// stopped the module, or `Unreached` when purba's signal handler kept an
    /// interrupt before the fork.
    ///
    /// The zygote loads the module. When a Python thread or a process is alive after
    /// the load, or the load left a file descriptor or a shared mapping, that
    /// zygote ends. A zygote that loads nothing then forks the processes. Each
    /// of them loads the module again before its test. When purba's signal
    /// handler kept an interrupt in the load, no zygote forks again, and it
    /// gives the zygote that ended. The zygote that it gives holds the first walk
    /// of the tree.
    ///
    /// The module stops when purba cannot fork a zygote, when the load fails, or
    /// when a zygote ends before it is ready. `ran` turns true once the code of the
    /// module ran, or an interrupt landed after the code of one of its libraries did. The
    /// zygote has `seats` for the cases that run at once, or one when each test's process
    /// loads the module. The module is the one at `place` of `holders`.
    fn zygote(
        &self,
        (holders, place): (&mut Holders<'_>, usize),
        seats: usize,
        ran: &mut bool,
        shared: &Shared,
    ) -> Started {
        let loaded = holders.ready(self, place, || shared.leaves());
        if interrupt::kept(self.py) {
            *ran |= loaded;
            return Started::Unreached(holders.stopped());
        }
        let mut zygote = match self.forked((holders, place), Some(seats), shared) {
            Ok(zygote) => zygote,
            Err(error) => {
                return Started::Stopped(Stop {
                    error,
                    threads: Vec::new(),
                    wrote: None,
                });
            }
        };
        let Load {
            ran: started,
            result,
            mut threads,
            reloads,
        } = self.loaded(&mut zygote);
        *ran |= started;
        if let Err(error) = result {
            // The `atexit` functions of the load write too, so purba waits for them.
            let (past, wrote) = self.ends(&mut zygote);
            threads.extend(past);
            return Started::Stopped(Stop {
                error,
                threads,
                wrote,
            });
        }
        // Once an interrupt is kept, `run` asks no zygote, so the ended one serves, and no
        // case needs the tree.
        let stops = interrupt::kept(self.py);
        if !reloads || stops {
            zygote.tree = (!stops).then(|| Tree::walked(&self.folders.run, false));
            let (past, wrote) = if reloads {
                self.ends(&mut zygote)
            } else {
                (None, zygote.seats[0].held.text())
            };
            threads.extend(past);
            return Started::Loaded(Box::new(zygote), threads, wrote);
        }
        let (past, wrote) = self.ends(&mut zygote);
        threads.extend(past);
        drop(zygote);
        let mut zygote = match self.forked((holders, place), None, shared) {
            Ok(zygote) => zygote,
            Err(error) => {
                return Started::Stopped(Stop {
                    error,
                    threads,
                    wrote,
                });
            }
        };
        match self.loaded(&mut zygote).result {
            Ok(()) => {
                zygote.tree = Some(Tree::walked(&self.folders.run, true));
                Started::Loaded(Box::new(zygote), threads, wrote)
            }
            Err(error) => Started::Stopped(Stop {
                error,
                threads,
                wrote,
            }),
        }
    }

    /// Waits for `zygote` to end. Gives the error of an end past the time limit, and what the
    /// zygote wrote.
    fn ends(&self, zygote: &mut Zygote) -> (Option<Error>, Option<Wrote>) {
        let past = waiting(self.py, || zygote.ends());
        (past, zygote.seats[0].held.text())
    }

    /// Waits for `zygote` to load, and gives what the load gave.
    fn loaded(&self, zygote: &mut Zygote) -> Load {
        waiting(self.py, || zygote.loaded())
    }

    /// Gets a zygote for the module at `place` of `holders`. The holder of the module forks it,
    /// or purba when the module has none. With `seats`, the zygote loads the module
    /// once, and each test's process runs its test, with a seat for each case that runs at
    /// once. Without them, each test's process loads the module, then runs its test.
    ///
    /// # Errors
    ///
    /// A project error when the operating system refused a pipe, the file for what the
    /// module writes or the fork, or when a debugger raised before it forked.
    fn forked(
        &self,
        (holders, place): (&mut Holders<'_>, usize),
        seats: Option<usize>,
        shared: &Shared,
    ) -> Result<Zygote, Error> {
        let fork_error = |error: io::Error| Error::project(format!("purba cannot fork: {error}"));
        let (tests_in, tests_out) = pipe().map_err(fork_error)?;
        let (mut frames_in, mut frames, mut held) = (Vec::new(), Vec::new(), Vec::new());
        for seat in 0..seats.unwrap_or(1) {
            let (read, write) = pipe().map_err(fork_error)?;
            frames_in.push(read);
            frames.push(File::from(write));
            let open = |folder: &Path| Held::open(folder, seat);
            held.push(directory::made_in_first("file", open).map_err(Error::project)?);
        }
        let wake = wake().map_err(fork_error)?;
        held[0].starts();
        holders.show(&held[0]);
        let of_zygote = worker::Seats {
            frames,
            held: held.clone(),
        };
        let load = seats.is_some();
        let forked = holders
            .zygote(place, load, &tests_in, &of_zygote)
            .map_or_else(
                || fork(self.py, Role::Zygote, || {}),
                |child| child.map(Forked::Parent),
            );
        match forked.map_err(fork_error)? {
            Forked::Child => {
                shared.leaves();
                drop((tests_out, frames_in));
                write_to(self.py, held.swap_remove(0));
                worker::forget_purba(self.py);
                worker::zygote(self, holders.module(place), load, tests_in, of_zygote)
            }
            Forked::Parent(child) => {
                let seats = frames_in.into_iter().zip(held);
                let seats = seats.map(|(frames, held)| Seat::new(frames, held));
                Ok(Zygote::new(child, wake, tests_out, seats.collect()))
            }
        }
    }
}

/// How often, in milliseconds, purba looks whether the test's process still runs,
/// once the zygote that forked it ended. A purba that did not adopt that process, as on
/// macOS and in the process of a test, does not wake at its end while another process
/// holds its pipe.
const LOOK: libc::c_int = 50;

impl Zygote {
    /// The zygote `child`, which purba asks on `tests`, and which it reads on the pipe of each
    /// of `seats`.
    fn new(child: Child, wake: &'static Wake, tests: OwnedFd, seats: Vec<Seat>) -> Self {
        Self {
            child,
            wake,
            tests: Some(File::from(tests)),
            later: VecDeque::new(),
            seats,
            reaped: None,
            ended: None,
            interrupted: false,
            named: false,
            refused: false,
            tree: None,
        }
    }

    /// Hands `takes` each event of [`Zygote::event`], until `takes` has what it waits for.
    fn until<R>(&mut self, mut takes: impl FnMut(&mut Self, Event) -> Option<R>) -> R {
        loop {
            let event = self.event();
            if let Some(done) = takes(self, event) {
                return done;
            }
        }
    }

    /// purba's one loop: it waits for the next event. On the way, it takes the messages
    /// that every caller takes alike: an interrupt that reached the run, and the fork and
    /// the start of a test's process or of a replay.
    ///
    /// Once the module's process ended, purba reads on while the test's process
    /// runs, since that one still sends what it found. Once that one said that it started,
    /// purba waits for no other process that holds the pipe, such as one that the test
    /// forked. Between `Forking` and `Forked`, purba reads until the pipe ends.
    fn event(&mut self) -> Event {
        loop {
            if self.interrupt_waits() {
                self.interrupted = true;
                return Event::Interrupt;
            }
            match self.message() {
                // purba itself sent the one of a refused write.
                Some((_, Message::Kept(_))) if self.refused => {}
                Some((_, Message::Kept(signum))) => interrupt::adopt(signum),
                Some((seat, Message::Forking)) => self.seats[seat].forking = true,
                Some((seat, Message::Forked)) => {
                    let seat = &mut self.seats[seat];
                    (seat.forking, seat.started) = (false, true);
                }
                Some((seat, message)) => return Event::Frame(seat, message),
                None => {
                    self.reaped = self.reaped.or_else(|| self.child.ended());
                    #[cfg(target_os = "linux")]
                    process::clear(crate::watch::adopted());
                    // This comes before the read, so that the read finds each byte that
                    // a process wrote before its end.
                    let last = self.reaped.filter(|_| {
                        self.seats.iter().all(|seat| seat.frames.is_none())
                            || process::killed()
                            || !(self.seats.iter().any(|seat| seat.forking) || process::test_runs())
                    });
                    let limit = match (last, self.reaped) {
                        (Some(_), _) => 0,
                        (None, Some(_)) => LOOK,
                        (None, None) => self.child.look(),
                    };
                    let pipes = self.seats.iter().map(|seat| seat.frames.as_ref());
                    // The holder of the zygote says on this socket that the zygote ended.
                    let holder = self.reaped.is_none().then(|| self.child.holder());
                    let sent = self.wake.wait(pipes.chain(holder), limit);
                    let seats = self.seats.len();
                    for seat in sent.iter().filter(|&&at| at < seats) {
                        self.read(*seat);
                    }
                    if let Some(status) = last.filter(|_| sent.is_empty()) {
                        // The module's process ended, so it sends no interrupt that reached
                        // another process.
                        if !self.refused {
                            interrupt::adopt(process::stopped());
                        }
                        if !self.interrupt_waits() {
                            self.ended = last;
                            return Event::Ended(status);
                        }
                    }
                }
            }
        }
    }

    /// Whether an interrupt arrived that no event gave yet.
    fn interrupt_waits(&self) -> bool {
        !self.interrupted && interrupt::first() != 0
    }

    /// The next message that purba read whole, if one is left, and its seat. After a frame that
    /// holds no message, it gives none of that seat, and drops what comes. A process that still
    /// writes then never waits on a full pipe.
    fn message(&mut self) -> Option<(usize, Message)> {
        for (at, seat) in self.seats.iter_mut().enumerate() {
            if seat.unreadable.is_none() {
                match Message::take(&mut seat.bytes) {
                    Some(Ok(message)) => {
                        seat.asked = false;
                        self.sends();
                        return Some((at, message));
                    }
                    Some(Err(error)) => seat.unreadable = Some(error),
                    None => continue,
                }
                self.tests = None;
            }
            seat.bytes.clear();
        }
        None
    }

    /// Reads what the pipe of frames of `seat` holds. Once the pipe ends or fails, purba asks
    /// for no further test.
    fn read(&mut self, seat: usize) {
        let mut chunk = [0; 8192];
        let seat = &mut self.seats[seat];
        match seat.frames.as_mut().map(|frames| frames.read(&mut chunk)) {
            Some(Ok(length @ 1..)) => seat.bytes.extend_from_slice(&chunk[..length]),
            Some(Err(error)) if error.kind() == ErrorKind::Interrupted => {}
            _ => (seat.frames, self.tests) = (None, None),
        }
    }

    /// Asks for a process of the case at `seat`, once few enough asks wait for an answer. So
    /// purba never waits to write one while the zygote waits to write to purba.
    fn asks(&mut self, seat: usize, message: Message) {
        self.later.push_back((seat, message));
        self.sends();
    }

    fn sends(&mut self) {
        /// So many asks fit in the pipe.
        const MOST: usize = 32;
        while self.seats.iter().filter(|seat| seat.asked).count() < MOST
            && let Some((seat, message)) = self.later.pop_front()
        {
            self.seats[seat].asked = true;
            self.ask(&message);
        }
    }

    /// For each of `tests`, whether it runs alone. Each one does where the zygote has one seat.
    /// Else the zygote says which ones take a stock, as their signatures show.
    fn alone<T>(&mut self, purba: &Purba<'_>, tests: &[Test<T>]) -> Vec<bool> {
        let each = vec![true; tests.len()];
        if self.seats.len() == 1 || self.ended.is_some() || interrupt::kept(purba.py) {
            return each;
        }
        self.ask(&Message::Plans(
            tests
                .iter()
                .map(|test| (test.function.clone(), test.case.clone()))
                .collect(),
        ));
        let stocks = waiting(purba.py, || {
            self.until(|_, event| match event {
                Event::Frame(_, Message::Alone(stocks)) => Some(stocks),
                Event::Ended(_) => Some(Vec::new()),
                Event::Frame(..) | Event::Interrupt => None,
            })
        });
        let suppresses = |test: &Test<T>| {
            let mut checks = test.suppressions.iter();
            checks.any(|(check, _)| *check == CHANGED)
        };
        let of_stocks = stocks.into_iter().chain(std::iter::repeat(true));
        tests
            .iter()
            .zip(of_stocks)
            .map(|(test, stock)| stock || suppresses(test))
            .collect()
    }

    /// Waits for what the load gives. A zygote that loads nothing gives a load that
    /// returned.
    ///
    /// A zygote that ends before its load ends gives a project error that names
    /// the signal or the exit code, unless a first interrupt arrived.
    fn loaded(&mut self) -> Load {
        let mut load = Load {
            ran: false,
            result: Ok(()),
            threads: Vec::new(),
            reloads: false,
        };
        self.until(|zygote, event| {
            match event {
                Event::Frame(_, Message::Ready) => return Some(()),
                Event::Frame(_, Message::Reloads) => {
                    load.reloads = true;
                    return Some(());
                }
                Event::Frame(_, Message::Starts) => load.ran = true,
                Event::Frame(_, Message::Loaded) => load.result = Ok(()),
                Event::Frame(_, Message::Error(error)) => load.result = Err(error),
                Event::Frame(_, Message::Beside(line)) => load.threads.push(line.error()),
                Event::Frame(..) | Event::Interrupt => {}
                Event::Ended(status) => {
                    let unreadable = zygote.seats[0].unreadable.take();
                    if let Some(unreadable) = unreadable.filter(|_| !process::killed()) {
                        load.result = Err(unreadable);
                    } else if load.result.is_ok() && !zygote.interrupted {
                        load.result = Err(Error::project(lost(status, "its load ended")));
                    }
                    return Some(());
                }
            }
            None
        });
        if let Some(past) = limit::taken(Timed::Load, 0)
            && !past.interrupted
        {
            load.result = Err(past.error("its load"));
        }
        load
    }

    /// Tells the zygote that no test is left, and waits for it to end. Gives the error of
    /// an end that ran past the time limit.
    fn ends(&mut self) -> Option<Error> {
        self.tests = None;
        if self.ended.is_none() {
            self.until(|_, event| matches!(event, Event::Ended(..)).then_some(()));
        }
        limit::taken(Timed::End, 0)
            .filter(|past| !past.interrupted)
            .map(|past| past.error("Python's exit"))
    }

    /// Asks the zygote to fork a process for the test `function`, which
    /// carries `marks`. Then asks for each replay that the outcome of its case
    /// needs, until that outcome is decided.
    ///
    /// It runs no test when purba's signal handler kept an interrupt, and
    /// gives `Unreached`. Else, once a case met the end of the module's process, it
    /// runs no test, and gives that end.
    ///
    /// A test that takes a stock of `marks.blocked` gives `Blocked` with its
    /// words, and its process builds nothing.
    fn run(
        &mut self,
        function: &str,
        marks: &Marks<'_>,
        shared: Option<(&mut Shared, &Module)>,
    ) -> Gave {
        let mut case = Case::new(function, marks, None, shared);
        if let Some(gave) = self.stops().or_else(|| case.starts(self)) {
            return gave;
        }
        self.until(|zygote, event| case.takes(zygote, event))
    }

    /// What a test gives that cannot start, since an interrupt is kept or the module's process
    /// ended.
    fn stops(&self) -> Option<Gave> {
        if crate::interrupted() {
            return Some(Gave::Unreached);
        }
        self.ended.map(|status| {
            Gave::Ended(End {
                error: Error::project(gone(status)),
                named: self.named,
            })
        })
    }

    /// Walks the tree after code of the tester that charges no case.
    fn walks_again(&mut self) {
        if let Some(tree) = &mut self.tree {
            tree.again();
        }
    }

    /// Writes `message` to the zygote. When the zygote no longer reads, it is about to
    /// end, and the loop then gives its end.
    fn ask(&mut self, message: &Message) {
        if let Some(tests) = self.tests.as_mut()
            && message.write(tests).is_err()
        {
            self.tests = None;
        }
    }
}

impl Drop for Zygote {
    fn drop(&mut self) {
        self.ends();
    }
}

/// The check of a file that a case changed in the folder where the run starts.
const CHANGED: &str = "file-changed-in-tree";

/// A case whose process runs now: the test's own process, or a replay.
struct Case<'a> {
    /// The seat of the case, or `None` when no other case runs.
    seat: Option<usize>,
    function: &'a str,
    marks: &'a Marks<'a>,
    /// What the replay that runs now reads, or `None` as the test's own process
    /// runs.
    reading: Option<Box<Reading<'a>>>,
    /// What the process that runs now sent so far, and whether an interrupt arrived as
    /// it ran.
    sent: Sent,
    /// Each stock that the undo of a process of the case left changed or unchecked.
    changed: Vec<Changed>,
    /// Each stock that the process that runs now opened and did not undo yet.
    open: Vec<Changed>,
    /// The temporary directory of the process that runs now, until purba removes it.
    directory: Option<PathBuf>,
    /// Each fixture that the case took, by its name.
    took: Vec<String>,
    /// The shared stocks of the run, and the module of the case, when it runs alone.
    shared: Option<(&'a mut Shared, &'a Module)>,
    /// The shared stock that an earlier test changed late, until purba looked for that test.
    late: Option<(usize, Seen)>,
    /// When the test's own process asked for its shared stocks.
    began: Instant,
    /// When purba asked for the test's own process.
    started: Option<SystemTime>,
}

impl<'a> Case<'a> {
    fn new(
        function: &'a str,
        marks: &'a Marks<'a>,
        seat: Option<usize>,
        shared: Option<(&'a mut Shared, &'a Module)>,
    ) -> Self {
        Self {
            seat,
            function,
            marks,
            reading: None,
            sent: Sent::nothing(Ok(0)),
            changed: Vec::new(),
            open: Vec::new(),
            directory: None,
            took: Vec::new(),
            shared,
            late: None,
            began: Instant::now(),
            started: None,
        }
    }

    /// The place of what purba holds for the case.
    fn at(&self) -> usize {
        self.seat.unwrap_or(0)
    }

    /// Asks for the test's own process. Gives what the test gave when purba can make no
    /// temporary directory for it.
    fn starts(&mut self, zygote: &mut Zygote) -> Option<Gave> {
        // The case that had the seat before may have had the debugger.
        process::give_turn(self.at(), false);
        zygote.seats[self.at()].started = false;
        let directory = match directory::make() {
            Ok(directory) => directory,
            Err(words) => {
                return Some(Gave::Ran(Ran {
                    result: Err(Error::project(words)),
                    suppressed: Suppressed::default(),
                    lines: Vec::new(),
                    changed: Vec::new(),
                }));
            }
        };
        // purba just made the directory, and the clock that stamps each file stamped it.
        self.started = directory
            .symlink_metadata()
            .ok()
            .as_ref()
            .and_then(tree::changed_at);
        let marks = self.marks;
        let test = Message::Test {
            function: self.function.to_owned(),
            case: marks.case.map(ToOwned::to_owned),
            blocked: marks.blocked.to_vec(),
            suppressed: marks
                .suppressions
                .iter()
                .filter(|(check, _)| purba_fixtures::SUPPRESSIBLE.contains(check))
                .map(|(check, _)| (*check).to_owned())
                .collect(),
            directory: directory.clone().into_os_string(),
            limit: marks.limit,
            stop_line: marks.stop_line.to_owned(),
            seat: self.seat,
        };
        zygote.asks(self.at(), test);
        self.directory = Some(directory);
        None
    }

    /// The case as a shared stock keeps it.
    fn taker(&self, module: &Module) -> Taker {
        Taker {
            at: self.marks.at,
            label: self.marks.label.clone(),
            function: self.function.to_owned(),
            case: self.marks.case.map(ToOwned::to_owned),
            limit: self.marks.limit,
            module: module.path.clone(),
            started: self.began,
        }
    }

    /// Takes `event`. Once the outcome is decided, gives what the test gave.
    fn takes(&mut self, zygote: &mut Zygote, event: Event) -> Option<Gave> {
        let at = self.at();
        let sent = &mut self.sent;
        match event {
            Event::Frame(_, Message::Facts(found)) => sent.facts = Some(*found),
            Event::Frame(_, Message::Found(found)) => sent.found = Some(found),
            Event::Frame(_, Message::Refused(words)) => sent.refused = Some(words),
            Event::Frame(_, Message::Taken) => sent.taken = true,
            Event::Frame(_, Message::Takes(fixture)) => {
                if !self.took.contains(&fixture) {
                    self.took.push(fixture);
                }
            }
            Event::Frame(_, Message::Loaded) => {
                if let Some(tree) = &mut zygote.tree {
                    tree.loaded();
                }
                zygote.ask(&Message::Walked);
            }
            Event::Frame(_, Message::Wants { wants, path }) => self.wants(zygote, &wants, &path),
            Event::Frame(_, Message::Interrupted) => sent.landed = true,
            Event::Frame(_, Message::Error(error)) => sent.errors.push(error),
            Event::Frame(_, Message::Beside(line)) => sent.lines.push(line),
            Event::Frame(_, Message::Changed(stock)) => self.changed.push(stock),
            Event::Frame(_, Message::Opens(stock)) => self.open.push(stock),
            Event::Frame(_, Message::Undid(key)) => self.open.retain(|stock| stock.key != key),
            Event::Frame(_, Message::Past(past)) => sent.past = Some(past),
            Event::Interrupt => sent.arrived = true,
            Event::Frame(_, Message::Ended(status)) => {
                zygote.seats[at].forking = false;
                sent.end = Ok(status);
                return self.next(zygote);
            }
            Event::Frame(_, Message::Unreached) => {
                if self.reading.is_some() {
                    sent.arrived = true;
                    return self.next(zygote);
                }
                drop(self.remove_directory(zygote));
                return Some(Gave::Unreached);
            }
            Event::Frame(_, Message::Stops) => process::give_turn(at, true),
            Event::Ended(status) => {
                let unreadable = zygote.seats[at].unreadable.take();
                if process::killed() {
                    // The SIGKILL can cut a frame.
                    (sent.landed, sent.arrived) = (true, true);
                } else {
                    sent.errors.extend(unreadable);
                }
                sent.end = Err(status);
                return self.next(zygote);
            }
            Event::Frame(..) => {}
        }
        None
    }

    /// Gives the process that runs now each shared stock of `wants`.
    fn wants(&mut self, zygote: &mut Zygote, wants: &[Want], path: &[String]) {
        let Some(module) = self.shared.as_ref().map(|(_, module)| *module) else {
            return;
        };
        let compares = self.reading.is_none();
        if compares {
            self.began = Instant::now();
        }
        let by = self.taker(module);
        if let Some((shared, _)) = &mut self.shared {
            let share = match shared.gives(zygote, module, (wants, path), &by, compares) {
                Gives::Share(share) => share,
                Gives::Late(at, seen) => {
                    self.late = Some((at, seen));
                    Share::Again
                }
            };
            // What a start writes in the tree charges no case.
            if std::mem::take(&mut shared.moved)
                && let Some(tree) = &mut zygote.tree
            {
                tree.stocked();
            }
            zygote.ask(&Message::Shares(share));
        }
    }

    /// Each shared stock that the process that ended left changed. purba asks this before it
    /// looks for changed files, since a `fingerprint` that writes one charges the case.
    fn differing(&mut self) -> Vec<Differing> {
        // purba runs no case again after an interrupt, so it could not say who did it.
        if interrupt::first() != 0 {
            return Vec::new();
        }
        let shared = self.shared.as_mut();
        shared.map_or_else(Vec::new, |(shared, _)| shared.differing())
    }

    /// The line of each shared stock of `differing`.
    fn changed_stocks(&mut self, zygote: &mut Zygote, differing: Vec<Differing>) -> Vec<Line> {
        if differing.is_empty() {
            return Vec::new();
        }
        let Some(module) = self.shared.as_ref().map(|(_, module)| *module) else {
            return Vec::new();
        };
        let by = self.taker(module);
        // What the stop of a stock writes charges no case. So purba first looks for what the
        // case left.
        let files = self.changed_files(zygote).map(|line| Line {
            ends_replays: false,
            ..line
        });
        let Some((shared, _)) = &mut self.shared else {
            return Vec::new();
        };
        let of_stocks = shared.after(zygote, module, &by, &self.changed, differing);
        let lines = files.into_iter().chain(of_stocks).collect();
        shared.moved = false;
        if let Some(tree) = &mut zygote.tree {
            tree.stocked();
        }
        lines
    }

    /// Removes the temporary directory of the process that ran, and gives the line
    /// of one that stays. The line ends the replays, unless the test suppresses it.
    fn remove_directory(&mut self, zygote: &mut Zygote) -> Option<Line> {
        const LEFT: &str = "temporary-directory-left";
        // A second interrupt skips each cleanup left.
        let directory = self.directory.take().filter(|_| !process::killed())?;
        let words = directory::remove(&directory).err()?;
        if let Some(tree) = &mut zygote.tree {
            tree.passes_by(&directory);
        }
        let suppressions = &self.marks.suppressions;
        Some(Line {
            check: Some(LEFT.to_owned()),
            words,
            rows: None,
            charges: Step::Test,
            ends_replays: !suppressions.iter().any(|(check, _)| *check == LEFT),
        })
    }

    /// The one line for all the files that the case changed, now that its process ended.
    /// A line that the test suppresses ends no replay.
    /// A case that ran beside others gets none, since each of them can have changed the file.
    fn changed_files(&self, zygote: &mut Zygote) -> Option<Line> {
        if process::killed() || self.seat.is_some() {
            return None;
        }
        let words = zygote.tree.as_mut()?.changed()?;
        let suppressions = &self.marks.suppressions;
        Some(Line {
            check: Some(CHANGED.to_owned()),
            words,
            rows: (!self.took.is_empty())
                .then(|| format!("the case took {}", self.took.join(", "))),
            charges: Step::Test,
            ends_replays: !suppressions.iter().any(|(check, _)| *check == CHANGED),
        })
    }

    /// The ask for the replay that `reading` needs, with `directory` as its temporary one.
    fn replay(&self, reading: &Reading<'_>, directory: &Path) -> Message {
        Message::Replay {
            function: self.function.to_owned(),
            case: self.marks.case.map(ToOwned::to_owned),
            index: reading.index,
            reads: reading.reads,
            met: interrupt::met(),
            directory: directory.as_os_str().to_owned(),
            limit: self.marks.limit,
            seat: self.seat,
        }
    }

    /// Asks for the next replay that the outcome needs, now that the process that
    /// ran ended. Gives what the test gave when the outcome needs none.
    fn next(&mut self, zygote: &mut Zygote) -> Option<Gave> {
        let mut sent = std::mem::replace(&mut self.sent, Sent::nothing(Ok(0)));
        sent.past = limit::taken(Timed::Test, self.at()).or(sent.past);
        let open = std::mem::take(&mut self.open);
        if sent.past.as_ref().is_some_and(|past| past.killed) {
            for stock in open {
                if !self.changed.iter().any(|known| known.key == stock.key) {
                    self.changed.push(stock);
                }
            }
        }
        sent.lines.extend(self.remove_directory(zygote));
        let differing = self.differing();
        let next = if let Some(reading) = self.reading.take() {
            let suppressions = &self.marks.suppressions;
            for line in &mut sent.lines {
                line.ends_replays |= line.check.as_deref() == Some("process-left-alive")
                    && !suppressions
                        .iter()
                        .any(|(check, _)| *check == "process-left-alive");
            }
            let reloads = zygote.tree.as_ref().is_some_and(tree::Tree::reloads);
            if reloads {
                // A file that a replay leaves ends no replay.
                sent.lines
                    .extend(self.changed_files(zygote).map(|line| Line {
                        ends_replays: false,
                        ..line
                    }));
            }
            sent.lines.extend(self.changed_stocks(zygote, differing));
            let sent = with_row(sent, &reading.text, reading.reads);
            reading.gave(sent, || {
                if reloads {
                    None
                } else {
                    self.changed_files(zygote)
                }
            })
        } else {
            if let Some(Facts {
                called: Called::Blocked(words),
                ..
            }) = sent.facts
            {
                zygote.named = false;
                // The process of the case can load the module, and that charges no case.
                zygote.walks_again();
                if let Some((at, seen)) = self.late.take()
                    && let Some((shared, module)) = &mut self.shared
                {
                    shared.settles(zygote, module, at, seen);
                    zygote.walks_again();
                    return self.starts(zygote);
                }
                return Some(Gave::Blocked(words));
            }
            sent.lines.extend(self.changed_files(zygote));
            sent.lines.extend(self.changed_stocks(zygote, differing));
            if zygote.interrupted {
                interrupt::meet();
            }
            outcome::first(sent, self.marks)
        };
        match next {
            Next::Read(reading) => {
                let directory = match directory::make() {
                    Ok(directory) => directory,
                    Err(words) => {
                        self.sent.refused = Some(words);
                        self.reading = Some(reading);
                        return self.next(zygote);
                    }
                };
                zygote.asks(self.at(), self.replay(&reading, &directory));
                self.directory = Some(directory);
                self.reading = Some(reading);
                None
            }
            Next::Decided(decided) => {
                zygote.named |= decided.ended;
                if let Some(module) = self.shared.as_ref().map(|(_, module)| *module) {
                    let by = self.taker(module);
                    if let Some((shared, _)) = &mut self.shared {
                        shared.ran(&by);
                    }
                }
                Some(Gave::Ran(Ran {
                    result: decided.own.map(crate::outcome),
                    suppressed: decided.suppressed,
                    lines: decided.lines,
                    changed: std::mem::take(&mut self.changed),
                }))
            }
        }
    }
}

/// What a replay `sent`, where each error and each line gets a row that names the
/// expectation that it `reads` by its `text`.
fn with_row(sent: Sent, text: &str, reads: Reads) -> Sent {
    let row = match reads {
        Reads::Alone => format!("as purba ran the test again, for {text} alone"),
        Reads::InOrder => format!("as purba ran the test again, up to {text}"),
    };
    Sent {
        errors: sent
            .errors
            .into_iter()
            .map(|error| {
                let rows = under(&row, error.frame());
                error.raised_in(Some(rows))
            })
            .collect(),
        lines: sent
            .lines
            .into_iter()
            .map(|line| Line {
                rows: Some(under(&row, line.rows.as_deref())),
                ..line
            })
            .collect(),
        past: sent.past.map(|past| past.under(&row)),
        ..sent
    }
}

/// `rows`, with `row` above them.
fn under(row: &str, rows: Option<&str>) -> String {
    rows.map_or_else(|| row.to_owned(), |rows| format!("{row}\n{rows}"))
}

/// A pipe whose ends a process closes as it runs another program.
fn pipe() -> io::Result<(OwnedFd, OwnedFd)> {
    let (read, write) = io::pipe()?;
    Ok((read.into(), write.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::io::Write;
    use std::net::Shutdown;
    use std::os::unix::net::UnixStream;
    use std::process::Command;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, mpsc};
    use std::time::{Duration, Instant};

    use purba_assertion::Verdict;

    use crate::Kind;
    use crate::facts::{Expectation, Found, How, PathFault, Step};
    use crate::frame::tests::holding_no_message;

    #[test]
    fn each_end_of_the_zygotes_pipe_closes_as_a_process_runs_another_program() {
        use std::os::fd::AsRawFd;
        let (read, write) = pipe().expect("a pipe opens");
        for (end, name) in [(&read, "read"), (&write, "write")] {
            // SAFETY: `end` is an open descriptor, and `F_GETFD` only reads its flags.
            let flags = unsafe { libc::fcntl(end.as_raw_fd(), libc::F_GETFD) };
            assert!(flags >= 0, "fcntl reads the flags of the {name} end");
            assert_ne!(
                flags & libc::FD_CLOEXEC,
                0,
                "the {name} end closes as a process runs another program"
            );
        }
    }

    /// What a run of the case `test_one` gave, and how to end it.
    struct Ran {
        /// The outcome, or the `Debug` text of the error.
        outcome: Result<Kind, String>,
        /// Hears when the sender of the frames ends, and holds each end that
        /// it hands over.
        sent: mpsc::Receiver<Option<[File; 2]>>,
        /// Lets the `Zygote` drop.
        release: mpsc::Sender<()>,
    }

    /// The outcome of a test that `Zygote::run` ran, or the `Debug` text of
    /// its error.
    fn outcome_of(gave: Gave) -> Result<Kind, String> {
        match gave {
            Gave::Ran(ran) => ran
                .result
                .map(|outcome| outcome.kind().clone())
                .map_err(|error| format!("{error:?}")),
            other => panic!("the test runs: {other:?}"),
        }
    }

    /// Runs the case `test_one` on `frames`, as `Zygote::run` reads them.
    ///
    /// A thread stands in for the zygote and the test's process. It writes
    /// each frame, then holds the pipe of frames open until the socket of test
    /// names closes, as a zygote does. The `Zygote` lives on after the run, as
    /// `hand` keeps it for the next test, until `release` drops. A run that
    /// waits for a frame that does not come fails the case after 10 seconds.
    fn run_on(frames: Vec<Vec<u8>>) -> Ran {
        run_ending(frames, Ends::Never)
    }

    /// Runs the case `test_one` on `frames`, as `run_on` does, from a stand-in
    /// that ends as `ends` says.
    fn run_ending(frames: Vec<Vec<u8>>, ends: Ends) -> Ran {
        let (mut zygote, sent) = zygote_on(frames, ends);
        let (done, outcome) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        std::thread::spawn(move || {
            drop(done.send(outcome_of(zygote.run("test_one", &Marks::default(), None))));
            released.recv().ok();
        });
        let outcome = outcome
            .recv_timeout(Duration::from_secs(10))
            .expect("the run returns without a frame that does not come");
        Ran {
            outcome,
            sent,
            release,
        }
    }

    /// When the stand-in for the zygote and the test's process ends, as the
    /// `Zygote` sees it.
    enum Ends {
        /// Never: it holds the pipe of frames open until the socket of test
        /// names closes, as a zygote does.
        Never,
        /// Before the ask for a replay: it reads the ask for the case, shuts the
        /// socket of test names down, and writes each frame. It hands its end of
        /// the socket and of the pipe to the receiver, which holds both open, as
        /// a process that another test of this crate forked can. The ask for a
        /// replay then fails, and a read for a frame waits.
        BeforeTheReplay,
        /// After its frames: it closes the pipe of frames after the last
        /// frame, and reads each ask until the socket of test names closes. A
        /// read for a frame of the replay then finds the end.
        AfterItsFrames,
        /// Before the ask for the case, as a zygote that died between two tests
        /// does: it shuts the socket down, writes no frame, and hands both ends
        /// over, as `BeforeTheReplay` does. Once the receiver hears it end, the ask
        /// for the case fails.
        BeforeTheAsk,
    }

    /// A `Zygote` of the module `test_one.py` that reads `frames`, and a
    /// receiver that hears when their sender ends, and holds each end that it
    /// hands over.
    ///
    /// A thread stands in for the zygote and the test's process. It writes
    /// each frame, and ends as `ends` says.
    fn zygote_on(frames: Vec<Vec<u8>>, ends: Ends) -> (Zygote, mpsc::Receiver<Option<[File; 2]>>) {
        let (frames_in, frames_out) = pipe().expect("a pipe opens");
        // A pipe takes an ask while any process holds a copy of its read end. A
        // socket that is shut down for writing takes none:
        // <https://pubs.opengroup.org/onlinepubs/9799919799/functions/write.html>
        let (tests_in, tests_out) = UnixStream::pair().expect("a pair of sockets opens");
        let asking = tests_out.try_clone().expect("the socket gives a copy");
        let (sender_done, sent) = mpsc::channel();
        let wake: &'static Wake = Box::leak(Box::new(Wake::none()));
        wake.open().expect("a pipe opens");
        let ended = Arc::new(AtomicBool::new(false));
        let child = Child::stand_in(Arc::clone(&ended));
        std::thread::spawn(move || {
            let mut asks = File::from(OwnedFd::from(tests_in));
            let mut sending = File::from(frames_out);
            let mut write_each = || {
                for frame in &frames {
                    if sending.write_all(frame).is_err() {
                        break;
                    }
                    // The pause lets the reader take each write by itself.
                    std::thread::sleep(Duration::from_millis(1));
                }
            };
            let held = match ends {
                Ends::Never => {
                    drop(asking);
                    write_each();
                    drop(io::copy(&mut asks, &mut io::sink()));
                    drop(sending);
                    None
                }
                Ends::BeforeTheReplay => {
                    drop(Message::read(&mut asks));
                    asking
                        .shutdown(Shutdown::Write)
                        .expect("the socket shuts down");
                    write_each();
                    Some([asks, sending])
                }
                Ends::AfterItsFrames => {
                    drop(asking);
                    write_each();
                    drop(sending);
                    drop(io::copy(&mut asks, &mut io::sink()));
                    None
                }
                Ends::BeforeTheAsk => {
                    asking
                        .shutdown(Shutdown::Write)
                        .expect("the socket shuts down");
                    Some([asks, sending])
                }
            };
            ended.store(true, Ordering::SeqCst);
            wake.ring();
            sender_done.send(held).ok();
        });
        let held = directory::made_in_first("file", |folder| Held::open(folder, 0))
            .expect("a folder takes a file");
        let seats = vec![super::Seat::new(frames_in, held)];
        let zygote = Zygote::new(child, wake, tests_out.into(), seats);
        (zygote, sent)
    }

    // The interrupt stays noted for the life of its process. So the test runs its own
    // binary again, and the inner run makes the checks.
    #[test]
    fn an_interrupt_ends_the_wait_once_though_no_frame_comes() {
        const INNER: &str = "PURBA_INTERRUPTED_LOOP";
        if std::env::var_os(INNER).is_none() {
            let inner = Command::new(std::env::current_exe().expect("the test knows its binary"))
                .args([
                    "--exact",
                    "run::tests::an_interrupt_ends_the_wait_once_though_no_frame_comes",
                    "--nocapture",
                ])
                .env(INNER, "1")
                .output()
                .expect("the inner run starts");
            let said = String::from_utf8_lossy(&inner.stdout);
            assert!(
                inner.status.success() && said.contains("1 passed"),
                "the inner run passes: {said}{}",
                String::from_utf8_lossy(&inner.stderr)
            );
            return;
        }
        let wake = wake().expect("a pipe opens");
        interrupt::native_handler(libc::SIGINT);
        let start = Instant::now();
        assert!(wake.wait(None, 10_000).is_empty(), "no frame came");
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "a signal that lands just before the wait ends it"
        );
        let (mut zygote, _sent) = zygote_on(Vec::new(), Ends::AfterItsFrames);
        let mut events = Vec::new();
        zygote.until(|_, event| {
            events.push(format!("{event:?}"));
            matches!(event, Event::Ended(..)).then_some(())
        });
        assert_eq!(
            events,
            ["Interrupt", "Ended(0)"],
            "the loop gives the interrupt once, and then the end"
        );
    }

    /// A line with no check that charges `charges`, with `rows` under it.
    fn line(rows: Option<&str>, charges: Step) -> Line {
        Line {
            check: None,
            words: "a fault".to_owned(),
            rows: rows.map(str::to_owned),
            charges,
            ends_replays: false,
        }
    }

    /// What a case whose two expectations held in order gives, when the replay of
    /// the second one sends `frames`.
    fn replay_on(frames: Vec<Vec<u8>>) -> super::Ran {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        ran_on(
            case(sent).into_iter().chain(frames).collect(),
            Marks::default(),
        )
    }

    #[test]
    fn a_replay_keeps_what_each_line_charges_and_names_its_expectation_under_it() {
        let ran = replay_on(vec![
            frame_of(&Message::Forked),
            frame_of(&Message::Beside(line(Some("a row"), Step::Test))),
            frame_of(&Message::Beside(line(None, Step::Load))),
            frame_of(&Message::Found(Found::Holds)),
            frame_of(&Message::Ended(0)),
        ]);
        assert_eq!(
            ran.result.map(|outcome| outcome.kind().clone()).ok(),
            Some(Kind::Passed),
            "a replay that sends that its expectation holds reads that it holds"
        );
        let lines: Vec<_> = ran
            .lines
            .into_iter()
            .map(|line| (line.charges, line.rows))
            .collect();
        let row = "as purba ran the test again, for assert x == 1 alone";
        assert_eq!(
            lines,
            [
                (Step::Test, Some(format!("{row}\na row"))),
                (Step::Load, Some(row.to_owned())),
            ],
            "each line charges what the replay says, and its first row names the expectation"
        );
    }

    #[test]
    fn a_replay_in_order_names_its_expectation_as_the_last_that_it_read() {
        let ran = replay_on(
            replayed(Found::Fails(None))
                .into_iter()
                .chain([
                    frame_of(&Message::Forked),
                    frame_of(&Message::Beside(line(Some("a row"), Step::Test))),
                    frame_of(&Message::Found(Found::Fails(Some("2".to_owned())))),
                    frame_of(&Message::Ended(0)),
                ])
                .collect(),
        );
        assert_eq!(
            ran.result.map(|outcome| outcome.kind().clone()).ok(),
            Some(Kind::Passed),
            "the first extra run did not repeat the case, so the reading in order stands"
        );
        let lines: Vec<_> = ran
            .lines
            .into_iter()
            .map(|line| (line.check, line.rows))
            .collect();
        let row = "as purba ran the test again, up to assert x == 1\na row";
        assert_eq!(
            lines,
            [
                (None, Some(row.to_owned())),
                (Some("not-repeatable".to_owned()), None),
            ],
            "the row of a line of the extra run says that it read in order, and the line of the \
             breach has no such row"
        );
    }

    #[test]
    fn a_case_gives_the_same_whether_its_bytes_come_one_by_one_or_all_at_once() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        let differs = replayed(Found::Fails(None));
        let again = repeated(&differs).concat();
        let bytes = [case(sent).concat(), differs.concat(), again].concat();
        for frames in [bytes.iter().map(|byte| vec![*byte]).collect(), vec![bytes]] {
            let writes = frames.len();
            let ran = ran_on(frames, Marks::default());
            assert_eq!(
                ran.result
                    .map(|outcome| outcome.kind().clone())
                    .map_err(|error| error.to_string()),
                Err(
                    "[readings-differ] assert x == 1 holds after the expectations before it, \
                     and not when read alone"
                        .to_owned()
                ),
                "{writes} writes give the facts, and what each replay read"
            );
        }
    }

    /// The outcome and the count of the lines of a case with two expectations,
    /// whose process sends `lines`, and whose replays alone each read the second
    /// one as one that does not hold.
    fn case_beside(lines: Vec<Line>) -> (Result<Kind, String>, usize) {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        let differs = replayed(Found::Fails(None));
        let frames = lines
            .into_iter()
            .map(|line| frame_of(&Message::Beside(line)))
            .chain(case(sent))
            .chain(differs.clone())
            .chain(repeated(&differs))
            .collect();
        let (mut zygote, _sent) = zygote_on(frames, Ends::Never);
        let (done, ran) = mpsc::channel();
        std::thread::spawn(move || {
            let Gave::Ran(ran) = zygote.run("test_one", &Marks::default(), None) else {
                panic!("the test runs");
            };
            let outcome = ran
                .result
                .map(|outcome| outcome.kind().clone())
                .map_err(|error| error.to_string());
            drop(done.send((outcome, ran.lines.len())));
        });
        ran.recv_timeout(Duration::from_secs(10))
            .expect("the run returns without a frame that does not come")
    }

    #[test]
    fn a_line_says_itself_whether_purba_asks_for_a_replay_after_it() {
        let ends = || Line {
            ends_replays: true,
            ..line(None, Step::Test)
        };
        for lines in [
            vec![ends()],
            vec![ends(), line(None, Step::Test)],
            vec![line(None, Step::Test), ends()],
        ] {
            let count = lines.len();
            assert_eq!(
                case_beside(lines),
                (Ok(Kind::Passed), count),
                "one line ends the replays, so the reading in order stands"
            );
        }
        for charges in [Step::Test, Step::Load] {
            assert_eq!(
                case_beside(vec![line(None, charges)]),
                (
                    Err(
                        "[readings-differ] assert x == 1 holds after the expectations before \
                         it, and not when read alone"
                            .to_owned()
                    ),
                    1
                ),
                "a replay reads the second expectation alone after a line of {charges:?}"
            );
        }
    }

    #[test]
    fn a_frame_that_holds_no_message_ends_the_replay_with_its_error() {
        let (no_message, error) = holding_no_message();
        let ran = replay_on(vec![no_message]);
        assert_eq!(
            ran.result
                .map(|outcome| outcome.kind().clone())
                .map_err(|error| format!("{error:?}")),
            Err(rowed(error)),
            "the internal error, under the row of its expectation, takes the place of the \
             verdict, as it does for a case"
        );
        assert!(
            ran.lines.is_empty(),
            "the replay sent no line: {:?}",
            ran.lines
        );
    }

    /// The bytes of the frame of `message`.
    fn frame_of(message: &Message) -> Vec<u8> {
        let mut pipe = Vec::new();
        message.write(&mut pipe).expect("a Vec takes the write");
        pipe
    }

    /// The record of the expectation at `index`, whose text is
    /// `assert x == <index>`, which no process read.
    fn unread(index: usize) -> Expectation {
        Expectation::unread(index, &format!("assert x == {index}"))
    }

    /// The record of the expectation at `index`, which held in order.
    fn held_at(index: usize) -> Expectation {
        Expectation {
            in_order: Some(true),
            ..unread(index)
        }
    }

    /// `expectation`, which a replay must read alone.
    fn owed(expectation: Expectation) -> Expectation {
        Expectation {
            replay: true,
            ..expectation
        }
    }

    /// The `Debug` text of `error` of the replay of the expectation at index 1,
    /// with the row that names it.
    fn rowed(error: Error) -> String {
        let row = "as purba ran the test again, for assert x == 1 alone".to_owned();
        format!("{:?}", error.raised_in(Some(row)))
    }

    /// The facts of a case whose one expectation held, so that it passed.
    fn passed() -> Message {
        Message::Facts(Box::new(Facts {
            expectations: vec![held_at(1)],
            stated: true,
            ..Facts::default()
        }))
    }

    #[test]
    fn a_case_skips_a_message_that_comes_out_of_its_turn() {
        let frames = vec![
            frame_of(&passed()),
            frame_of(&Message::Ready),
            frame_of(&Message::Loaded),
            frame_of(&Message::Ended(0)),
        ];
        assert_eq!(
            run_on(frames).outcome,
            Ok(Kind::Passed),
            "a message of the load, after the outcome of a case, changes nothing"
        );
    }

    #[test]
    fn a_frame_that_holds_no_message_ends_the_case_with_its_error() {
        let (no_message, error) = holding_no_message();
        let frames = vec![frame_of(&passed()), no_message];
        assert_eq!(
            run_on(frames).outcome,
            Err(format!("{error:?}")),
            "the internal error takes the place of the outcome, and the run waits for no \
             frame that its process does not send"
        );
    }

    #[test]
    fn a_frame_that_holds_no_message_reads_each_frame_after_it() {
        // More than a pipe holds: a sender that nobody reads waits on it.
        let after = frame_of(&Message::Refused("x".repeat(1024)));
        let (no_message, error) = holding_no_message();
        let frames = std::iter::once(no_message)
            .chain(std::iter::repeat_n(after, 256))
            .collect();
        let ran = run_on(frames);
        assert_eq!(
            ran.outcome,
            Err(format!("{error:?}")),
            "the internal error takes the place of the outcome"
        );
        assert!(
            ran.sent.recv_timeout(Duration::from_secs(10)).is_ok(),
            "the run reads each frame after it, so its sender never waits on a full pipe"
        );
        drop(ran.release);
    }

    /// The words of a fork that the operating system refused.
    const REFUSAL: &str = "purba cannot fork to read an expectation alone: EAGAIN";

    /// The frames of a test's process that sent `facts`, and ended.
    fn case(facts: Facts) -> [Vec<u8>; 2] {
        [
            frame_of(&Message::Facts(Box::new(facts))),
            frame_of(&Message::Ended(0)),
        ]
    }

    /// The frames that the zygote sends when it cannot fork a replay.
    fn refused_replay() -> [Vec<u8>; 2] {
        [
            frame_of(&Message::Refused(REFUSAL.to_owned())),
            frame_of(&Message::Ended(0)),
        ]
    }

    /// The frames of a replay that sends what it `found`, and ends.
    fn replayed(found: Found) -> [Vec<u8>; 3] {
        [
            frame_of(&Message::Forked),
            frame_of(&Message::Found(found)),
            frame_of(&Message::Ended(0)),
        ]
    }

    /// The frames of the six extra runs of an expectation that held in order,
    /// and that a replay alone reads otherwise, in the frames `alone`. Each run
    /// reads as the one before it of its kind.
    fn repeated(alone: &[Vec<u8>]) -> Vec<Vec<u8>> {
        let in_order = replayed(Found::Holds);
        [&in_order, alone, alone, &in_order, &in_order, alone].concat()
    }

    /// The line that `order` gives for `facts`, when a test's process with no
    /// thread alive sent them, as `Ran::outcome` holds it.
    fn forked(facts: &Facts) -> Result<Kind, String> {
        let sent = Sent {
            facts: Some(facts.clone()),
            ..Sent::nothing(Ok(0))
        };
        match outcome::first(sent, &Marks::default()) {
            Next::Decided(decided) => decided.own.map_err(|error| format!("{error:?}")),
            Next::Read(reading) => panic!("no reading is left to a replay: {reading:?}"),
        }
    }

    /// The facts of a case whose call raised after its first expectation held.
    fn raised() -> Facts {
        Facts {
            called: crate::facts::Called::Raised {
                exception: "ValueError: boom".to_owned(),
                notes: vec![],
                whence: None,
                assertion: false,
            },
            expectations: vec![held_at(0)],
            stated: true,
            ..Facts::default()
        }
    }

    #[test]
    fn a_replay_that_the_zygote_cannot_fork_leaves_the_case_to_the_order() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(unread(1)), owed(unread(2))],
            ..raised()
        };
        let frames = case(sent).into_iter().chain(refused_replay()).collect();
        let ran = run_on(frames);
        let without_a_thread = Facts {
            refused: Some(REFUSAL.to_owned()),
            ..raised()
        };
        assert_eq!(
            ran.outcome,
            forked(&without_a_thread),
            "a case that raised gives raised, as it does when no thread is alive"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_that_the_zygote_cannot_fork_gives_its_refusal_at_the_step_of_a_fork() {
        let held = Facts {
            expectations: vec![held_at(0)],
            stated: true,
            ..Facts::default()
        };
        let sent = Facts {
            expectations: vec![held_at(0), owed(unread(1))],
            ..held.clone()
        };
        let frames = case(sent).into_iter().chain(refused_replay()).collect();
        let ran = run_on(frames);
        let without_a_thread = Facts {
            refused: Some(REFUSAL.to_owned()),
            ..held
        };
        assert_eq!(
            ran.outcome,
            forked(&without_a_thread),
            "a case that would pass gives the refusal as a project error, as it does when no \
             thread is alive"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_that_the_zygote_cannot_fork_keeps_each_verdict_before_it() {
        let held = Facts {
            expectations: vec![held_at(0), held_at(1), held_at(2)],
            stated: true,
            ..Facts::default()
        };
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1)), owed(held_at(2))],
            ..held.clone()
        };
        let frames = case(sent)
            .into_iter()
            .chain(replayed(Found::Refused))
            .chain(refused_replay())
            .collect();
        let ran = run_on(frames);
        let without_a_thread = Facts {
            expectations: vec![
                held_at(0),
                Expectation {
                    alone: Some(Verdict::Refused),
                    ..held_at(1)
                },
                held_at(2),
            ],
            refused: Some(REFUSAL.to_owned()),
            ..held
        };
        assert_eq!(
            ran.outcome,
            forked(&without_a_thread),
            "an assert that the replay before the refusal reached beats the refusal, as a \
             reader's does when no thread is alive"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_that_the_zygote_cannot_fork_leaves_no_frame_for_the_next_case() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(unread(1))],
            ..raised()
        };
        let frames = case(sent)
            .into_iter()
            .chain(refused_replay())
            .chain([frame_of(&passed()), frame_of(&Message::Ended(0))])
            .collect();
        let (mut zygote, _sent) = zygote_on(frames, Ends::Never);
        let (done, outcomes) = mpsc::channel();
        std::thread::spawn(move || {
            for _ in 0..2 {
                drop(done.send(outcome_of(zygote.run("test_one", &Marks::default(), None))));
            }
        });
        let next = || {
            outcomes
                .recv_timeout(Duration::from_secs(10))
                .expect("each run returns without a frame that does not come")
        };
        let first = next();
        assert_eq!(
            next(),
            Ok(Kind::Passed),
            "the case after a refused replay reads its own frames; the first case gave {first:?}"
        );
    }

    #[test]
    fn a_replay_whose_frame_holds_no_message_takes_the_place_of_the_outcome() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(unread(1))],
            ..raised()
        };
        let (no_message, error) = holding_no_message();
        let frames = case(sent)
            .into_iter()
            .chain([frame_of(&Message::Forked), no_message])
            .collect();
        let ran = run_on(frames);
        assert_eq!(
            ran.outcome,
            Err(rowed(error)),
            "the internal error of the replay, under the row of its expectation, takes the place \
             of the line that the order gives"
        );
        drop(ran.release);
    }

    /// The words of the stand-in's process, which ends with the wait status 0.
    const ENDED: &str = "the module's process exited 0";

    /// The facts of a case whose two expectations held in order.
    fn held() -> Facts {
        Facts {
            expectations: vec![held_at(0), held_at(1)],
            stated: true,
            ..Facts::default()
        }
    }

    #[test]
    fn a_replay_whose_module_process_ends_before_its_ask_leaves_a_case_that_raised_to_the_order() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(unread(1))],
            ..raised()
        };
        let ran = run_ending(case(sent).into(), Ends::BeforeTheReplay);
        let refused = Facts {
            refused: Some(ENDED.to_owned()),
            ..raised()
        };
        assert_eq!(
            ran.outcome,
            forked(&refused),
            "a case that raised gives raised, since the end is a refusal, as a fork that \
             failed is"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_whose_module_process_ends_before_its_ask_gives_the_refusal_of_its_end() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        let ran = run_ending(case(sent).into(), Ends::BeforeTheReplay);
        let refused = Facts {
            refused: Some(ENDED.to_owned()),
            ..held()
        };
        assert_eq!(
            ran.outcome,
            forked(&refused),
            "a case whose expectation no replay read alone gives the end of the module's \
             process, and does not pass"
        );
        drop(ran.release);
    }

    /// The facts of a case whose three expectations held in order.
    fn held_three() -> Facts {
        Facts {
            expectations: vec![held_at(0), held_at(1), held_at(2)],
            stated: true,
            ..Facts::default()
        }
    }

    /// Runs a case whose replay of the second expectation sends `verdict`,
    /// and whose module's process then ends before the replay of the third.
    fn ended_after_a_replay_of(found: Found) -> Ran {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1)), owed(held_at(2))],
            ..held_three()
        };
        let frames = case(sent).into_iter().chain(replayed(found)).collect();
        run_ending(frames, Ends::AfterItsFrames)
    }

    #[test]
    fn a_replay_whose_module_process_ends_before_its_frames_gives_the_refusal_of_its_end() {
        let ran = ended_after_a_replay_of(Found::Holds);
        let refused = Facts {
            expectations: vec![
                held_at(0),
                Expectation {
                    alone: Some(Verdict::Holds),
                    ..held_at(1)
                },
                held_at(2),
            ],
            refused: Some(ENDED.to_owned()),
            ..held_three()
        };
        assert_eq!(
            ran.outcome,
            forked(&refused),
            "a case whose last expectation no replay read alone gives the end of the \
             module's process, and does not pass"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_whose_module_process_ends_before_its_frames_keeps_each_verdict_before_it() {
        let ran = ended_after_a_replay_of(Found::Refused);
        let refused = Facts {
            expectations: vec![
                held_at(0),
                Expectation {
                    alone: Some(Verdict::Refused),
                    ..held_at(1)
                },
                held_at(2),
            ],
            refused: Some(ENDED.to_owned()),
            ..held_three()
        };
        assert_eq!(
            ran.outcome,
            forked(&refused),
            "an assert that the replay before the end reached beats the end, as it beats a \
             fork that failed"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_that_ends_with_no_verdict_reads_as_one_that_raised() {
        let error = "[readings-differ] assert x == 1 holds after the expectations before it, and \
                     raises when read alone";
        let no_verdict = [frame_of(&Message::Forked), frame_of(&Message::Ended(0))];
        let again = repeated(&no_verdict);
        let ran = run_on(replay_of([]).into_iter().chain(again).collect());
        assert_eq!(
            ran.outcome,
            Err(format!("{:?}", Error::project(error.to_owned()))),
            "a replay that exits 0 with no verdict did not read its expectation"
        );
        drop(ran.release);
    }

    /// Runs the case `test_one` on `frames`, from a stand-in that ends after
    /// them. Gives the outcome, or the `Debug` text of the error, beside the
    /// end that the run of the next test then gives: the line of the end, and
    /// whether the case named it.
    fn run_to_the_end(frames: Vec<Vec<u8>>) -> (Result<Kind, String>, Option<(String, bool)>) {
        to_the_end(zygote_on(frames, Ends::AfterItsFrames))
    }

    /// Runs the case `test_one` on the stand-in `zygote`, whose receiver it
    /// holds, and gives what `run_to_the_end` gives.
    fn to_the_end(
        (mut zygote, _sent): (Zygote, mpsc::Receiver<Option<[File; 2]>>),
    ) -> (Result<Kind, String>, Option<(String, bool)>) {
        let (done, ran) = mpsc::channel();
        std::thread::spawn(move || {
            let outcome = outcome_of(zygote.run("test_one", &Marks::default(), None));
            let end = match zygote.run("test_two", &Marks::default(), None) {
                Gave::Ended(end) => Some((end.error.line(), end.named)),
                Gave::Ran(_) | Gave::Unreached | Gave::Blocked(_) => None,
            };
            drop(done.send((outcome, end)));
        });
        ran.recv_timeout(Duration::from_secs(10))
            .expect("the run returns without a frame that does not come")
    }

    #[test]
    fn a_module_process_that_ends_after_a_case_with_no_replay_leaves_it_its_outcome() {
        let (outcome, end) = run_to_the_end(vec![frame_of(&passed())]);
        assert_eq!(
            outcome,
            Ok(Kind::Passed),
            "each reading came, so the end is no refusal of the case"
        );
        assert_eq!(
            end,
            Some((format!("project error: {ENDED}"), false)),
            "the end is given once, and the case's line does not name it"
        );
    }

    #[test]
    fn a_module_process_that_ends_before_a_replay_gives_an_end_that_the_case_named() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        let (_, end) = run_to_the_end(vec![frame_of(&Message::Facts(Box::new(sent)))]);
        assert_eq!(
            end,
            Some((format!("project error: {ENDED}"), true)),
            "the case's line is the end, so it names it"
        );
    }

    /// The outcome that a case whose line is the end gives, as `to_the_end`
    /// gives it.
    fn the_end() -> Result<Kind, String> {
        Err(format!("{:?}", Error::project(ENDED.to_owned())))
    }

    #[test]
    fn a_module_process_that_ends_before_the_facts_gives_an_end_that_the_case_named() {
        assert_eq!(
            run_to_the_end(Vec::new()),
            (the_end(), Some((format!("project error: {ENDED}"), true))),
            "a case with no facts takes the end as its line, so it names it"
        );
    }

    #[test]
    fn a_module_process_that_ends_before_the_ask_of_a_replay_gives_an_end_that_the_case_named() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        assert_eq!(
            to_the_end(zygote_on(case(sent).into(), Ends::BeforeTheReplay)),
            (the_end(), Some((format!("project error: {ENDED}"), true))),
            "the refusal of the replay is the end, and it is the case's line, so it names it"
        );
    }

    #[test]
    fn a_module_process_that_no_longer_reads_the_ask_of_a_test_gives_an_end_that_the_case_named() {
        let (zygote, sent) = zygote_on(Vec::new(), Ends::BeforeTheAsk);
        let _held = sent
            .recv_timeout(Duration::from_secs(10))
            .expect("the stand-in ends");
        assert_eq!(
            to_the_end((zygote, sent)),
            (the_end(), Some((format!("project error: {ENDED}"), true))),
            "the ask of the test finds the end, which is the case's line, so it names it"
        );
    }

    /// Runs a case whose replay of the second expectation the zygote refuses
    /// with `refusal`, and whose module's process then ends before the frame
    /// of the replay's end.
    fn ended_after_a_refusal(refusal: &Message) -> (Result<Kind, String>, Option<(String, bool)>) {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1)), owed(held_at(2))],
            ..held_three()
        };
        let frames = case(sent).into_iter().chain([frame_of(refusal)]).collect();
        run_to_the_end(frames)
    }

    #[test]
    fn a_module_process_that_ends_after_a_refused_fork_of_a_replay_is_not_named_by_the_case() {
        assert_eq!(
            ended_after_a_refusal(&Message::Refused(REFUSAL.to_owned())),
            (
                Err(format!("{:?}", Error::project(REFUSAL.to_owned()))),
                Some((format!("project error: {ENDED}"), false))
            ),
            "the case's line is the refused fork, so the end is a line of its own"
        );
    }

    #[test]
    fn a_module_process_that_ends_after_a_replay_that_a_wait_took_is_not_named_by_the_case() {
        let taken = "[reaped] a wait in the module took the process that purba forked to read \
                     assert x == 1 alone; leave purba's children unwaited";
        assert_eq!(
            ended_after_a_refusal(&Message::Taken),
            (
                Err(format!("{:?}", Error::project(taken.to_owned()))),
                Some((format!("project error: {ENDED}"), false))
            ),
            "the case's line is the replay that a wait took, so the end is a line of its own"
        );
    }

    #[test]
    fn a_module_process_that_ends_before_the_replay_of_a_case_that_raised_is_not_named() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(unread(1))],
            ..raised()
        };
        let (_, end) = to_the_end(zygote_on(case(sent).into(), Ends::BeforeTheReplay));
        assert_eq!(
            end,
            Some((format!("project error: {ENDED}"), false)),
            "the case's line is its raise, which beats the end, so the end is a line of its own"
        );
    }

    #[test]
    fn a_module_process_that_ends_after_the_facts_gives_the_refusal_of_its_end() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        let ran = run_ending(
            vec![frame_of(&Message::Facts(Box::new(sent)))],
            Ends::AfterItsFrames,
        );
        let refused = Facts {
            refused: Some(ENDED.to_owned()),
            ..held()
        };
        assert_eq!(
            ran.outcome,
            forked(&refused),
            "a case whose expectation no replay read alone gives the end of the module's \
             process, and does not pass"
        );
        drop(ran.release);
    }

    /// The frames of a replay that sends `error`, and that the zygote then
    /// sees end with the exit code of a panic.
    fn replay_with(error: Error) -> [Vec<u8>; 3] {
        [
            frame_of(&Message::Forked),
            frame_of(&Message::Error(error)),
            frame_of(&Message::Ended(125 << 8)),
        ]
    }

    #[test]
    fn a_replay_that_sends_an_internal_error_gives_the_case_that_error() {
        let payload: Box<dyn std::any::Any + Send> = Box::new("a panic in the replay");
        let internal = crate::caught(payload.as_ref());
        let expected = rowed(crate::caught(payload.as_ref()));
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        let frames = case(sent)
            .into_iter()
            .chain(replay_with(internal))
            .collect();
        let ran = run_on(frames);
        assert_eq!(
            ran.outcome,
            Err(expected),
            "the internal error of the replay takes the place of the line that the order gives, \
             as it does for a case"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_that_sends_a_project_error_gives_the_case_that_error() {
        let error = Error::project("test_one.py did not load".to_owned());
        let expected = rowed(Error::project("test_one.py did not load".to_owned()));
        let sent = Facts {
            expectations: vec![held_at(0), owed(unread(1))],
            ..raised()
        };
        let frames = case(sent).into_iter().chain(replay_with(error)).collect();
        let ran = run_on(frames);
        assert_eq!(
            ran.outcome,
            Err(expected),
            "an error that the replay's own process sends takes the place of the line that the \
             order gives, and is no refusal of the zygote"
        );
        drop(ran.release);
    }

    /// What `Zygote::run` gives for the case `test_one`, which carries `marks`,
    /// on `frames`.
    fn ran_on(frames: Vec<Vec<u8>>, marks: Marks<'static>) -> super::Ran {
        let (mut zygote, _sent) = zygote_on(frames, Ends::Never);
        let (done, ran) = mpsc::channel();
        std::thread::spawn(move || {
            let Gave::Ran(ran) = zygote.run("test_one", &marks, None) else {
                panic!("the test runs");
            };
            drop(done.send(ran));
        });
        ran.recv_timeout(Duration::from_secs(10))
            .expect("the run returns without a frame that does not come")
    }

    /// The frames of a case whose two expectations held in order, and of the
    /// replay of the second one, which sends `messages`.
    fn replay_of(messages: impl IntoIterator<Item = Message>) -> Vec<Vec<u8>> {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        case(sent)
            .into_iter()
            .chain([frame_of(&Message::Forked)])
            .chain(messages.into_iter().map(|message| frame_of(&message)))
            .chain([frame_of(&Message::Ended(0))])
            .collect()
    }

    #[test]
    fn a_replay_that_a_wait_took_after_its_verdict_keeps_it() {
        let ran = run_on(replay_of([Message::Found(Found::Holds), Message::Taken]));
        assert_eq!(
            ran.outcome,
            Ok(Kind::Passed),
            "the verdict came before the wait took the replay, so the wait lost nothing"
        );
        drop(ran.release);
    }

    #[test]
    fn a_replay_that_a_wait_took_keeps_each_verdict_before_it() {
        let sent = Facts {
            expectations: vec![held_at(0), owed(held_at(1)), owed(held_at(2))],
            ..held()
        };
        let taken = [Message::Forked, Message::Taken, Message::Ended(0)];
        let frames = case(sent)
            .into_iter()
            .chain(replayed(Found::Refused))
            .chain(taken.iter().map(frame_of))
            .collect();
        let ran = run_on(frames);
        let without_the_wait = Facts {
            expectations: vec![
                held_at(0),
                Expectation {
                    alone: Some(Verdict::Refused),
                    ..held_at(1)
                },
                held_at(2),
            ],
            ..held()
        };
        assert_eq!(
            ran.outcome,
            forked(&without_the_wait),
            "an assert that the replay before the wait reached beats the wait, as it beats a \
             refused fork"
        );
        drop(ran.release);
    }

    #[test]
    fn a_refused_fork_or_a_wait_decides_only_when_no_verdict_before_it_does() {
        let ended = Message::Ended(0);
        let taken = "[reaped] a wait in the module took the process that purba forked to read \
                     assert x == 2 alone; leave purba's children unwaited";
        let differs = "[readings-differ] assert x == 1 holds after the expectations before it, \
                       and not when read alone";
        for (first, second, gives, why) in [
            (
                vec![Message::Found(Found::Holds)],
                Message::Refused(REFUSAL.to_owned()),
                REFUSAL,
                "no replay read the third expectation",
            ),
            (
                vec![Message::Found(Found::Holds), Message::Taken],
                Message::Taken,
                taken,
                "a wait took both replays, and only the first sent its verdict",
            ),
            (
                vec![Message::Found(Found::Fails(None))],
                Message::Taken,
                differs,
                "the first replay differs from the reading in order, which beats the wait",
            ),
        ] {
            let replays = first.iter().chain([&ended, &second, &ended]).map(frame_of);
            let ran = run_on(case(two_owed()).into_iter().chain(replays).collect());
            assert_eq!(
                ran.outcome,
                Err(format!("{:?}", Error::project(gives.to_owned()))),
                "{why}"
            );
            drop(ran.release);
        }
    }

    #[test]
    fn a_replay_that_sends_two_errors_gives_the_last() {
        let error = |words: &str| Error::project(words.to_owned());
        let ran = run_on(replay_of([
            Message::Error(error("the first")),
            Message::Error(error("the last")),
        ]));
        assert_eq!(
            ran.outcome,
            Err(rowed(error("the last"))),
            "the last error that a replay sent takes the place of the outcome"
        );
        drop(ran.release);
    }

    #[test]
    fn a_line_of_a_replay_comes_beside_the_outcome_of_its_case() {
        let frames = replay_of([
            Message::Beside(line(None, Step::Test)),
            Message::Found(Found::Holds),
        ]);
        let words: Vec<_> = ran_on(frames, Marks::default())
            .lines
            .into_iter()
            .map(|line| line.words)
            .collect();
        assert_eq!(
            words,
            ["a fault"],
            "the line that the replay sent is a line of its case"
        );
    }

    #[test]
    fn a_replay_that_sends_an_error_drops_each_verdict_before_it() {
        let sent = Facts {
            path: vec![PathFault {
                line: 3,
                reached: None,
                how: How::DidNotRun,
            }],
            expectations: vec![held_at(0), owed(held_at(1)), owed(held_at(2))],
            ..held()
        };
        let frames = case(sent)
            .into_iter()
            .chain(replayed(Found::Refused))
            .chain(replay_with(Error::project("no load".to_owned())))
            .collect();
        let marks = Marks {
            suppressions: vec![("second-path", "a reason")],
            ..Marks::default()
        };
        let checks: Vec<_> = ran_on(frames, marks)
            .suppressed
            .warnings
            .into_iter()
            .map(|warning| warning.check)
            .collect();
        assert_eq!(
            checks,
            ["second-path"],
            "an assert that the first replay reached hides no warning, once the error of the \
             second one decides the case"
        );
    }

    #[test]
    fn a_wait_that_took_the_tests_process_counts_only_when_it_sent_nothing() {
        let error = || Error::project("test_one.py did not load".to_owned());
        let reaped = "[reaped] a wait in the module took the test's process that purba forked; \
                      leave purba's children unwaited";
        for (sent, gives, why) in [
            (
                None,
                Err(format!("{:?}", Error::project(reaped.to_owned()))),
                "a process that sent nothing leaves only the wait to name",
            ),
            (
                Some(Message::Error(error())),
                Err(format!("{:?}", error())),
                "the error that the process sent names its own fault",
            ),
            (
                Some(passed()),
                Ok(Kind::Passed),
                "the facts came before the wait took the process, so the wait lost nothing",
            ),
        ] {
            let frames = sent
                .iter()
                .chain([&Message::Taken, &Message::Ended(0)])
                .map(frame_of)
                .collect();
            let ran = run_on(frames);
            assert_eq!(ran.outcome, gives, "{why}");
            drop(ran.release);
        }
    }

    /// The facts of a case whose three expectations held in order, and whose
    /// last two a replay must read alone.
    fn two_owed() -> Facts {
        Facts {
            expectations: vec![held_at(0), owed(held_at(1)), owed(held_at(2))],
            ..held_three()
        }
    }

    #[test]
    fn a_module_process_that_ends_after_a_verdict_is_a_refusal_only_when_an_expectation_is_left() {
        let ending = |facts| {
            let verdict = frame_of(&Message::Found(Found::Holds));
            run_to_the_end(case(facts).into_iter().chain([verdict]).collect())
        };
        let one_owed = Facts {
            expectations: vec![held_at(0), owed(held_at(1))],
            ..held()
        };
        let end = format!("project error: {ENDED}");
        assert_eq!(
            ending(one_owed),
            (Ok(Kind::Passed), Some((end.clone(), false))),
            "each verdict came, so the end is a line of its own"
        );
        assert_eq!(
            ending(two_owed()),
            (the_end(), Some((end, true))),
            "no replay read the third expectation, so the case does not pass"
        );
    }

    #[test]
    fn an_error_of_a_replay_beats_its_verdict_and_a_wait_that_took_it() {
        let error = || Error::project("no load".to_owned());
        for (messages, why) in [
            (
                [Message::Found(Found::Holds), Message::Error(error())],
                "the error comes after a verdict",
            ),
            (
                [Message::Error(error()), Message::Taken],
                "the error names its own fault, and the wait lost nothing",
            ),
        ] {
            let ran = run_on(replay_of(messages));
            assert_eq!(ran.outcome, Err(rowed(error())), "{why}");
            drop(ran.release);
        }
    }

    #[test]
    fn no_replay_follows_an_error_a_refused_fork_or_a_wait_of_a_replay() {
        let error = || Error::project("no load".to_owned());
        let taken = "[reaped] a wait in the module took the process that purba forked to read \
                     assert x == 1 alone; leave purba's children unwaited";
        for (sent, gives) in [
            (Message::Error(error()), rowed(error())),
            (
                Message::Refused(REFUSAL.to_owned()),
                format!("{:?}", Error::project(REFUSAL.to_owned())),
            ),
            (
                Message::Taken,
                format!("{:?}", Error::project(taken.to_owned())),
            ),
        ] {
            let replay = [frame_of(&sent), frame_of(&Message::Ended(0))];
            let ran = run_on(case(two_owed()).into_iter().chain(replay).collect());
            assert_eq!(
                ran.outcome,
                Err(gives),
                "purba waits for no replay of the third expectation"
            );
            drop(ran.release);
        }
    }

    #[test]
    fn a_replay_follows_a_verdict_that_differs_from_the_reading_in_order() {
        for found in [Found::Fails(None), Found::Raises(None)] {
            let gave = format!("{found:?}");
            let frames = case(two_owed())
                .into_iter()
                .chain(replayed(found))
                .chain(replayed(Found::Refused))
                .collect();
            let refused = Facts {
                expectations: vec![
                    held_at(0),
                    held_at(1),
                    Expectation {
                        alone: Some(Verdict::Refused),
                        ..held_at(2)
                    },
                ],
                ..held_three()
            };
            let ran = run_on(frames);
            assert_eq!(
                ran.outcome,
                forked(&refused),
                "an assert that the second replay reached beats the first one, which gave \
                 {gave}"
            );
            drop(ran.release);
        }
    }

    #[test]
    fn a_known_failure_turns_the_outcome_after_a_replay() {
        let marks = Marks {
            known_failure: Some("a reason"),
            ..Marks::default()
        };
        let ran = ran_on(replay_of([Message::Found(Found::Holds)]), marks);
        assert_eq!(
            outcome_of(Gave::Ran(ran)),
            Ok(Kind::KnownFailurePassed),
            "the mark turns a case that passed, also when a replay read its expectation"
        );
    }

    #[test]
    fn no_replay_follows_an_error_or_an_interrupt_of_the_case() {
        let error = || Error::project("no load".to_owned());
        for (sent, gives) in [
            (Message::Error(error()), Err(format!("{:?}", error()))),
            (Message::Interrupted, Ok(Kind::Interrupted)),
        ] {
            let [facts, ended] = case(two_owed());
            let ran = run_on(vec![facts, frame_of(&sent), ended]);
            assert_eq!(ran.outcome, gives, "purba waits for no replay");
            drop(ran.release);
        }
    }

    #[test]
    fn a_wait_that_took_the_tests_process_beats_the_end_of_the_modules_process() {
        let reaped = "[reaped] a wait in the module took the test's process that purba forked; \
                      leave purba's children unwaited";
        assert_eq!(
            run_to_the_end(vec![frame_of(&Message::Taken)]),
            (
                Err(format!("{:?}", Error::project(reaped.to_owned()))),
                Some((format!("project error: {ENDED}"), false))
            ),
            "the case's line is the wait, so the end is a line of its own"
        );
    }

    #[test]
    fn the_end_of_the_modules_process_is_a_refusal_after_a_line_that_ends_the_replays() {
        let ends = Line {
            ends_replays: true,
            ..line(None, Step::Test)
        };
        let [facts, _] = case(two_owed());
        assert_eq!(
            run_to_the_end(vec![facts, frame_of(&Message::Beside(ends))]),
            (the_end(), Some((format!("project error: {ENDED}"), true))),
            "no replay read the later expectations"
        );
    }
}
