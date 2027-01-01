//! The stocks that the cases of a run share, seen from purba. A process that runs no test
//! holds each one, as `worker/stock.rs` says. purba starts it as the first case takes it,
//! compares its fingerprint before and after each case that takes it, and stops it at the end
//! of the run.
//!
//! `docs/decisions/the-cases-of-a-run-can-share-one-stock.md`

use std::fs::File;
use std::io::Read;
use std::os::fd::AsRawFd;
use std::time::{Duration, Instant};

use purba_assertion::Reads;
use purba_config::{FromRoot, Seconds};
use purba_errors::Error;
use purba_fixtures::Changed;
use purba_fixtures::shared::{Print, Want};
use purba_kit::{FINGERPRINT, START, STOP};
use pyo3::{Py, Python};

use super::{Event, Zygote, pipe};
use crate::facts::{Line, Step};
use crate::frame::{Message, Said, Share};
use crate::limit::{self, Past};
use crate::process::{
    self, Child, Forked, Held, Role, Timed, Wake, Wrote, fork, lost, place_of_a_stock, wake,
    write_to,
};
use crate::worker::{self, directory};
use crate::{Module, Purba, interrupt, watch, whence};

/// A case that took a stock, and what purba needs to run it again.
#[derive(Debug, Clone)]
pub struct Taker {
    /// Its place among the tests of its module that purba asked for.
    pub at: usize,
    /// Its identity, as a line shows it.
    pub label: String,
    pub function: String,
    pub case: Option<String>,
    pub limit: u32,
    pub module: FromRoot,
    /// When purba asked for it.
    pub started: Instant,
}

impl Taker {
    /// How a line tells the tester which test to change.
    fn short(&self) -> &str {
        self.label.rsplit("::").next().unwrap_or(&self.label)
    }
}

/// What a line charges that stands beside the outcome of no test that runs now.
pub enum Charges {
    Test(usize),
    Module(FromRoot),
}

/// What a fingerprint showed.
pub enum Seen {
    /// The text of the first one, and of this one.
    Differs(String, String),
    /// The words and the rows of a raise, of an end, or of a call past its limit.
    Raised(String, Option<String>),
}

impl Seen {
    /// The line of this after a case that changed the stock `name`.
    fn of_the_case(self, name: &str, by: &Taker) -> Line {
        let way = format!(
            "after the case: give {} a stock of its own on {name}, which undoes the change",
            by.short()
        );
        self.line(name, &way, by.short())
    }

    /// The line of this after a case that changed the stock `name` once it had ended.
    fn late(self, name: &str, when: &str, by: &Taker) -> Line {
        let way = format!("{when}: let {} wait for the change", by.short());
        self.line(name, &way, by.short())
    }

    /// The line of this as no rerun of a case repeats it.
    fn of_no_case(self, name: &str, when: &str) -> Line {
        let way = format!("{when}: an earlier test changed it late");
        self.line(name, &way, "an earlier test")
    }

    /// The line of this. `when_and_way` follows the name of the stock that changed. After a
    /// raise, the line says to look in `whom` instead.
    fn line(self, name: &str, when_and_way: &str, whom: &str) -> Line {
        let (check, words, rows) = match self {
            Self::Differs(first, now) => (
                Some("stock-left-changed".to_owned()),
                format!("{name} {when_and_way}"),
                Some(format!("expected  {first}\nreading   {now}")),
            ),
            Self::Raised(words, rows) => {
                let when = when_and_way.split(": ").next().unwrap_or(when_and_way);
                let way = format!("look in {whom} for what ends {name}");
                (None, format!("{words} {when}: {way}"), rows)
            }
        };
        Line {
            check,
            words,
            rows,
            charges: Step::Test,
            ends_replays: true,
        }
    }
}

/// A stock that differs after a case.
pub struct Differing {
    at: usize,
    /// The key of each stock of the case that sits on it.
    holds: Vec<String>,
    seen: Seen,
    /// The last case before this one that took it since its start.
    earlier: Option<Taker>,
}

