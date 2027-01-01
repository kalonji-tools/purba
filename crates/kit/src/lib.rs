//! The kit: each piece that a test imports from purba, its name, and the
//! object that a test calls.

use pyo3::exceptions::{PySyntaxError, PyTypeError, PyValueError};
use pyo3::types::{
    PyAnyMethods, PyBool, PyBoolMethods, PyDict, PyDictMethods, PyModule, PyModuleMethods,
    PyString, PyTuple, PyType, PyTypeMethods,
};
use pyo3::{
    Bound, Py, PyAny, PyErr, PyResult, PyTypeInfo, Python, intern, pyclass, pyfunction, pymethods,
    wrap_pyfunction,
};

mod approx;
mod debugger;
mod expect;
mod raise;
mod then;

pub use approx::{Approx, holds_approx};
pub use debugger::{
    DebuggerOff, debugged, enters, leaves, no_debugger, prompts, runs_tester, tester,
};
pub use expect::{RAISES, WARNS, filters, owned, piece, set_filters};
pub use raise::{is_cancel, of_a_handler, own, plain, said};
pub use then::{Awaits, Next, Then, awaits, caught, is_awaitable};

/// The name of the module that a test imports the kit from.
pub const MODULE: &str = "purba";

/// Adds each piece of the kit to `module`.
///
/// # Errors
///
/// `module` refused a piece.
pub fn add(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(skip_if, module)?)?;
    module.add_function(wrap_pyfunction!(use_, module)?)?;
    module.add_function(wrap_pyfunction!(case, module)?)?;
    module.add_function(wrap_pyfunction!(expect::raises, module)?)?;
    module.add_function(wrap_pyfunction!(expect::warns, module)?)?;
    module.add_class::<Approx>()?;
    module.add_class::<expect::Caught>()?;
    module.add_class::<Samples>()?;
    module.add_class::<Checkpoints>()?;
    module.add_class::<Shared>()?;
    module.add_class::<Fingerprints>()
}

/// The name of the piece that switches a test off. It sits on the `def`, as
/// `@purba.skip_if(condition, "reason")`.
pub const SKIP_IF: &str = "skip_if";

/// The attribute that `skip_if` sets on a test whose condition holds. It holds
/// the reason.
const SKIPPED: &str = "__purba_skip__";

/// The reason that `skip_if` set on `test` when its condition held. `None`
/// when `test` carries no reason, or carries a value that is no `str`.
#[must_use]
pub fn skipped(test: &Bound<'_, PyAny>) -> Option<String> {
    test.getattr(SKIPPED).ok()?.extract().ok()
}

/// `purba.skip_if(condition, reason)`: the decorator that switches a test off
/// when `condition` holds, and returns the test it takes.
///
/// # Errors
///
/// `TypeError` when `condition` is no `bool` or `reason` is no `str`, and
/// `ValueError` when `reason` holds only white space or nothing.
#[pyfunction]
#[pyo3(signature = (condition, reason, /))]
pub fn skip_if(condition: &Bound<'_, PyAny>, reason: &Bound<'_, PyAny>) -> PyResult<Skip> {
    let holds = condition
        .cast::<PyBool>()
        .map_err(|_| refused(SKIP_IF, "condition", condition, "bool"))?
        .is_true();
    let reason = reason
        .cast::<PyString>()
        .map_err(|_| refused(SKIP_IF, "reason", reason, "str"))?;
    // Python's own white space, which holds more than Rust's `trim`.
    if reason.is_empty()? || reason.call_method0("isspace")?.is_truthy()? {
        return Err(PyValueError::new_err("the reason of skip_if is empty"));
    }
    Ok(Skip {
        reason: holds.then(|| reason.clone().unbind()),
    })
}

