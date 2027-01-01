//! The objects of each hook, which record what each case did.

use purba_errors::Shown;
use purba_kit::{
    Approx, DebuggerOff, Next, article, awaits, holds_approx, is_awaitable, own, plain,
};
use pyo3::exceptions::{PyAssertionError, PyAttributeError, PyIndexError};
use pyo3::types::{
    PyAnyMethods, PyBool, PyBytes, PyFloat, PyInt, PyString, PyTuple, PyTupleMethods,
};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, pyclass, pymethods};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::frame::{
    frame, in_cleanup, in_the_act, place, raised_in_the_act, ran_in_the_act, reach,
};
use crate::judge::{class_of, judge};
use crate::readers::{Alone, Ends, Readers, Reads, Replaced, Stop, Verdict};
use crate::rewrite::{Body, Expectation, Mark};
use crate::{MISSED, RAN, READ};

/// The panic of the fault `assert`, in a build with the feature `fault`.
fn fault() {
    crate::fault("assert");
}

/// Whether `value` is an iterator that one reading empties: its type has
/// `__next__`, `iter(value)` is `value`, and it is no `file`, an `io.IOBase`.
///
/// # Errors
///
/// A signal handler raised, or Python raised as it looked up `__next__` or the
/// class of `value`. An `Exception` of `iter(value)` is no error, since such a
/// value gives no iterator.
fn is_iterator(value: &Bound<'_, PyAny>, file: &Bound<'_, PyAny>) -> PyResult<bool> {
    let py = value.py();
    // `hasattr` also drops an `AttributeError` of a signal handler.
    match own(py, value.get_type().getattr("__next__"))? {
        Err(err) if err.is_instance_of::<PyAttributeError>(py) => return Ok(false),
        looked => drop(looked?),
    }
    if value.is_instance(file)? {
        return Ok(false);
    }
    Ok(own(py, value.try_iter())?.is_ok_and(|iterator| iterator.as_any().is(value)))
}

/// Whether no act can change `value`: a str, bytes, an int, a float, a bool or
/// `None`, an `approx`, which holds one number, or a tuple whose items are such
/// values, at any depth. A subclass of these counts too.
fn fixed(value: &Bound<'_, PyAny>) -> bool {
    value.is_none()
        || value.is_instance_of::<PyString>()
        || value.is_instance_of::<PyBytes>()
        || value.is_instance_of::<PyInt>()
        || value.is_instance_of::<PyFloat>()
        || value.is_instance_of::<Approx>()
        || value
            .cast::<PyTuple>()
            .is_ok_and(|tuple| tuple.iter().all(|item| fixed(&item)))
}

/// The index of the last marked assert of one loaded module that did not hold,
/// or else of the last one that ran, beside whether it held. It also holds the
/// hook of the expectations, which holds each marked assert and the file of the
/// module, and says whether a case runs before its first expectation or inside
/// a reading.
#[pyclass(frozen)]
pub struct Ran {
    pub read: Py<Read>,
    pub kept: Mutex<Option<(usize, bool)>>,
}

#[pymethods]
impl Ran {
    /// Tests `value` once, and records `index` and whether `value` held, unless
    /// `value` held and an assert that did not hold is on record. Gives back
    /// whether `value` held, so that the assert tests a `bool`.
    ///
    /// While a case runs before its first expectation, it also records the
    /// assert as a fault of the form, unless it runs in the cleanup of a
    /// `with`. Inside a reading, it records the assert as a fault of the form,
    /// but a reader ends there. A replay records it only in the reading of its
    /// own expectation.
    ///
    /// # Errors
    ///
    /// `IndexError` when no assert has `index`, or the error that testing
    /// `value` raised. Either records no index.
    ///
    /// # Panics
    ///
    /// In a build with the feature `fault`, when `PURBA_FAULT` is `assert`.
    fn __call__(&self, index: usize, value: &Bound<'_, PyAny>) -> PyResult<bool> {
        fault();
        let read = self.read.get();
        let Some(mark) = read.marks.get(index) else {
            return Err(PyIndexError::new_err(format!(
                "{RAN}({index}): the module has {} marked asserts",
                read.marks.len()
            )));
        };
        let py = value.py();
        let line = mark.line;
        if read.inside_a_reading() {
            if let Some(ends) = read.reader() {
                ends.end(Verdict::Refused);
            }
            if read.answers_for_the_reading() {
                read.fault(
                    "assert-in-reading",
                    format!(
                        "{} asserts inside a reading, and only an expectation asserts",
                        place(py, line, read.file.bind(py))?
                    ),
                );
            }
        } else if read.before_the_first_expectation() && !in_cleanup(py)? {
            read.fault(
                "assert-before-expectation",
                in_the_act(py, line, read.file.bind(py))?,
            );
        }
        let held = value.is_truthy()?;
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if !held || !matches!(*kept, Some((_, false))) {
            *kept = Some((index, held));
        }
        drop(kept);
        Ok(held)
    }