enum Compared {
    Same,
    Interrupted,
    Seen(Seen),
}

/// Why a stock did not start.
enum Down {
    Interrupted,
    Failed(String, Option<String>),
    Blocked(String),
}

/// What purba gives a case that takes shared stocks.
pub enum Gives {
    Share(Share),
    /// The stock at this place changed since the last case that took it ended.
    Late(usize, Seen),
}

struct Stock {
    want: Want,
    /// The module whose case took it first.
    path: FromRoot,
    up: Option<Holder>,
    /// The pickle of its value, while it is up.
    value: Vec<u8>,
    /// The first fingerprint of its first start.
    first: Option<Print>,
    /// The last case that took it since its last start.
    last: Option<Taker>,
    /// Who left it changed, as a line says it.
    left_by: String,
    /// The words that block each later case that takes it.
    blocks: Option<String>,
}

/// Each shared stock of a run.
pub struct Shared {
    hook: &'static Py<watch::Hook>,
    folders: whence::Folders,
    seed: u32,
    limit: Seconds,
    stocks: Vec<Stock>,
    /// The place of each stock that the case that runs now took, and the key of each stock of
    /// one case that sits on it.
    taken: Vec<(usize, Vec<String>)>,
    /// The place of each stock that a rerun of a case took.
    reran: Vec<usize>,
    /// Whether a stock started or stopped since purba last walked the tree.
    pub moved: bool,
    /// Each line that charges no test that runs now.
    pub beside: Vec<(Charges, Error)>,
    /// What each stock wrote that a line names.
    pub wrote: Vec<Wrote>,
}

/// A process that holds a stock, seen from purba.
struct Holder {
    child: Child,
    wake: &'static Wake,
    asks: File,
    /// The pipe of its answers, until it ends.
    frames: Option<File>,
    bytes: Vec<u8>,
    held: Held,
    /// Whether the process ended, or ends by itself, so that purba asks it nothing more.
    gone: bool,
}

impl Holder {
    /// Asks `message`, and waits for the answer, or for the wait status of a process that
    /// ended with none. Gives what the time limit did to the call too.
    fn ask(&mut self, message: &Message) -> (Result<Said, libc::c_int>, Option<Past>) {
        drop(message.write(&mut self.asks));
        self.hears()
    }

    fn hears(&mut self) -> (Result<Said, libc::c_int>, Option<Past>) {
        let mut ended = None;
        let heard = loop {
            if let Some(message) = Message::take(&mut self.bytes) {
                if let Ok(Message::Said(said)) = message {
                    break Ok(said);
                }
                continue;
            }
            ended = ended.or_else(|| self.child.stock_ended());
            if self
                .wake
                .wait(self.frames.as_ref(), if ended.is_some() { 0 } else { -1 })
            {
                let mut chunk = [0; 8192];
                match self.frames.as_mut().map(|frames| frames.read(&mut chunk)) {
                    Some(Ok(length @ 1..)) => self.bytes.extend_from_slice(&chunk[..length]),
                    Some(Err(error)) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    _ => self.frames = None,
                }
            } else if let Some(status) = ended {
                self.gone = true;
                break Err(status);
            }
        };
        (heard, limit::taken(Timed::Stock))
    }

    /// Waits for the answer of `start`. A process whose start raised ends by itself.
    fn starts(&mut self) -> (Result<Said, libc::c_int>, Option<Past>) {
        let (heard, past) = self.hears();
        if matches!(heard, Ok(Said::Raised(..))) {
            self.reaps();
            self.gone = true;
        }
        (heard, past)
    }

    /// Waits for the process to end, which it does by itself after its last answer.
    fn reaps(&self) {
        while self.child.stock_ended().is_none() {
            self.wake.wait(None, -1);
        }
    }
}

impl Shared {
    pub fn new(purba: &Purba<'_>) -> Self {
        Self {
            hook: purba.hook,
            folders: purba.folders.clone(),
            seed: purba.seed,
            limit: purba.limit,
            stocks: Vec::new(),
            taken: Vec::new(),
            reran: Vec::new(),
            moved: false,
            beside: Vec::new(),
            wrote: Vec::new(),
        }
    }