/// The `TypeError` of a `value` of `piece` as its `what`, which is no `wanted`.
fn refused(piece: &str, what: &str, value: &Bound<'_, PyAny>, wanted: &str) -> PyErr {
    let name = value
        .get_type()
        .name()
        .map_or_else(|_| "object".to_owned(), |name| plain(&name));
    PyTypeError::new_err(format!(
        "the {what} of {piece} is {}, not a {wanted}",
        article(&name)
    ))
}

/// `name` after its article: `an int`, `a bool`.
#[must_use]
pub fn article(name: &str) -> String {
    let an = name.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']);
    format!("{} {name}", if an { "an" } else { "a" })
}

/// What `skip_if` gives: the reason when its condition held. It holds no state
/// that changes.
#[pyclass(frozen, module = "purba")]
pub struct Skip {
    reason: Option<Py<PyString>>,
}

#[pymethods]
impl Skip {
    /// Sets the reason on `test` when the condition held, and returns `test`.
    /// The top decorator runs last, so its reason wins.
    ///
    /// # Errors
    ///
    /// `test` takes no attribute.
    #[pyo3(signature = (test, /))]
    fn __call__<'py>(&self, test: Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
        if let Some(reason) = &self.reason {
            test.setattr(SKIPPED, reason.bind(test.py()))?;
        }
        Ok(test)
    }
}

/// The name of the piece that makes a case of a test. It sits at the module's
/// level, as `name = purba.case(test, key=value)`.
pub const CASE: &str = "case";

/// `purba.use(fixture, /, *args, **kwargs)`: the object that names `fixture`
/// as the fixture of an input.
///
/// It sits in a typed default, or in a value of a `case(…)` or of another
/// `use(…)`. It calls nothing. It keeps each key with its value, each value by
/// position, which fixtures gives where a suppression lets it, and the file and
/// line of its call.
///
/// # Errors
///
/// Python holds no frame that calls `use`.
#[pyfunction]
#[pyo3(name = "use", signature = (fixture, /, *args, **kwargs))]
pub fn use_(
    fixture: Bound<'_, PyAny>,
    args: &Bound<'_, PyTuple>,
    kwargs: Option<&Bound<'_, PyDict>>,
) -> PyResult<Use> {
    let py = fixture.py();
    let frame = py.import("sys")?.call_method1("_getframe", (0,))?;
    Ok(Use {
        keys: kwargs
            .map(PyDictMethods::copy)
            .transpose()?
            .map(Bound::unbind),
        by_place: args.clone().unbind(),
        file: frame.getattr("f_code")?.getattr("co_filename")?.extract()?,
        line: frame.getattr("f_lineno")?.extract()?,
        fixture: fixture.unbind(),
    })
}

/// What `use` gives: the fixture that it names, each key with its value, each
/// value by position, and where Python called `use`. It holds no state that
/// changes.
#[pyclass(frozen, module = "purba")]
pub struct Use {
    fixture: Py<PyAny>,
    keys: Option<Py<PyDict>>,
    by_place: Py<PyTuple>,
    file: String,
    line: usize,
}

/// What fixtures reads of a `use(…)`.
pub struct Used<'py> {
    /// The fixture that it names.
    pub fixture: Bound<'py, PyAny>,
    /// Each key with its value, or `None` when it has no key.
    pub keys: Option<Bound<'py, PyDict>>,
    /// Each value by position, in order.
    pub by_place: Bound<'py, PyTuple>,
    /// The file of the code that called `use`, as Python names it.
    pub file: String,
    /// The line of the code that called `use`.
    pub line: usize,
}

/// What fixtures reads of `value`, when `use` gave `value`.
#[must_use]
pub fn used<'py>(value: &Bound<'py, PyAny>) -> Option<Used<'py>> {
    let py = value.py();
    let used = value.cast::<Use>().ok()?.get();
    Some(Used {
        fixture: used.fixture.bind(py).clone(),
        keys: used.keys.as_ref().map(|keys| keys.bind(py).clone()),
        by_place: used.by_place.bind(py).clone(),
        file: used.file.clone(),
        line: used.line,
    })
}