    /// Gives back `manager`, an item of the `with` at `line` outside the
    /// statements of a test. When its type is a raises or a warns, and a frame
    /// of the test calls the `with`, it records the piece as a fault of the
    /// form inside a reading, and before the first expectation outside the
    /// cleanup of a `with`. It ends no reading.
    ///
    /// # Errors
    ///
    /// The error that reading the frames raised.
    fn enters<'py>(&self, line: usize, manager: Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
        let py = manager.py();
        let Some(piece) = purba_kit::piece(&manager.get_type()) else {
            return Ok(manager);
        };
        let read = self.read.get();
        let (check, inside) = if read.inside_a_reading() {
            ("piece-in-reading", " inside a reading")
        } else if read.before_the_first_expectation() && !in_cleanup(py)? {
            ("piece-in-helper", "")
        } else {
            return Ok(manager);
        };
        if let Some((reaches, name)) = reach(py, read.file.bind(py))? {
            read.fault(
                check,
                format!(
                    "line {reaches} reaches the {piece} at line {line} of {name}{inside}, \
                     and a raises or a warns sits in the test's body"
                ),
            );
        }
        Ok(manager)
    }
}

impl Ran {
    pub fn take(&self) -> Option<(usize, bool)> {
        self.kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }
}

/// What the expectations of one case gave.
///
/// The verdict of each that the case read in order, with `false` for each whose
/// raise a `with` swallowed, or the raise of a cleanup in its place, what each that
/// did not hold shows, the verdict of each that a reader read alone, why no later
/// reader was forked when the fork failed or a wait of the test took a reader, and
/// each later expectation that a replay must read alone, since a thread was alive at
/// the first expectation or Python could not list the threads, or the case's process
/// held a file descriptor that it opened or a shared mapping that it made.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Readings {
    pub in_order: Vec<(usize, bool)>,
    pub shown: Vec<(usize, Shown)>,
    pub alone: Vec<(usize, Verdict)>,
    pub refused: Option<String>,
    pub replay: Vec<usize>,
}

#[derive(Default)]
pub struct State {
    pub readers: Option<&'static dyn Readers>,
    pub ends: Option<&'static dyn Ends>,
    pub reader: Option<usize>,
    /// What this process reads, when it is a replay.
    pub replay: Option<Reads>,
    pub started: bool,
    pub reading: bool,
    /// The expectation that this process began to read, and has no verdict of.
    pub open: Option<usize>,
    pub unread: Vec<Unread>,
    pub readings: Readings,
    pub form: Vec<(&'static str, String)>,
    pub raised: Vec<(Py<PyAny>, String)>,
    pub cleanups: Vec<Cleanup>,
    pub swallowed: Vec<Swallowed>,
    pub missed: Vec<String>,
    pub pieces: Vec<(&'static str, usize)>,
    pub in_pieces: usize,
    pub act: Option<usize>,
    pub ended: Option<Py<PyAny>>,
}

/// An expectation whose raise a `with` swallowed, or the raise of a cleanup in its
/// place.
pub struct Unread {
    /// The index of the expectation.
    pub index: usize,
    /// The line of that `with`.
    pub with: usize,
    /// The raise of the expectation.
    pub raise: PyErr,
    /// Each raise of a cleanup that took the place of `raise`, in the order they
    /// raised, beside the text that names its `with`.
    pub cleanups: Vec<(PyErr, String)>,
}

/// How the body of a `with` was left: by `raise`, or with no raise. With no raise,
/// `raise` is the raise of the cleanup itself.
pub struct Left {
    raise: PyErr,
    /// What [`Unread::cleanups`] holds.
    cleanups: Vec<(PyErr, String)>,
    /// The last line that the body reached. A line that a `finally` or an `except`
    /// ran after the raise does not count.
    reached: usize,
    /// The words of the assert in the act that the raise ended.
    act: Option<String>,
}

/// The raise of the cleanup of a `with`, and how the body of that `with` was left.
/// The traceback of the raise names a line of the header.
pub struct Cleanup {
    raise: Py<PyAny>,
    header: Range<usize>,
    left: Left,
}

/// A `with` that swallowed a raise, and the lines that the raise skipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Swallowed {
    /// The line of the `with`.
    pub with: usize,
    /// The first line of its body after the last one that the body reached.
    pub skipped: usize,
    /// The last line of its body.
    pub last: usize,
    /// Whether a piece of the kit swallowed it, whose verdict wins over the
    /// lines that the raise skipped.
    pub piece: bool,
}

/// The hook of the expectations of one loaded module. It holds each
/// expectation, and the body of each `with` of a test, under the line of the
/// `with`. It also holds each marked assert, and the file of the module.
#[pyclass(frozen)]
pub struct Read {
    pub expectations: Vec<Expectation>,
    pub bodies: HashMap<usize, Body>,
    pub missed: Vec<String>,
    pub marks: Vec<Mark>,
    pub file: Py<PyAny>,
    pub state: Mutex<State>,
}

impl Read {
    pub fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn known(&self, index: usize) -> PyResult<&Expectation> {
        self.expectations.get(index).ok_or_else(|| {
            PyIndexError::new_err(format!(
                "{READ}({index}): the module has {} expectations",
                self.expectations.len()
            ))
        })
    }

