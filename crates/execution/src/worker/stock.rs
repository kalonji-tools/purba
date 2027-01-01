//! The life of a process that holds a stock that the cases of a run share. It runs no test.
//! It starts the stock, answers each ask of purba, and stops the stock once purba asks for
//! that, or once purba ended. purba's side is in `run/shared.rs`.
//!
//! `docs/decisions/the-cases-of-a-run-can-share-one-stock.md`

use std::fs::File;
use std::panic::AssertUnwindSafe;

use purba_config::Seconds;
use purba_fixtures::Undoing;
use purba_fixtures::shared::{Compared, Shared, Values, Want};
use pyo3::types::{PyAnyMethods, PyModule};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python};

use super::{Worker, call_atexit, exit};
use crate::frame::{Message, Said};
use crate::process::{Timed, flush};
use crate::{Error, Module, interrupt, limit, watch, whence};

/// What a stock starts from.
pub struct Start<'a> {
    pub want: &'a Want,
    /// The value of each shared stock that it takes.
    pub values: Values,
    /// The `sys.path` of the case that asked for it.
    pub path: &'a [String],
    /// The module of that case.
    pub module: &'a Module,
    /// The limit of each call.
    pub limit: Seconds,
}

type Raised = (String, Option<String>);

/// What a call gives that an interrupt came before. purba got that interrupt too, and shows
/// no word of the call.
fn stopped() -> Raised {
    ("interrupted".to_owned(), None)
}

/// Lives as the process that holds the stock, and ends the process.
pub fn stock<'py>(
    py: Python<'py>,
    (hook, folders, seed): (&'static Py<watch::Hook>, &'py whence::Folders, u32),
    start: &Start<'_>,
    asks: File,
    frames: File,
) -> ! {
    drop(std::panic::catch_unwind(AssertUnwindSafe(|| {
        let worker = Worker::new(py, hook, folders, seed);
        live(worker, start, asks, frames)
    })));
    exit(125)
}

fn live(mut worker: Worker<'_>, start: &Start<'_>, mut asks: File, mut frames: File) -> ! {
    let py = worker.py;
    call_atexit(py, "_clear");
    drop(limit::arm(py));
    purba_kit::no_debugger(py);
    watch::mark(true);
    limit::start(py, Timed::Stock, start.limit);
    let class = class(&mut worker, start);
    let undoing = undoing(&worker);
    let (started, gave) = match class {
        Ok(class) => {
            let starts = || Shared::start(&class, &start.values, &undoing);
            let started = interrupt::starting(py, starts).0;
            started.unwrap_or_else(|| (None, Err(stopped())))
        }
        Err(raised) => (None, Err(raised)),
    };
    let (mut shared, value) = match (started, gave) {
        (Some(shared), Ok(value)) => (shared, value),
        (started, gave) => {
            if let Some(shared) = started {
                drop(limit::exiting(|| shared.stop(py, &undoing)));
            }
            finish(&worker);
            let (words, rows) = gave.err().unwrap_or_default();
            answer(&worker, &mut frames, Said::Raised(words, rows));
            exit(0)
        }
    };
    answer(&worker, &mut frames, Said::Started(value));
    loop {
        // A server can run in a thread of this process, and needs the GIL meanwhile.
        let asked = py.detach(|| Message::read(&mut asks));
        let said = match asked {
            Ok(Some(Ok(Message::First(was)))) => {
                limit::start(py, Timed::Stock, start.limit);
                let first = || shared.first(py, was.as_ref(), &undoing);
                let first = interrupt::starting(py, first).0;
                match first.unwrap_or_else(|| Err(stopped())) {
                    Ok((print, differs)) => Said::First(print, differs),
                    Err((words, rows)) => Said::Raised(words, rows),
                }
            }
            Ok(Some(Ok(Message::Compare))) => {
                limit::start(py, Timed::Stock, start.limit);
                let compared = interrupt::starting(py, || shared.compare(py, &undoing)).0;
                match compared.unwrap_or_else(|| Compared::Raised(stopped())) {
                    Compared::Same => Said::Same,
                    Compared::Differs(first, now) => Said::Differs(first, now),
                    Compared::Raised((words, rows)) => Said::Raised(words, rows),
                }
            }
            _ => break,
        };
        answer(&worker, &mut frames, said);
    }
    limit::start(py, Timed::Stock, start.limit);
    // The time limit stops this, and no interrupt does.
    let raised = limit::exiting(|| shared.stop(py, &undoing));
    let left = finish(&worker);
    answer(&worker, &mut frames, Said::Stopped { raised, left });
    exit(0)
}

/// Ends the limit of the call, and sends what it gave.
fn answer(worker: &Worker<'_>, frames: &mut File, said: Said) {
    limit::end();
    flush(worker.py);
    drop(Message::Said(said).write(frames));
}

/// Runs each `atexit` function, and ends each process that the stock left alive. Gives the
/// name of each.
fn finish(worker: &Worker<'_>) -> Vec<String> {
    limit::exiting(|| call_atexit(worker.py, "_run_exitfuncs"));
    let left = watch::end_children(worker.py);
    left.into_iter().map(|left| left.name).collect()
}

/// The class of the stock, which this process imports again. A class of the test module
/// comes from a load of that module, since no import rewrites its tests.
fn class<'py>(worker: &mut Worker<'py>, start: &Start<'_>) -> Result<Bound<'py, PyAny>, Raised> {
    let (py, folders, module, want) = (worker.py, worker.folders, start.module, start.want);
    let of_error = |error: Error| {
        let rows = error.frame().map(str::to_owned);
        (format!("the import of {} {error}", want.module), rows)
    };
    let raised = |err: PyErr| {
        let told = purba_kit::told(&err);
        let rows = purba_kit::under(&told.notes, whence::of(py, folders, &err, None));
        let words = format!(
            "{} did not start, since the import of {} raised {}",
            want.name, want.module, told.text
        );
        (words, rows)
    };
    let set_path = || -> PyResult<()> { py.import("sys")?.setattr("path", start.path.to_vec()) };
    set_path().map_err(raised)?;
    let own = module.path.at(&folders.root).canonicalize().ok();
    let held = if own.is_some() && own == want.file {
        worker.load(module, || ()).map_err(of_error)?;
        let loaded = worker.module().map_err(of_error)?;
        loaded.module().clone()
    } else {
        worker.seed_load(module).map_err(of_error)?;
        let import = || purba_kit::tester(py, || PyModule::import(py, want.module.as_str()));
        interrupt::calling(py, import).0.map_err(raised)?
    };
    want.name
        .split('.')
        .try_fold(held.into_any(), |held, part| held.getattr(part))
        .map_err(raised)
}

/// How this process runs the code of the stock.
fn undoing<'py>(worker: &Worker<'py>) -> Undoing<'py> {
    let (py, folders) = (worker.py, worker.folders);
    Undoing {
        sync: None,
        runs: Box::new(|function, args, kwargs| {
            purba_kit::tester(function.py(), || function.call(args, kwargs))
        }),
        shown: Box::new(move |file: &str| whence::from_root(folders, file)),
        frame: Box::new(move |err: &PyErr| whence::of(py, folders, err, None)),
        kept: Box::new(interrupt::kept_now),
        calls: Box::new(|_, _| Ok(())),
        holds: Box::new(|_| ()),
        shares: Box::new(|_| Ok(Values::new())),
    }
}