    /// Closes the copies of purba's pipes in a process that purba just forked. Else the
    /// process at the other end never sees that purba ended.
    pub fn leaves(&self) {
        for holder in self.stocks.iter().filter_map(|stock| stock.up.as_ref()) {
            close(&holder.asks);
            holder.frames.iter().for_each(close);
        }
    }

    /// Starts each stock of `wants` that is not up, and compares each other one, unless the
    /// case runs again, as `compares` says. `path` is the `sys.path` of the case `by`.
    pub fn gives(
        &mut self,
        zygote: &Zygote,
        module: &Module,
        (wants, path): (&[Want], &[String]),
        by: &Taker,
        compares: bool,
    ) -> Gives {
        let mut taken = Vec::new();
        for want in wants {
            let found = self
                .stocks
                .iter()
                .position(|stock| stock.want.key == want.key);
            let at = found.unwrap_or_else(|| {
                self.stocks.push(Stock {
                    want: want.clone(),
                    path: by.module.clone(),
                    up: None,
                    value: Vec::new(),
                    first: None,
                    last: None,
                    left_by: String::new(),
                    blocks: None,
                });
                self.stocks.len() - 1
            });
            if let Some(words) = &self.stocks[at].blocks {
                return Gives::Share(Share::Blocked(words.clone()));
            }
            if self.stocks[at].up.is_none() {
                match self.start(zygote, module, at, path, by) {
                    Ok(()) => {}
                    Err(Down::Interrupted) => return Gives::Share(Share::Interrupted),
                    Err(Down::Failed(words, rows)) => {
                        return Gives::Share(Share::Failed(words, rows));
                    }
                    Err(Down::Blocked(words)) => return Gives::Share(Share::Blocked(words)),
                }
            } else if compares {
                match self.compare(at) {
                    Compared::Same => {}
                    Compared::Interrupted => return Gives::Share(Share::Interrupted),
                    Compared::Seen(seen) => return Gives::Late(at, seen),
                }
            }
            taken.push((at, want.holds.clone()));
        }
        let values = taken.iter().map(|(at, _)| {
            let stock = &self.stocks[*at];
            (stock.want.key.clone(), stock.value.clone())
        });
        let values = values.collect();
        if compares {
            self.taken = taken;
        } else {
            self.reran.extend(taken.iter().map(|(at, _)| at));
        }
        Gives::Share(Share::Values(values))
    }

    /// Starts the stock at the place `at`, for the case `by`.
    fn start(
        &mut self,
        zygote: &Zygote,
        module: &Module,
        at: usize,
        path: &[String],
        by: &Taker,
    ) -> Result<(), Down> {
        if interrupt::first() != 0 {
            return Err(Down::Interrupted);
        }
        let name = self.stocks[at].want.name.clone();
        let mut holder = match self.forks(zygote, module, at, path) {
            Ok(holder) => holder,
            Err(words) => return Err(self.fails(at, by, words, None)),
        };
        let (heard, past) = holder.starts();
        let failed = match (heard, past) {
            (Ok(Said::Started(value)), None) if interrupt::first() == 0 => {
                self.keeps(at, holder, value);
                return self.prints(at, by);
            }
            (_, Some(past)) => (past.words(&format!("{name}.{START}")), past.rows),
            (Ok(Said::Raised(words, rows)), None) => (words, rows),
            (Err(status), None) => {
                let ended = lost(status, &format!("its {START} ended"));
                (format!("{name}: {ended}"), None)
            }
            (Ok(_), None) => <(String, Option<String>)>::default(),
        };
        self.shows(&holder);
        self.keeps(at, holder, Vec::new());
        self.end(at);
        if interrupt::first() != 0 {
            return Err(Down::Interrupted);
        }
        Err(self.fails(at, by, failed.0, failed.1))
    }