    /// Says that the step of the test at `line` ended, and records the first change
    /// of the warning filters that the process then refuses as the fault of the form.
    ///
    /// # Errors
    ///
    /// A signal handler raised in it, or Python could not compare the warning
    /// filters. The raise belongs to the test.
    fn passed(&self, py: Python<'_>, line: usize) -> PyResult<()> {
        let ends = self.state().ends;
        let _off = DebuggerOff::new(py);
        if let Some(words) = ends.map_or(Ok(None), |ends| ends.passed(py, line))? {
            self.fault("hook-replaced", words);
        }
        Ok(())
    }

    /// Whether a case runs, and has not reached its first expectation.
    fn before_the_first_expectation(&self) -> bool {
        let state = self.state();
        state.ends.is_some() && !state.started
    }

    /// Whether a case runs inside a reading.
    fn inside_a_reading(&self) -> bool {
        let state = self.state();
        state.ends.is_some() && state.reading
    }

    /// How this process ends at its expectation, when it is a reader. A replay runs on.
    fn reader(&self) -> Option<&'static dyn Ends> {
        let state = self.state();
        state
            .reader
            .and(state.ends)
            .filter(|_| state.replay.is_none())
    }

    /// Whether what the open reading meets counts here. In a replay, only its own
    /// reading counts, and not one before it.
    fn answers_for_the_reading(&self) -> bool {
        let state = self.state();
        state.replay.is_none() || state.reader == state.open
    }

    /// Closes the reading of the expectation at `index`, whose call handed
    /// values that do not match its check. A reader ends, as one that raised. Any
    /// other process panics, since the rewrite writes no such call.
    fn mismatched(&self, index: usize) -> ! {
        self.state().reading = false;
        if let Some(ends) = self.reader() {
            ends.end(Verdict::Raises);
        }
        panic!("{READ}({index}): the values do not match the check of the expectation");
    }

    /// Records the expectation that `raise` ended before its verdict, when it sits
    /// in the `with` at `line`, which swallowed `raise`, or the last of `cleanups` in
    /// its place.
    fn unread(&self, line: usize, raise: PyErr, cleanups: Vec<(PyErr, String)>) {
        let mut state = self.state();
        if let Some(index) = state.open
            && let Some(expectation) = self.expectations.get(index)
            && let Some(body) = self.bodies.get(&line)
            && (line..=body.last).contains(&expectation.line)
        {
            state.open = None;
            state.readings.in_order.push((index, false));
            state.unread.push(Unread {
                index,
                with: line,
                raise,
                cleanups,
            });
        }
    }

    /// Records `text` as a fault of the form, by the name of its `check`, unless
    /// a fault of that check is on record.
    fn fault(&self, check: &'static str, text: String) {
        let mut state = self.state();
        if !state.form.iter().any(|(named, _)| *named == check) {
            state.form.push((check, text));
        }
    }

    /// Records a fault of the form when a name that the expectation at `index`
    /// reads holds an iterator in the frame of the test, while a case runs. A
    /// parameter of the test is no such name. The fault names the first one.
    ///
    /// # Errors
    ///
    /// The error of reading the frame of the test, or of [`is_iterator`].
    fn iterators(&self, py: Python<'_>, index: usize) -> PyResult<()> {
        let (names, line) = match self.expectations.get(index) {
            Some(expectation) if !expectation.names.is_empty() && self.state().ends.is_some() => {
                (&expectation.names, expectation.line)
            }
            _ => return Ok(()),
        };
        let locals = frame(py)?.getattr("f_locals")?;
        let file = py.import("io")?.getattr("IOBase")?;
        for name in names {
            let Ok(value) = locals.get_item(name.as_str()) else {
                continue;
            };
            if !is_iterator(&value, &file)? {
                continue;
            }
            self.fault(
                "iterator-read",
                format!(
                    "line {line} reads {name}, an iterator that one reading empties; \
                     make it a list in the act"
                ),
            );
            break;
        }
        Ok(())
    }