/// `purba.case(test, /, *args, **kwargs)`: a case of `test`, which gives the
/// input of each key its value. It runs nothing. It keeps each value by
/// position too, which a case gives where a suppression lets it.
///
/// # Errors
///
/// The copy of the keys raised.
#[pyfunction]
#[pyo3(name = "case", signature = (test, /, *args, **kwargs))]
pub fn case(
    test: Bound<'_, PyAny>,
    args: &Bound<'_, PyTuple>,
    kwargs: Option<&Bound<'_, PyDict>>,
) -> PyResult<Case> {
    let keys = match kwargs {
        Some(keys) => keys.copy()?,
        None => PyDict::new(test.py()),
    };
    Ok(Case {
        test: test.unbind(),
        keys: keys.unbind(),
        by_place: args.clone().unbind(),
    })
}

/// What `case` gives: its test, each key with its value, and each value by
/// position. It holds no state that changes.
#[pyclass(frozen, module = "purba")]
pub struct Case {
    test: Py<PyAny>,
    keys: Py<PyDict>,
    by_place: Py<PyTuple>,
}

/// What fixtures reads of a `case(…)`.
pub struct Cased<'py> {
    /// Its test.
    pub test: Bound<'py, PyAny>,
    /// Each key with its value.
    pub keys: Bound<'py, PyDict>,
    /// Each value by position, in order.
    pub by_place: Bound<'py, PyTuple>,
}

/// What fixtures reads of `value`, when `case` gave `value`.
#[must_use]
pub fn cased<'py>(value: &Bound<'py, PyAny>) -> Option<Cased<'py>> {
    let py = value.py();
    let case = value.cast::<Case>().ok()?.get();
    Some(Cased {
        test: case.test.bind(py).clone(),
        keys: case.keys.bind(py).clone(),
        by_place: case.by_place.bind(py).clone(),
    })
}

/// `purba.Samples`: the base of a stock that gives a new value for each case,
/// through `sample`, and discards it after the case, through `discard`.
#[pyclass(subclass, generic, frozen, module = "purba")]
pub struct Samples;

/// `purba.Checkpoints`: the base of a stock that gives a value through `open`,
/// marks it before the case through `checkpoint`, and restores it to that mark
/// after the case through `restore`.
#[pyclass(subclass, generic, frozen, module = "purba")]
pub struct Checkpoints;

/// `purba.Shared`: the base of a stock that the cases of a run share. purba gives
/// its value through `start`, once for the run, and ends it through `stop`, after the
/// last case.
#[pyclass(subclass, generic, frozen, module = "purba")]
pub struct Shared;

/// `purba.Fingerprints`: the base through which a stock reads what it holds,
/// through `fingerprint`.
#[pyclass(subclass, generic, frozen, module = "purba")]
pub struct Fingerprints;

// A base holds no field, so Python takes a class with two bases. Its `#[new]`
// takes each value, so that the `__init__` of a stock gets its inputs.
macro_rules! base {
    ($base:ident) => {
        #[pymethods]
        impl $base {
            /// Builds a stock of `class`.
            ///
            /// # Errors
            ///
            /// `TypeError` when `class` lacks a method of one of its bases, or a
            /// raise that belongs to the test, as [`own`] says.
            #[new]
            #[classmethod]
            // Fixtures reads the parameters of a stock with no `__init__` of
            // its own from this signature, and the default names `cls` too.
            #[pyo3(signature = (*_args, **_kwargs), text_signature = "(*args, **kwargs)")]
            fn new(
                class: &Bound<'_, PyType>,
                _args: &Bound<'_, PyTuple>,
                _kwargs: Option<&Bound<'_, PyDict>>,
            ) -> PyResult<Self> {
                match lacks(class)? {
                    Some((base, method)) => Err(PyTypeError::new_err(format!(
                        "{} lacks {method} of {base}",
                        qualname(class)
                    ))),
                    None => Ok(Self),
                }
            }
        }
    };
}