    /// Takes the first fingerprint of the stock at `at`, which just started for the case `by`.
    fn prints(&mut self, at: usize, by: &Taker) -> Result<(), Down> {
        let stock = &mut self.stocks[at];
        let name = stock.want.name.clone();
        let Some(holder) = &mut stock.up else {
            return Ok(());
        };
        let (heard, past) = holder.ask(&Message::First(stock.first.clone()));
        let (words, rows) = match (heard, past) {
            _ if interrupt::first() != 0 => {
                self.end(at);
                return Err(Down::Interrupted);
            }
            (_, Some(past)) => (past.words(&format!("{name}.{FINGERPRINT}")), past.rows),
            (Ok(Said::First(print, None)), None) => {
                self.stocks[at].first.get_or_insert(print);
                return Ok(());
            }
            (Ok(Said::First(_, Some((first, now)))), None) => {
                self.end(at);
                let words = format!(
                    "{} left {name} changed, and a new start of {name} gives another \
                     fingerprint: expected {first}, reading {now}: let {STOP} remove what \
                     {START} reads",
                    self.stocks[at].left_by
                );
                self.stocks[at].blocks = Some(words.clone());
                return Err(Down::Blocked(words));
            }
            (Ok(Said::Raised(words, rows)), None) => (words, rows),
            (Ok(_), None) => unreachable!("the process answers what purba asks"),
            (Err(status), None) => {
                let words = format!("{name}: {}", lost(status, "its first fingerprint"));
                (words, None)
            }
        };
        self.end(at);
        Err(self.fails(at, by, words, rows))
    }

    /// Blocks each later case that takes the stock at `at`, which did not start for `by`.
    fn fails(&mut self, at: usize, by: &Taker, words: String, rows: Option<String>) -> Down {
        let stock = &mut self.stocks[at];
        stock.blocks = Some(format!(
            "{} did not start for {}",
            stock.want.name, by.label
        ));
        Down::Failed(words, rows)
    }

    /// Keeps `holder` as the process that holds the stock at `at`.
    fn keeps(&mut self, at: usize, holder: Holder, value: Vec<u8>) {
        let stock = &mut self.stocks[at];
        (stock.up, stock.value, stock.last) = (Some(holder), value, None);
        self.moved = true;
    }

    /// Keeps what the process of `holder` wrote, for the line that names its stock.
    fn shows(&mut self, holder: &Holder) {
        self.wrote.extend(holder.held.text());
    }

    /// Forks the process that holds the stock at `at`.
    fn forks(
        &self,
        zygote: &Zygote,
        module: &Module,
        at: usize,
        path: &[String],
    ) -> Result<Holder, String> {
        let want = &self.stocks[at].want;
        let refused = |error: std::io::Error| format!("purba cannot fork: {error}");
        let place = place_of_a_stock().ok_or_else(|| {
            format!(
                "{} did not start: a run holds at most 64 shared stocks",
                want.name
            )
        })?;
        let (asks_in, asks_out) = pipe().map_err(refused)?;
        let (frames_in, frames_out) = pipe().map_err(refused)?;
        let wake = wake().map_err(refused)?;
        let held = directory::made_in_first("file", Held::open)?;
        Python::attach(|py| match fork(py, Role::Stock(place), || {}) {
            Ok(Forked::Child) => {
                self.leaves();
                zygote.tests.iter().chain(&zygote.frames).for_each(close);
                drop((asks_out, frames_in));
                write_to(py, held);
                let needs = self
                    .stocks
                    .iter()
                    .filter(|stock| want.needs.contains(&stock.want.key));
                let start = worker::stock::Start {
                    want,
                    values: needs
                        .map(|stock| (stock.want.key.clone(), stock.value.clone()))
                        .collect(),
                    path,
                    module,
                    limit: self.limit,
                };
                let own = (self.hook, &self.folders, self.seed);
                worker::stock::stock(py, own, &start, File::from(asks_in), File::from(frames_out))
            }
            Ok(Forked::Parent(child)) => {
                limit::start_forked(py, Timed::Stock, child.pid(), self.limit);
                Ok(Holder {
                    child,
                    wake,
                    asks: File::from(asks_out),
                    frames: Some(File::from(frames_in)),
                    bytes: Vec::new(),
                    held,
                    gone: false,
                })
            }
            Err(error) => Err(refused(error)),
        })
    }