    /// Records a fault of the form when the expectation at `index` reads only
    /// inputs that no act can change, while a case runs: each input holds such
    /// a value in the frame of the test, and each other name that it reads
    /// gives purba's `approx`, or is a builtin other than `open`, which neither
    /// the test nor its module binds. The fault names the first input, and the
    /// class of its value, which for an `approx` is the class of its number.
    ///
    /// # Errors
    ///
    /// The error of reading the frame of the test.
    fn immutables(&self, py: Python<'_>, index: usize) -> PyResult<()> {
        let Some(expectation) = self
            .expectations
            .get(index)
            .filter(|expectation| !expectation.inputs.is_empty() && self.state().ends.is_some())
        else {
            return Ok(());
        };
        let innermost = frame(py)?;
        let locals = innermost.getattr("f_locals")?;
        let globals = innermost.getattr("f_globals")?;
        let builtins = py.import("builtins")?;
        for name in &expectation.names {
            let name = name.as_str();
            if locals
                .get_item(name)
                .or_else(|_| globals.get_item(name))
                .is_ok_and(|held| holds_approx(&held))
            {
                continue;
            }
            if name == "open"
                || !builtins.hasattr(name)?
                || locals.contains(name)?
                || globals.contains(name)?
            {
                return Ok(());
            }
        }
        let mut first = None;
        for input in &expectation.inputs {
            match locals.get_item(input.as_str()) {
                Ok(value) if fixed(&value) => {
                    first.get_or_insert_with(|| {
                        let class = value.cast::<Approx>().map_or_else(
                            |_| class_of(&value),
                            |approx| class_of(approx.get().number(py)),
                        );
                        (input, class)
                    });
                }
                _ => return Ok(()),
            }
        }
        if let Some((input, class)) = first {
            self.fault(
                "immutable-input",
                format!(
                    "line {} reads {input}, {} that no act can change; read what the act made",
                    expectation.line,
                    article(&class)
                ),
            );
        }
        Ok(())
    }

    /// Gives whether this process reads the expectation at `index`. The first
    /// call of a case asks its process once to read each later expectation of
    /// its test alone, and records what the process gives. A reader reads only
    /// its own expectation, and so does a replay, unless it reads each one
    /// before its own too.
    ///
    /// # Errors
    ///
    /// `IndexError` when no expectation has `index`, or the error of
    /// [`Readers::alone`].
    fn forks(&self, py: Python<'_>, index: usize) -> PyResult<bool> {
        let test = self.known(index)?.test.clone();
        let mut state = self.state();
        if let Some(reader) = state.reader {
            let before = state.replay == Some(Reads::InOrder) && index < reader;
            return Ok(index == reader || before);
        }
        if state.started {
            return Ok(true);
        }
        state.started = true;
        let Some(readers) = state.readers else {
            return Ok(true);
        };
        // A child of the fork inherits each lock, so none is held across it.
        drop(state);
        let later = index + 1..test.end;
        // The case can catch a raise here, and no later call asks again. A replay
        // then reads each later expectation.
        let alone = match readers.alone(py, later.clone()) {
            Ok(alone) => alone,
            Err(err) => {
                self.state().readings.replay = later.collect();
                return Err(err);
            }
        };
        match alone {
            Alone::Reader(reader) => {
                self.state().reader = Some(reader);
                return Ok(false);
            }
            Alone::Replay => self.state().readings.replay = later.collect(),
            Alone::Read(alone, stop) => {
                let refused = match stop {
                    None => None,
                    Some(Stop::Refused(words)) => Some(words),
                    Some(Stop::Reaped(reader)) => {
                        let expectation = &self.known(reader)?.text;
                        Some(format!(
                            "[reaped] a wait in the test or its module took the process that \
                             purba forked to read {expectation} alone; leave purba's children \
                             unwaited"
                        ))
                    }
                };
                let mut state = self.state();
                state.readings.alone = alone;
                state.readings.refused = refused;
            }
        }
        Ok(true)
    }
}