base!(Samples);
base!(Checkpoints);
base!(Shared);
base!(Fingerprints);

/// Which of `Samples`, `Checkpoints` and `Shared` a stock subclasses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    Samples,
    Checkpoints,
    Shared,
}

/// The method of `Samples` that gives a new value for each case.
pub const SAMPLE: &str = "sample";

/// The method of `Samples` that discards the value after the case.
pub const DISCARD: &str = "discard";

/// The method of `Checkpoints` that gives the value.
pub const OPEN: &str = "open";

/// The method of `Checkpoints` that marks the value before the case.
pub const CHECKPOINT: &str = "checkpoint";

/// The method of `Checkpoints` that restores the value to its mark after the case.
pub const RESTORE: &str = "restore";

/// The method of `Shared` that gives the value, once for the run.
pub const START: &str = "start";

/// The method of `Shared` that ends what `start` began, after the last case.
pub const STOP: &str = "stop";

/// The method of `Fingerprints` that reads what the stock holds.
pub const FINGERPRINT: &str = "fingerprint";

/// The name of each base, and the name of each method of it, in order.
const METHODS: [(&str, &[&str]); 4] = [
    ("Samples", &[SAMPLE, DISCARD]),
    ("Checkpoints", &[OPEN, CHECKPOINT, RESTORE]),
    ("Shared", &[START, STOP]),
    ("Fingerprints", &[FINGERPRINT]),
];

/// The name of each base that `class` subclasses, and the name of each method
/// of it, in order.
fn methods(class: &Bound<'_, PyType>) -> Vec<(&'static str, &'static str)> {
    let py = class.py();
    [
        Samples::type_object(py),
        Checkpoints::type_object(py),
        Shared::type_object(py),
        Fingerprints::type_object(py),
    ]
    .into_iter()
    .zip(METHODS)
    .filter(|(base, _)| class.is_subclass(base).unwrap_or(false))
    .flat_map(|(_, (name, methods))| methods.iter().map(move |method| (name, *method)))
    .collect()
}

/// Whether `name` is the name of a method of a base.
#[must_use]
pub fn is_method(name: &str) -> bool {
    METHODS.iter().any(|(_, methods)| methods.contains(&name))
}

/// The base and the method of the first method that a stock of `class` lacks,
/// in the order of the bases.
///
/// # Errors
///
/// A raise that belongs to the test, as [`own`] says.
fn lacks(class: &Bound<'_, PyType>) -> PyResult<Option<(&'static str, &'static str)>> {
    for (base, method) in methods(class) {
        if own(class.py(), class.getattr(method))?.is_err() {
            return Ok(Some((base, method)));
        }
    }
    Ok(None)
}