    /// Compares the fingerprint of the stock at `at` with its first one.
    fn compare(&mut self, at: usize) -> Compared {
        let stock = &mut self.stocks[at];
        let name = &stock.want.name;
        let Some(holder) = &mut stock.up else {
            return Compared::Same;
        };
        let (heard, past) = holder.ask(&Message::Compare);
        if interrupt::first() != 0 {
            return Compared::Interrupted;
        }
        Compared::Seen(match (heard, past) {
            (_, Some(past)) => {
                let words = past.words(&format!("{name}.{FINGERPRINT}"));
                Seen::Raised(words, past.rows)
            }
            (Ok(Said::Differs(first, now)), None) => Seen::Differs(first, now),
            (Ok(Said::Raised(words, rows)), None) => Seen::Raised(words, rows),
            (Ok(_), None) => return Compared::Same,
            (Err(status), None) => {
                let ended = lost(status, &format!("its {FINGERPRINT}"));
                Seen::Raised(format!("{name}: {ended}"), None)
            }
        })
    }

    /// Stops the stock at `at`, after each stock that takes it. What its `stop` raised
    /// charges the module that took the stock first.
    fn end(&mut self, at: usize) {
        let key = self.stocks[at].want.key.clone();
        for above in 0..self.stocks.len() {
            let stock = &self.stocks[above];
            if stock.up.is_some() && stock.want.needs.contains(&key) {
                self.end(above);
            }
        }
        let Some(mut holder) = self.stocks[at].up.take() else {
            return;
        };
        if holder.gone {
            return;
        }
        self.moved = true;
        let (heard, past) = holder.ask(&Message::Stop);
        if heard.is_ok() {
            holder.reaps();
        }
        if process::killed() {
            return;
        }
        let stock = &self.stocks[at];
        let name = &stock.want.name;
        let mut errors = Vec::new();
        let mut left_alive = Vec::new();
        match heard {
            Ok(Said::Stopped { raised, left }) => {
                left_alive = left;
                if let (Some((words, rows)), None) = (raised, &past) {
                    errors.push(Error::project(words).raised_in(rows));
                }
            }
            Err(status) if past.is_none() => {
                let ended = lost(status, &format!("its {STOP} ended"));
                errors.push(Error::project(format!("{name}: {ended}")));
            }
            _ => {}
        }
        errors.extend(past.map(|past| past.error(&format!("{name}.{STOP}"))));
        if !left_alive.is_empty() {
            let (what, them) = match &left_alive[..] {
                [one] => (program(one), "it"),
                many => (format!("{} processes", many.len()), "them"),
            };
            errors.push(Error::project(format!(
                "[stock-left-process] {name}.{STOP} left {what} alive ({}): end {them} in {STOP}",
                left_alive.join("; ")
            )));
        }
        if !errors.is_empty() {
            let path = stock.path.clone();
            self.shows(&holder);
            let lines = errors.into_iter();
            self.beside
                .extend(lines.map(|error| (Charges::Module(path.clone()), error)));
        }
    }

    /// Stops each stock, the last one that started first.
    pub fn ends(&mut self) {
        for at in (0..self.stocks.len()).rev() {
            self.end(at);
        }
    }

    /// Compares each stock that the case took, once a process of it ended. Gives each one that
    /// differs, a stock before the ones that it takes.
    pub fn differing(&mut self) -> Vec<Differing> {
        let mut differing = Vec::new();
        for (at, holds) in self.taken.clone().into_iter().rev() {
            match self.compare(at) {
                Compared::Same => {}
                Compared::Interrupted => return Vec::new(),
                Compared::Seen(seen) => differing.push(Differing {
                    at,
                    holds,
                    seen,
                    earlier: self.stocks[at].last.clone(),
                }),
            }
        }
        differing
    }