#[pymethods]
impl Read {
    /// Whether this process reads the expectation at `index`. When it does, a
    /// reading opens. An assert inside a piece runs in each process, and opens
    /// no reading.
    ///
    /// # Errors
    ///
    /// `IndexError` when no expectation has `index`, or the error of
    /// [`Readers::alone`], of the read of a value that the expectation names, or of
    /// [`Ends::before`].
    fn reads(&self, py: Python<'_>, index: usize) -> PyResult<bool> {
        let (in_a_piece, first) = {
            let state = self.state();
            (state.ends.is_some() && state.in_pieces > 0, !state.started)
        };
        // The statement of a piece is the act's last, so an assert there runs in
        // each process, and the expectation after the piece is the first.
        if in_a_piece {
            if first {
                let line = self.known(index)?.line;
                self.fault("assert-before-expectation", ran_in_the_act(line, None));
            }
            self.state().act = Some(index);
            return Ok(true);
        }
        let _off = DebuggerOff::new(py);
        self.state().open = Some(index);
        let reads = self.forks(py, index)?;
        if reads {
            self.iterators(py, index)?;
            self.immutables(py, index)?;
        }
        if self.state().reader.is_some() {
            purba_kit::no_debugger(py);
        }
        let ends = self.state().ends;
        if let Some(ends) = ends.filter(|_| reads) {
            ends.before(py, &self.known(index)?.text)?;
        }
        self.state().reading = reads;
        Ok(reads)
    }

    /// Records whether `value` held as the reading of the expectation at
    /// `index`, and closes the reading. A reader ends at its own expectation,
    /// with its verdict, unless the assert is inside a piece.
    /// With one more value in `rest`, the expectation compares `value` and that
    /// value by its own operator, and when they do not hold, it records what it
    /// shows. A side can be `None`, so the right side comes in `rest`, where it
    /// cannot read as a missing argument.
    ///
    /// # Errors
    ///
    /// `IndexError` when no expectation has `index`, the error that the check of
    /// `value` raised, or the error of [`Ends::after`].
    ///
    /// # Panics
    ///
    /// It panics when the values do not match the check of the expectation. A
    /// reader ends instead, as one that raised. It also panics in a
    /// build with the feature `fault`, when `PURBA_FAULT` is `assert`.
    #[pyo3(signature = (index, value, *rest))]
    fn __call__(
        &self,
        index: usize,
        value: &Bound<'_, PyAny>,
        rest: &Bound<'_, PyTuple>,
    ) -> PyResult<()> {
        let check = self.known(index)?.check.as_ref();
        let other = match rest.len() {
            0 => None,
            1 => Some(rest.get_item(0)?),
            _ => self.mismatched(index),
        };
        let judged = judge(check, value, other.as_ref());
        if let Ok(Some(judged)) = &judged
            && let Some(words) = judged.no_item()
        {
            self.fault("no-item", words.to_owned());
        }
        let (ends, ends_here) = {
            let mut state = self.state();
            state.reading = false;
            let act = state.act.take() == Some(index);
            let ends_here = state.reader == Some(index) && state.replay.is_none();
            (state.ends.filter(|_| !act), ends_here)
        };
        if let Some(ends) = ends
            && let Ok(Some(_)) = &judged
        {
            let _off = DebuggerOff::new(value.py());
            ends.after(value.py(), &self.known(index)?.text)?;
        }
        if let Some(ends) = ends.filter(|_| ends_here) {
            ends.end(match &judged {
                Ok(Some(judged)) if judged.held => Verdict::Holds,
                Ok(Some(_)) => Verdict::Fails,
                Ok(None) | Err(_) => Verdict::Raises,
            });
        }
        fault();
        let Some(judged) = judged? else {
            self.mismatched(index)
        };
        // The case can catch a raise of the words, and the verdict stands.
        {
            let mut state = self.state();
            state.open = None;
            state.readings.in_order.push((index, judged.held));
        }
        if !judged.held
            && let Some(shown) = judged.shown()?
        {
            self.state().readings.shown.push((index, shown));
        }
        self.passed(value.py(), self.known(index)?.line)
    }