/// What breaks a stock, in the order that [`stock`] checks it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Broken {
    /// It subclasses more than one of `Samples`, `Checkpoints` and `Shared`, which `bases`
    /// names. `drop` names the one of two that it has no method of, when it has a method of
    /// the other.
    Many {
        bases: Vec<&'static str>,
        drop: Option<&'static str>,
    },
    /// It subclasses `Fingerprints`, and none of `Samples`, `Checkpoints` and `Shared`.
    Neither,
    /// It subclasses this base, and no `Fingerprints`.
    Unprinted(Base),
    /// Its name does not give it in its file, so the key of the stock cannot tell it from
    /// another class.
    Unnamed,
    /// It lacks this method of this base.
    Lacks {
        base: &'static str,
        method: &'static str,
    },
    /// This method is a coroutine function, and the test is not `async`.
    Async(&'static str),
    /// This method yields.
    Yields(&'static str),
    /// `inspect` raised as it read a method: its words.
    Unread(String),
}

/// The `__qualname__` of `class`, or else its text. A class gives it without the
/// code of its metaclass.
#[must_use]
pub fn qualname(class: &Bound<'_, PyAny>) -> String {
    class
        .cast::<PyType>()
        .map_or_else(
            |_| Ok(class.getattr("__qualname__")?.cast_into::<PyString>()?),
            PyTypeMethods::qualname,
        )
        .map_or_else(|_| class.to_string(), |name| plain(&name))
}

/// What purba prints of an exception: its text with Python's suggestion, and
/// the lines of its notes.
pub struct Told {
    /// `<type>: <message>`, then the suggestion that Python adds, such as
    /// `. Did you mean: 'name'?`.
    pub text: String,
    /// Each line of each note that `add_note` gave the exception.
    pub notes: Vec<String>,
}

/// What purba prints of `err`. A `SyntaxError` gets no suggestion, since
/// Python prints its text over lines of its own. When Python cannot print
/// `err`, the text is `<type>: <message>` alone, with no note.
#[must_use]
pub fn told(err: &PyErr) -> Told {
    let text = err.to_string();
    let (suggestion, notes) = Python::attach(|py| shown(py, err, &text)).unwrap_or_default();
    Told {
        text: text + &suggestion,
        notes,
    }
}

/// What `traceback.TracebackException` prints past `text`, the text of `err`:
/// the rest of the line, and each line of each note.
fn shown(py: Python<'_>, err: &PyErr, text: &str) -> PyResult<(String, Vec<String>)> {
    let shown = py
        .import(intern!(py, "traceback"))?
        .getattr(intern!(py, "TracebackException"))?
        .call_method1(intern!(py, "from_exception"), (err.value(py),))?;
    let printed = || -> PyResult<String> {
        let lines = shown.call_method0(intern!(py, "format_exception_only"))?;
        PyString::new(py, "")
            .call_method1(intern!(py, "join"), (lines,))?
            .extract()
    };
    let all = printed()?;
    shown.setattr(intern!(py, "__notes__"), py.None())?;
    let bare = printed()?;
    let notes = all
        .strip_prefix(&bare)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect();
    // Python names the type with its module, and purba with its qualname, so
    // the two agree only from the message on.
    let message = text.split_once(": ").map_or("", |(_, message)| message);
    let suggestion = match bare.trim_end_matches('\n').split_once(": ") {
        Some((_, rest)) if !message.is_empty() && !err.is_instance_of::<PySyntaxError>(py) => {
            rest.strip_prefix(message).unwrap_or_default()
        }
        _ => "",
    };
    Ok((suggestion.to_owned(), notes))
}

/// The lines under the line of an exception: each line of `notes`, then
/// `frame`. `None` when there is neither.
#[must_use]
pub fn under(notes: &[String], frame: Option<String>) -> Option<String> {
    let lines: Vec<String> = notes.iter().cloned().chain(frame).collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// The base of the stock that `fixture` names, or `None` when `fixture` is no
/// class of a stock. `is_async` says whether the test is `async`, whose stock can
/// have a method that is a coroutine function.
///
/// # Errors
///
/// Each fault of the stock, in the order that it finds them.
pub fn stock(fixture: &Bound<'_, PyAny>, is_async: bool) -> Result<Option<Base>, Vec<Broken>> {
    let Ok(class) = fixture.cast::<PyType>() else {
        return Ok(None);
    };
    let py = class.py();
    let of = |base: Bound<'_, PyType>| class.is_subclass(&base).unwrap_or(false);
    let has = |method: &str| class.hasattr(method).unwrap_or(false);
    let fingerprints = of(Fingerprints::type_object(py));
    let held: Vec<(Base, (&'static str, &[&str]))> = [
        (Base::Samples, Samples::type_object(py)),
        (Base::Checkpoints, Checkpoints::type_object(py)),
        (Base::Shared, Shared::type_object(py)),
    ]
    .into_iter()
    .zip(METHODS)
    .filter(|((_, object), _)| of(object.clone()))
    .map(|((base, _), methods)| (base, methods))
    .collect();
    let base = match held[..] {
        [] if !fingerprints => return Ok(None),
        [] => return Err(vec![Broken::Neither]),
        [(base, _)] => base,
        _ => {
            let none_of = |methods: &[&str]| !methods.iter().any(|method| has(method));
            let drop = match held[..] {
                [(_, (one, first)), (_, (two, second))] => {
                    match (none_of(first), none_of(second)) {
                        (false, true) => Some(two),
                        (true, false) => Some(one),
                        _ => None,
                    }
                }
                _ => None,
            };
            let bases = held.iter().map(|(_, (name, _))| *name).collect();
            return Err(vec![Broken::Many { bases, drop }]);
        }
    };
    let (held, lacked): (Vec<_>, Vec<_>) = methods(class)
        .into_iter()
        .partition(|&(_, method)| has(method));
    let mut broken: Vec<Broken> = (!fingerprints)
        .then_some(Broken::Unprinted(base))
        .into_iter()
        .chain((base != Base::Samples && unnamed(class)).then_some(Broken::Unnamed))
        .chain(
            lacked
                .into_iter()
                .map(|(base, method)| Broken::Lacks { base, method }),
        )
        .collect();
    if let Err(unread) = kinds(class, &held, is_async, base, &mut broken) {
        broken.push(unread);
    }
    if broken.is_empty() {
        Ok(Some(base))
    } else {
        Err(broken)
    }
}

/// Whether `class` is a class of `Shared`, whose stock the cases of a run share.
#[must_use]
pub fn shares(class: &Bound<'_, PyAny>) -> bool {
    class.cast::<PyType>().is_ok_and(|class| {
        class
            .is_subclass(&Shared::type_object(class.py()))
            .unwrap_or(false)
    })
}

/// Whether the qualified name of `class` gives another object in its module, or none. A
/// module that `sys.modules` no longer holds tells nothing.
fn unnamed(class: &Bound<'_, PyType>) -> bool {
    let name = qualname(class.as_any());
    if name.contains("<locals>") {
        return true;
    }
    let py = class.py();
    let module = class.getattr(intern!(py, "__module__")).and_then(|module| {
        py.import(intern!(py, "sys"))?
            .getattr(intern!(py, "modules"))?
            .get_item(module)
    });
    module.is_ok_and(|module| {
        name.split('.')
            .try_fold(module, |held, part| held.getattr(part))
            .map_or(true, |found| !found.is(class))
    })
}

/// Adds to `broken` a `Yields` fault for each method of `held` that yields, and an `Async`
/// one for the first other that is `async`, unless `is_async` says that the test is. Each
/// `async` method of a `Shared` stock is a fault, since no task runs in the process that holds
/// it.
///
/// # Errors
///
/// The words of a raise as it reads a method.
fn kinds(
    class: &Bound<'_, PyType>,
    held: &[(&'static str, &'static str)],
    is_async: bool,
    base: Base,
    broken: &mut Vec<Broken>,
) -> Result<(), Broken> {
    let py = class.py();
    let unread = |err: PyErr| Broken::Unread(told(&err).text);
    let inspect = py.import(intern!(py, "inspect")).map_err(unread)?;
    for &(_, method) in held {
        let asks = |test: &str| -> Result<bool, Broken> {
            let function = class.getattr(method).map_err(unread)?;
            inspect
                .call_method1(test, (function,))
                .and_then(|is| is.is_truthy())
                .map_err(unread)
        };
        if asks("iscoroutinefunction")? {
            // One change of the test mends each of them, but for a `Shared` stock.
            let named = || broken.iter().any(|fault| matches!(fault, Broken::Async(_)));
            if base == Base::Shared || !is_async && !named() {
                broken.push(Broken::Async(method));
            }
        } else if asks("isasyncgenfunction")? || asks("isgeneratorfunction")? {
            broken.push(Broken::Yields(method));
        }
    }
    Ok(())
}