    /// Gives the line of each stock of `differing` that the case `by` changed. `changed` holds
    /// each stock of one case that its undo left changed.
    pub fn after(
        &mut self,
        zygote: &mut Zygote,
        module: &Module,
        by: &Taker,
        changed: &[Changed],
        differing: Vec<Differing>,
    ) -> Vec<Line> {
        let mut lines = Vec::new();
        // No rerun may start from a stock that still holds the change.
        for stock in &differing {
            self.end(stock.at);
        }
        for Differing {
            at,
            holds,
            seen,
            earlier,
        } in differing
        {
            let name = self.stocks[at].want.name.clone();
            self.stocks[at].left_by.clone_from(&by.label);
            // A rerun for the stock before it can have changed it again.
            self.end(at);
            // The line of the stock of the case names the same change.
            if changed.iter().any(|stock| holds.contains(&stock.key)) {
                continue;
            }
            let Some(earlier) = earlier else {
                lines.push(seen.of_the_case(&name, by));
                continue;
            };
            let waited = earlier.started.elapsed();
            match self.again(zygote, module, by, at, Duration::ZERO) {
                Ok(true) => lines.push(seen.of_the_case(&name, by)),
                Ok(false) => {
                    "an earlier test".clone_into(&mut self.stocks[at].left_by);
                    if self.did(zygote, module, &earlier, at, waited) {
                        let when = format!(
                            "after the case, late: {} alone leaves it as it was",
                            by.label
                        );
                        let line = seen.late(&name, &when, &earlier);
                        self.beside.push((Charges::Test(earlier.at), line.error()));
                        self.stocks[at].left_by = earlier.label;
                    } else if interrupt::first() == 0 {
                        let when = format!("after {}, which alone leaves it as it was", by.label);
                        self.of_module(module, seen.of_no_case(&name, &when));
                    }
                }
                Err(_) if interrupt::first() != 0 => break,
                Err(why) => lines.push(seen.line(&name, &why, by.short())),
            }
            self.leaves_no_rerun();
        }
        lines
    }

    /// Looks for the case that changed the stock at `at` since the last case that took it
    /// ended, as `seen` shows.
    pub fn settles(&mut self, zygote: &mut Zygote, module: &Module, at: usize, seen: Seen) {
        let name = self.stocks[at].want.name.clone();
        let earlier = self.stocks[at].last.take();
        "an earlier test".clone_into(&mut self.stocks[at].left_by);
        self.end(at);
        let when = "before the next case that takes it";
        let waited = earlier.as_ref().map(|earlier| earlier.started.elapsed());
        if let (Some(earlier), Some(waited)) = (earlier, waited)
            && self.did(zygote, module, &earlier, at, waited)
        {
            let line = seen.late(&name, when, &earlier);
            self.beside.push((Charges::Test(earlier.at), line.error()));
            self.stocks[at].left_by = earlier.label;
        } else if interrupt::first() == 0 {
            self.of_module(module, seen.of_no_case(&name, when));
        }
        self.leaves_no_rerun();
    }

    /// Stops each stock that a rerun took. What the rerun changes late would else charge a
    /// case that comes after it.
    fn leaves_no_rerun(&mut self) {
        for at in std::mem::take(&mut self.reran) {
            self.end(at);
        }
    }

    fn of_module(&mut self, module: &Module, line: Line) {
        let error = line.error();
        self.beside
            .push((Charges::Module(module.path.clone()), error));
    }

    /// Whether the case `earlier`, of this module, changes the stock at `at` when it runs
    /// alone, within the time `waited`.
    fn did(
        &mut self,
        zygote: &mut Zygote,
        module: &Module,
        earlier: &Taker,
        at: usize,
        waited: Duration,
    ) -> bool {
        self.leaves_no_rerun();
        earlier.module == module.path && self.again(zygote, module, earlier, at, waited) == Ok(true)
    }