    /// What an async test awaits before its reading and after it: the work of purba that
    /// [`Ends::awaits`] gives, during which no reading is open. It gives `True`.
    ///
    /// # Errors
    ///
    /// The error of [`Ends::awaits`].
    fn around(slf: &Bound<'_, Self>) -> PyResult<Py<PyAny>> {
        let py = slf.py();
        let yes = |py: Python<'_>| PyBool::new(py, true).to_owned().into_any().unbind();
        let ends = slf.get().state().ends;
        let reading = std::mem::replace(&mut slf.get().state().reading, false);
        let work = ends.map_or(Ok(None), |ends| ends.awaits(py));
        let Ok(Some(work)) = work else {
            slf.get().state().reading = reading;
            return work.and_then(|_| awaits(py, Next::Gives(yes(py))).map(Bound::unbind));
        };
        let read = slf.clone().unbind();
        let then = Box::new(move |py: Python<'_>, gave: PyResult<Py<PyAny>>| {
            read.get().state().reading = reading;
            gave?;
            Ok(Next::Gives(yes(py)))
        });
        awaits(py, Next::Awaits(work.unbind(), then)).map(Bound::unbind)
    }

    /// Records the `try` at `index` as missed: its one statement did not raise.
    ///
    /// # Errors
    ///
    /// `IndexError` when no `try` of one path has `index`.
    fn missed(&self, index: usize) -> PyResult<()> {
        let words = self.missed.get(index).ok_or_else(|| {
            PyIndexError::new_err(format!(
                "{MISSED}({index}): the module has {} tries of one path",
                self.missed.len()
            ))
        })?;
        self.state().missed.push(words.clone());
        Ok(())
    }

    /// Runs after each statement of a test before its first expectation, at
    /// `line`.
    ///
    /// # Errors
    ///
    /// The error of [`Self::passed`].
    fn step(&self, py: Python<'_>, line: usize) -> PyResult<()> {
        self.after_a_piece(line);
        self.kept(py, line);
        self.passed(py, line)
    }

    /// Records what the case replaced before its first expectation as the fault
    /// of the form, at `line`, and the process puts back a hook that it replaced.
    fn kept(&self, py: Python<'_>, line: usize) {
        let readers = {
            let state = self.state();
            if state.started {
                return;
            }
            state.readers
        };
        let _off = DebuggerOff::new(py);
        if let Some(replaced) = readers.and_then(|readers| readers.replaced(py)) {
            self.fault(
                "hook-replaced",
                format!(
                    "line {line} replaced {}, and {}",
                    replaced.what(),
                    Replaced::RULE
                ),
            );
        }
    }

    /// Records a fault of the form when the statement at `line` runs after a
    /// piece held, before the first expectation, since a piece ends the act.
    fn after_a_piece(&self, line: usize) {
        let first = {
            let state = self.state();
            if state.started {
                return;
            }
            state.pieces.first().copied()
        };
        if let Some((piece, at)) = first {
            self.fault(
                "act-after-piece",
                format!(
                    "line {line} ran after the {piece} at line {at}, \
                     and a raises or a warns ends the act"
                ),
            );
        }
    }

    /// Wraps `manager`, an item of the `with` at `line`, or of the `async with` there when
    /// `is_async` says so, so that the case sees its entry and its cleanup. A `manager`
    /// whose type gives no method for one of the two stays as it is, so that Python runs
    /// it, or refuses it in its own words.
    ///
    /// # Errors
    ///
    /// A raise that belongs to the test, as [`own`] says, as Python looked up
    /// either name.
    #[pyo3(signature = (line, manager, is_async = false))]
    fn wrap(
        slf: &Bound<'_, Self>,
        line: usize,
        manager: Bound<'_, PyAny>,
        is_async: bool,
    ) -> PyResult<Py<PyAny>> {
        let py = slf.py();
        let kind = manager.get_type();
        let named = |name: &str| own(py, kind.getattr(name));
        let (enter, exit) = if is_async {
            ("__aenter__", "__aexit__")
        } else {
            ("__enter__", "__exit__")
        };
        let (Ok(enter), Ok(exit)) = (named(enter)?, named(exit)?) else {
            return Ok(manager.unbind());
        };
        let with = With {
            manager: manager.unbind(),
            enter: enter.unbind(),
            exit: exit.unbind(),
            line,
            piece: purba_kit::piece(&kind),
            read: slf.clone().unbind(),
        };
        if is_async {
            let with = AsyncWith {
                with: Bound::new(py, with)?.unbind(),
            };
            return Ok(Bound::new(py, with)?.into_any().unbind());
        }
        Ok(Bound::new(py, with)?.into_any().unbind())
    }
}

/// The text that names the `with` at `line`, whose `what` raised. Execution adds the
/// text of the raise.
fn raised_by(what: &str, line: usize) -> String {
    format!("the {what} of the with at line {line} raised")
}

/// An item of a `with` of a test, which enters and leaves its manager. It keeps
/// a raise of the entry or of the cleanup, with the line of the `with`, and a
/// raise that the cleanup swallowed. Beside a raise of the cleanup, it keeps how
/// the body was left. Of a piece of the kit, it keeps the words of its
/// `AssertionError` as a line that missed, and the piece when it held.
#[pyclass(frozen)]
pub struct With {
    manager: Py<PyAny>,
    enter: Py<PyAny>,
    exit: Py<PyAny>,
    line: usize,
    piece: Option<&'static str>,
    read: Py<Read>,
}

impl With {
    /// Keeps `err`, which the `what` of the `with` raised, and gives it back.
    fn keep(&self, py: Python<'_>, err: PyErr, what: &str) -> PyErr {
        let text = raised_by(what, self.line);
        let value = err.value(py).clone().into_any().unbind();
        self.read.get().state().raised.push((value, text));
        err
    }

    /// How `value`, with `traceback`, left the body of this `with`. The raise of a
    /// cleanup in the body stands for the raise that left the body of that cleanup's
    /// `with`.
    ///
    /// # Errors
    ///
    /// The error of reading `traceback`.
    fn left(&self, value: &Bound<'_, PyAny>, traceback: &Bound<'_, PyAny>) -> PyResult<Left> {
        let py = value.py();
        let read = self.read.get();
        let act = if read.before_the_first_expectation() {
            raised_in_the_act(traceback, &read.marks, read.file.bind(py))?
        } else {
            None
        };
        let raised = traceback.getattr("tb_lineno")?.extract()?;
        let replaced = read
            .state()
            .cleanups
            .iter()
            .rev()
            .find(|cleanup| cleanup.header.contains(&raised) && cleanup.raise.bind(py).is(value))
            .map(|Cleanup { left, .. }| Left {
                raise: left.raise.clone_ref(py),
                cleanups: left
                    .cleanups
                    .iter()
                    .map(|(err, text)| (err.clone_ref(py), text.clone()))
                    .collect(),
                reached: left.reached,
                act: left.act.clone(),
            });
        Ok(match replaced {
            Some(left) => Left {
                act: left.act.or(act),
                ..left
            },
            None => Left {
                raise: PyErr::from_value(value.clone()),
                cleanups: Vec::new(),
                reached: raised,
                act,
            },
        })
    }

    /// Keeps how the body of this `with` was left, as its cleanup raised `err`.
    ///
    /// # Errors
    ///
    /// The error of [`Self::left`].
    fn cleanup_raised(
        &self,
        py: Python<'_>,
        err: &PyErr,
        value: &Bound<'_, PyAny>,
        traceback: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let read = self.read.get();
        let Some(body) = read.bodies.get(&self.line) else {
            return Ok(());
        };
        let left = if traceback.is_none() {
            Left {
                raise: err.clone_ref(py),
                cleanups: Vec::new(),
                reached: body.last,
                act: None,
            }
        } else {
            let mut left = self.left(value, traceback)?;
            // A cleanup that raised the same exception again took no place.
            if !err.value(py).is(value) {
                let text = raised_by("cleanup", self.line);
                left.cleanups.push((err.clone_ref(py), text));
            }
            left
        };
        let first = body.starts.first().copied().unwrap_or_default();
        read.state().cleanups.push(Cleanup {
            raise: err.value(py).clone().into_any().unbind(),
            header: self.line..first.max(self.line + 1),
            left,
        });
        Ok(())
    }
}

#[pymethods]
impl With {
    fn __enter__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        self.read.get().after_a_piece(self.line);
        let entered = self
            .enter
            .call1(py, (&self.manager,))
            .map_err(|err| self.keep(py, err, "entry"))?;
        if let Err(err) = self.read.get().passed(py, self.line) {
            // Python cleans up no `with` whose entry raises, and the manager entered.
            let value = err.value(py);
            self.exit
                .call1(
                    py,
                    (&self.manager, value.get_type(), value, err.traceback(py)),
                )
                .map_err(|err| self.keep(py, err, "cleanup"))?;
            return Err(err);
        }
        if self.piece.is_some() {
            self.read.get().state().in_pieces += 1;
        }
        Ok(entered)
    }

    fn __exit__(
        &self,
        py: Python<'_>,
        kind: &Bound<'_, PyAny>,
        value: &Bound<'_, PyAny>,
        traceback: &Bound<'_, PyAny>,
    ) -> PyResult<Py<PyAny>> {
        let read = self.read.get();
        // A reading that raised ends here, inside the `with` that holds it.
        read.state().reading = false;
        let mut kept = Ok(());
        if self.piece.is_some() {
            {
                let mut state = read.state();
                state.in_pieces = state.in_pieces.saturating_sub(1);
            }
            // No step follows a statement that raises, or an assert, inside a
            // piece, and its cleanup puts back the filters that it set.
            read.kept(py, self.line);
            kept = read.passed(py, self.line);
        }
        let left = self.exit.call1(py, (&self.manager, kind, value, traceback));
        // The cleanup ran, so a raise of a signal handler can now end the case.
        kept?;
        self.cleaned(left, value, traceback)
    }
}