    /// Runs the case `by` again, alone, and prints nothing of it. Gives whether the stock at
    /// `at` changed within the time `watches` from its start. Where that cannot show, gives
    /// why, as a line says it after the name of the stock. A stock that changed is down after
    /// this.
    fn again(
        &mut self,
        zygote: &mut Zygote,
        module: &Module,
        by: &Taker,
        at: usize,
        watches: Duration,
    ) -> Result<bool, String> {
        let name = self.stocks[at].want.name.clone();
        let alone = format!(
            "after the case: run {} alone to see whether it changes {name}",
            by.short()
        );
        let directory = directory::make().map_err(|_| alone.clone())?;
        let by = Taker {
            started: Instant::now(),
            ..by.clone()
        };
        zygote.ask(&Message::Replay {
            function: by.function.clone(),
            case: by.case.clone(),
            // No expectation has this index, so the run reads each one in order.
            index: usize::MAX,
            reads: Reads::InOrder,
            met: interrupt::met(),
            directory: directory.clone().into_os_string(),
            limit: by.limit,
        });
        let mut failed = false;
        let ran = zygote.until(|zygote, event| {
            match event {
                Event::Frame(Message::Wants { wants, path }) => {
                    let given = self.gives(zygote, module, (&wants, &path), &by, false);
                    if let Gives::Share(share) = given {
                        // Only this line says why each later case is blocked.
                        if let Share::Failed(words, rows) = &share {
                            failed = true;
                            let error = Error::project(words.clone()).raised_in(rows.clone());
                            self.beside.push((Charges::Test(by.at), error));
                        }
                        zygote.ask(&Message::Shares(share));
                    }
                }
                Event::Frame(Message::Loaded) => zygote.ask(&Message::Walked),
                Event::Frame(Message::Ended(_)) => {
                    zygote.forking = false;
                    return Some(true);
                }
                Event::Frame(Message::Unreached) | Event::Ended(..) => return Some(false),
                Event::Frame(_) | Event::Interrupt => {}
            }
            None
        });
        drop(limit::taken(Timed::Test));
        drop(directory::remove(&directory));
        if self.stocks[at].blocks.is_some() {
            let start = format!("after the case, and a new start of {name}");
            return Err(if failed {
                format!("{start} fails: let {STOP} free what {START} needs")
            } else {
                format!("{start} gives another fingerprint: let {STOP} remove what {START} reads")
            });
        }
        if !ran || self.stocks[at].up.is_none() {
            return Err(alone);
        }
        loop {
            match self.compare(at) {
                Compared::Same => {}
                Compared::Interrupted => return Err(alone),
                Compared::Seen(_) => {
                    self.end(at);
                    return Ok(true);
                }
            }
            if by.started.elapsed() >= watches {
                return Ok(false);
            }
            if let Some(holder) = &self.stocks[at].up {
                holder.wake.wait(None, 20);
            }
        }
    }

    /// Says that the case `by` ended, with each of its replays.
    pub fn ran(&mut self, by: &Taker) {
        for (at, _) in std::mem::take(&mut self.taken) {
            let stock = &mut self.stocks[at];
            if stock.up.is_some() {
                stock.last = Some(by.clone());
            }
        }
    }
}

impl Drop for Shared {
    /// Stops each stock that a run that broke off left up.
    fn drop(&mut self) {
        self.ends();
    }
}

/// Closes this process's copy of `file`, which nothing here drops later.
fn close(file: &File) {
    // SAFETY: a process that purba forked never returns to the owner of `file`.
    unsafe { libc::close(file.as_raw_fd()) };
}

/// The program of a process that `named` names, as `pid 7: /usr/bin/python -m http.server`.
fn program(named: &str) -> String {
    let command = named.split_once(": ").map(|(_, command)| command);
    match command {
        Some(command) if !command.starts_with("a fork of ") => {
            let program = command.split(' ').next().unwrap_or(command);
            program.rsplit('/').next().unwrap_or(program).to_owned()
        }
        _ => "a process".to_owned(),
    }
}