impl With {
    /// Keeps what the cleanup of this `with` gave or raised, `left`, after `value`, with
    /// `traceback`, left its body. Gives what `__exit__` gives.
    ///
    /// # Errors
    ///
    /// The raise of the cleanup, or the error of [`Self::left`].
    fn cleaned(
        &self,
        left: PyResult<Py<PyAny>>,
        value: &Bound<'_, PyAny>,
        traceback: &Bound<'_, PyAny>,
    ) -> PyResult<Py<PyAny>> {
        let py = value.py();
        let read = self.read.get();
        if let Err(err) = &left {
            self.cleanup_raised(py, err, value, traceback)?;
        }
        let result = match left {
            // A piece that fails ends the case, with its words as a line that missed.
            Err(err) if self.piece.is_some() && err.is_instance_of::<PyAssertionError>(py) => {
                let words = plain(&err.value(py).str()?);
                let ended = err.value(py).clone().into_any().unbind();
                {
                    let mut state = read.state();
                    state.missed.push(words);
                    state.ended = Some(ended);
                }
                return Err(err);
            }
            result => result.map_err(|err| self.keep(py, err, "cleanup"))?,
        };
        let swallowed = !value.is_none() && !traceback.is_none() && result.bind(py).is_truthy()?;
        if let Some(piece) = self.piece
            && (value.is_none() || swallowed)
        {
            read.state().pieces.push((piece, self.line));
        }
        if swallowed {
            let left = self.left(value, traceback)?;
            if let Some(words) = left.act {
                read.fault("assert-before-expectation", words);
            }
            read.unread(self.line, left.raise, left.cleanups);
            if let Some(body) = read.bodies.get(&self.line)
                && let Some(&skipped) = body.starts.iter().find(|start| **start > left.reached)
            {
                read.state().swallowed.push(Swallowed {
                    with: self.line,
                    skipped,
                    last: body.last,
                    piece: self.piece.is_some(),
                });
            }
        }
        // No step follows a `with`. A raise that goes on ends the case instead.
        if value.is_none() || swallowed {
            read.passed(py, self.line)?;
        }
        Ok(result)
    }
}

/// An item of an `async with` of a test, which enters and leaves its manager as [`With`]
/// does. No piece of the kit is one.
#[pyclass(frozen)]
pub struct AsyncWith {
    with: Py<With>,
}

#[pymethods]
impl AsyncWith {
    fn __aenter__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let with = self.with.get();
        with.read.get().after_a_piece(with.line);
        let entry = with
            .enter
            .call1(py, (&with.manager,))
            .map_err(|err| with.keep(py, err, "entry"))?;
        if !is_awaitable(entry.bind(py))? {
            // Python refuses it in its own words.
            return Ok(entry);
        }
        let held = self.with.clone_ref(py);
        let entered = move |py: Python<'_>, entered: PyResult<Py<PyAny>>| {
            let with = held.get();
            let entered = entered.map_err(|err| with.keep(py, err, "entry"))?;
            let Err(err) = with.read.get().passed(py, with.line) else {
                return Ok(Next::Gives(entered));
            };
            // Python cleans up no `async with` whose entry raises, and the manager entered.
            let value = err.value(py);
            let cleanup = with
                .exit
                .call1(
                    py,
                    (&with.manager, value.get_type(), value, err.traceback(py)),
                )
                .map_err(|err| with.keep(py, err, "cleanup"))?;
            let held = held.clone_ref(py);
            let cleaned = move |py: Python<'_>, cleaned: PyResult<Py<PyAny>>| {
                cleaned.map_err(|err| held.get().keep(py, err, "cleanup"))?;
                Err(err)
            };
            Ok(Next::Awaits(cleanup, Box::new(cleaned)))
        };
        awaits(py, Next::Awaits(entry, Box::new(entered))).map(Bound::unbind)
    }

    fn __aexit__(
        &self,
        py: Python<'_>,
        kind: &Bound<'_, PyAny>,
        value: &Bound<'_, PyAny>,
        traceback: &Bound<'_, PyAny>,
    ) -> PyResult<Py<PyAny>> {
        let with = self.with.get();
        // A reading that raised ends here, inside the `with` that holds it.
        with.read.get().state().reading = false;
        let cleanup = match with.exit.call1(py, (&with.manager, kind, value, traceback)) {
            Ok(cleanup) if is_awaitable(cleanup.bind(py))? => cleanup,
            // Python refuses it in its own words.
            Ok(cleanup) => return Ok(cleanup),
            Err(err) => return with.cleaned(Err(err), value, traceback),
        };
        let held = self.with.clone_ref(py);
        let (value, traceback) = (value.clone().unbind(), traceback.clone().unbind());
        let cleaned = move |py: Python<'_>, left: PyResult<Py<PyAny>>| {
            held.get()
                .cleaned(left, value.bind(py), traceback.bind(py))
                .map(Next::Gives)
        };
        awaits(py, Next::Awaits(cleanup, Box::new(cleaned))).map(Bound::unbind)
    }
}
