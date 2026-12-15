//! Fixtures: builds the inputs that a test names, each through the fixture
//! that its `use(…)` names, or from the value that its case gives, and undoes
//! each stock after the case.

use std::path::Path;

use purba_kit::Base;
use pyo3::call::PyCallArgs;
use pyo3::exceptions::PyKeyboardInterrupt;
use pyo3::types::{PyAnyMethods, PyDict, PyDictMethods, PyTuple, PyTupleMethods, PyType};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, intern};

/// The inputs of one test: the values that it takes by place, then by name.
pub struct Inputs<'py> {
    /// The values that the test takes by place, in order.
    pub args: Bound<'py, PyTuple>,
    /// The values that the test takes by name.
    pub kwargs: Bound<'py, PyDict>,
}

/// Why fixtures gives a test no inputs.
pub enum Unbuilt {
    /// The words of a project error of the test.
    Refused(String),
    /// The words that block the test: an earlier case left a stock that it
    /// takes changed.
    Blocked(String),
}

impl From<PyErr> for Unbuilt {
    fn from(err: PyErr) -> Self {
        Self::Refused(err.to_string())
    }
}

/// Each stock that a case built, in the order of its build.
#[derive(Default)]
pub struct Stocks(Vec<Stock>);

/// A stock that a case built.
struct Stock {
    object: Py<PyAny>,
    /// The value that `sample` or `open` gave.
    value: Py<PyAny>,
    /// The mark of a `Checkpoints` stock, and the fingerprint that fixtures
    /// took as the case opened it. A `Samples` stock has neither.
    mark: Option<(Py<PyAny>, Py<PyAny>)>,
}

/// What the undo of the stocks of a case gives.
///
/// It holds the words of each project error beside the case's outcome, beside
/// the line of the frame that raised it, if one did, and each stock that the
/// undo left changed or unchecked.
#[derive(Default)]
pub struct Undone {
    pub errors: Vec<(String, Option<String>)>,
    pub changed: Vec<Changed>,
}

/// A stock that the undo left changed, or unchecked.
///
/// A stock is unchecked when its fingerprint after `restore` raised. It holds
/// the key that the walk of a later case reads, `<module>:<qualified name>` of
/// its class, and the name of its class.
pub struct Changed {
    pub key: String,
    pub name: String,
    pub unchecked: bool,
}

/// What the undo reads from the process that runs it: the line of the frame
/// that a raise came from, if it names one, and whether purba's signal handler
/// has kept the first interrupt.
pub struct Undoing<'a> {
    pub frame: &'a dyn Fn(&PyErr) -> Option<String>,
    pub kept: &'a dyn Fn() -> bool,
}

/// What a function, the test or a fixture, takes from fixtures.
struct Takes<'py> {
    function: Bound<'py, PyAny>,
    /// Each value that it takes by place, in order.
    by_place: Vec<Taken<'py>>,
    /// The name of each parameter that it takes by name, and its value.
    by_name: Vec<(String, Taken<'py>)>,
    /// The base of the stock that the function builds, when it is the class
    /// of a stock.
    stock: Option<Base>,
}

/// A value that a function takes.
enum Taken<'py> {
    /// The value of this fixture.
    Fixture(Bound<'py, PyAny>),
    /// This value, as it is.
    Value(Bound<'py, PyAny>),
}

impl<'py> Taken<'py> {
    /// What a function takes for `value`, which a case or a `use(…)` gives: a
    /// `use(…)` gives the value of its fixture.
    fn of(value: &Bound<'py, PyAny>) -> Self {
        purba_kit::used(value).map_or_else(
            || Self::Value(value.clone()),
            |used| Self::Fixture(used.fixture),
        )
    }
}

impl<'py> Takes<'py> {
    /// Each fixture that the function takes, in the order of its parameters.
    fn fixtures(&self) -> impl Iterator<Item = &Bound<'py, PyAny>> {
        self.by_place
            .iter()
            .chain(self.by_name.iter().map(|(_, taken)| taken))
            .filter_map(|taken| match taken {
                Taken::Fixture(fixture) => Some(fixture),
                Taken::Value(_) => None,
            })
    }
}

/// Each fixture whose parameters a `use(…)` with a key sets for the whole
/// case, beside those keys.
type Settings<'py> = Vec<(Bound<'py, PyAny>, Bound<'py, PyDict>)>;

/// The inputs of `test`, from the keys of its case and the defaults of `test`.
///
/// `case` gives the name of the case and its object, for a test with cases. A
/// key of the case gives its input, and a `use(…)` in a default of `test` gives
/// the value of its fixture. Fixtures first walks each fixture, then calls
/// each once, each after the fixtures that it names. Of a stock, it gives the
/// value of `sample`, or of `open` once it took the first fingerprint and the
/// mark. `blocked` holds the key of each stock that an earlier case left
/// changed, beside the words that block a case that takes it. `shown` gives
/// the name of a file as a line shows it.
///
/// The stocks come back whether the build ends or stops, and the caller undoes
/// them.
///
/// # Errors
///
/// The words name an object of the case that `case` did not give for `test`,
/// two `use(…)` that set the parameters of one fixture, a parameter with no
/// default, a cycle of fixtures, a fixture that is not callable, or a broken
/// stock, before fixtures calls any fixture. Or they name a fixture or a
/// method of a stock that raised, and its raise. Or they block the case, since
/// it takes a stock of `blocked`.
pub fn inputs<'py>(
    test: &Bound<'py, PyAny>,
    case: Option<(&str, &Bound<'py, PyAny>)>,
    blocked: &[(String, String)],
    shown: &dyn Fn(&str) -> String,
) -> (Result<Inputs<'py>, Unbuilt>, Stocks) {
    let mut stocks = Stocks::default();
    let built = build(test, case, blocked, shown, &mut stocks);
    (built, stocks)
}

fn build<'py>(
    test: &Bound<'py, PyAny>,
    case: Option<(&str, &Bound<'py, PyAny>)>,
    blocked: &[(String, String)],
    shown: &dyn Fn(&str) -> String,
    stocks: &mut Stocks,
) -> Result<Inputs<'py>, Unbuilt> {
    let py = test.py();
    let signature = py
        .import(intern!(py, "inspect"))?
        .getattr(intern!(py, "signature"))?;
    let given = match case {
        None => None,
        Some((name, object)) => match purba_kit::cased(object) {
            Some(cased) if cased.test.is(test) => Some(placed(&signature, cased)?),
            _ => {
                return Err(Unbuilt::Refused(format!(
                    "{name} is no case(…) of {}",
                    named(test)
                )));
            }
        },
    };
    let subject = case.map_or_else(|| named(test), |(name, _)| name.to_owned());
    let settings = settings(&signature, test, given.as_ref(), &subject, shown)?;
    let wants = takes(&signature, test, given.as_ref(), false)?;
    let mut order = Vec::new();
    for fixture in wants.fixtures() {
        walk(
            &signature,
            &settings,
            blocked,
            fixture,
            &mut Vec::new(),
            &mut order,
        )?;
    }
    let mut built = Vec::new();
    for takes in &order {
        let (args, kwargs) = arguments(takes, &built)?;
        let value = takes
            .function
            .call(&args, Some(&kwargs))
            .map_err(|err| raised(&named(&takes.function), &err))?;
        let value = match takes.stock {
            Some(base) => stocks.open(&value, base)?,
            None => value,
        };
        built.push((takes.function.clone(), value));
    }
    let (args, kwargs) = arguments(&wants, &built)?;
    Ok(Inputs { args, kwargs })
}

/// The project error of `err`, which `what` raised.
fn raised(what: &str, err: &PyErr) -> Unbuilt {
    Unbuilt::Refused(format!("{what} raised {err}"))
}

/// Each key of the case `cased` with its value, and each value by position of
/// it under the name of the parameter of its test at its place, read by
/// `signature`. A key keeps its own value over a value by position.
fn placed<'py>(
    signature: &Bound<'py, PyAny>,
    cased: purba_kit::Cased<'py>,
) -> PyResult<Bound<'py, PyDict>> {
    if cased.by_place.is_empty() {
        return Ok(cased.keys);
    }
    let py = cased.test.py();
    let keys = cased.keys.copy()?;
    let parameters = signature
        .call1((&cased.test,))?
        .getattr(intern!(py, "parameters"))?
        .call_method0(intern!(py, "values"))?;
    let mut places = Vec::new();
    for parameter in parameters.try_iter()? {
        let parameter = parameter?;
        let kind: String = parameter
            .getattr(intern!(py, "kind"))?
            .getattr(intern!(py, "name"))?
            .extract()?;
        if kind.starts_with("POSITIONAL") {
            places.push(parameter.getattr(intern!(py, "name"))?);
        }
    }
    for (name, value) in places.into_iter().zip(cased.by_place.iter()) {
        if !keys.contains(&name)? {
            keys.set_item(name, value)?;
        }
    }
    Ok(keys)
}

/// Each fixture that a `use(…)` with a key sets, read from the defaults of
/// `test`, from each value of the case `given`, and from each `use(…)` that
/// those reach: in its keys and in the defaults of its fixture. A default that
/// a set value replaces counts too. One `use(…)` that two ways reach is one.
///
/// # Errors
///
/// The words name two `use(…)` that set the parameters of one fixture, and
/// where each sits, as the line of `subject`.
fn settings<'py>(
    signature: &Bound<'py, PyAny>,
    test: &Bound<'py, PyAny>,
    given: Option<&Bound<'py, PyDict>>,
    subject: &str,
    shown: &dyn Fn(&str) -> String,
) -> Result<Settings<'py>, Unbuilt> {
    let mut todo = defaults(signature, test);
    todo.extend(given.into_iter().flat_map(PyDictMethods::values));
    let mut seen: Vec<Bound<'py, PyAny>> = Vec::new();
    let mut walked: Vec<Bound<'py, PyAny>> = Vec::new();
    let mut found: Vec<purba_kit::Used<'py>> = Vec::new();
    while let Some(value) = todo.pop() {
        if seen.iter().any(|done| done.is(&value)) {
            continue;
        }
        let Some(used) = purba_kit::used(&value) else {
            continue;
        };
        seen.push(value);
        if !walked.iter().any(|done| done.is(&used.fixture)) {
            walked.push(used.fixture.clone());
            todo.extend(defaults(signature, &used.fixture));
        }
        if let Some(keys) = &used.keys {
            todo.extend(keys.values());
            found.push(used);
        }
    }
    let mut settings: Settings<'py> = Vec::new();
    for (at, used) in found.iter().enumerate() {
        let Some(keys) = &used.keys else {
            continue;
        };
        if settings
            .iter()
            .any(|(fixture, _)| fixture.is(&used.fixture))
        {
            continue;
        }
        let mut places: Vec<(String, usize)> = found[at..]
            .iter()
            .filter(|other| other.fixture.is(&used.fixture))
            .map(|other| (shown(&other.file), other.line))
            .collect();
        if places.len() > 1 {
            places.sort();
            places.dedup();
            let places: Vec<String> = places
                .iter()
                .map(|(file, line)| format!("{file}:{line}"))
                .collect();
            let fixture = named(&used.fixture);
            return Err(Unbuilt::Refused(format!(
                "{subject} sets the parameters of {fixture} twice, at {}; the case has one \
                 {fixture}, so keep one use({fixture}, …) that sets them",
                places.join(" and ")
            )));
        }
        settings.push((used.fixture.clone(), keys.clone()));
    }
    Ok(settings)
}

/// The default of each parameter of `function` that has one, or none where
/// `signature` cannot read `function`.
fn defaults<'py>(
    signature: &Bound<'py, PyAny>,
    function: &Bound<'py, PyAny>,
) -> Vec<Bound<'py, PyAny>> {
    let py = function.py();
    let read = || -> PyResult<Vec<Bound<'py, PyAny>>> {
        let mut found = Vec::new();
        for parameter in signature
            .call1((function,))?
            .getattr(intern!(py, "parameters"))?
            .call_method0(intern!(py, "values"))?
            .try_iter()?
        {
            let parameter = parameter?;
            let default = parameter.getattr(intern!(py, "default"))?;
            if !default.is(parameter.getattr(intern!(py, "empty"))?) {
                found.push(default);
            }
        }
        Ok(found)
    };
    read().unwrap_or_default()
}

/// Puts `fixture` in `order` after each fixture that it names. `path` holds
/// the fixtures on the way to it. A broken stock is refused, and a stock of
/// `blocked` blocks the case.
fn walk<'py>(
    signature: &Bound<'py, PyAny>,
    settings: &Settings<'py>,
    blocked: &[(String, String)],
    fixture: &Bound<'py, PyAny>,
    path: &mut Vec<Bound<'py, PyAny>>,
    order: &mut Vec<Takes<'py>>,
) -> Result<(), Unbuilt> {
    if order.iter().any(|done| done.function.is(fixture)) {
        return Ok(());
    }
    if let Some(start) = path.iter().position(|on| on.is(fixture)) {
        let names: Vec<String> = path[start..].iter().chain([fixture]).map(named).collect();
        return Err(Unbuilt::Refused(format!(
            "a cycle of fixtures: {}",
            names.join(" → ")
        )));
    }
    // A call of an object that is not callable runs no code, and gives
    // CPython's own `TypeError`.
    if !fixture.is_callable()
        && let Err(err) = fixture.call0()
    {
        return Err(err.into());
    }
    let stock = purba_kit::stock(fixture).map_err(Unbuilt::Refused)?;
    if stock.is_some() {
        let key = key(fixture);
        if let Some((_, words)) = blocked.iter().find(|(changed, _)| *changed == key) {
            return Err(Unbuilt::Blocked(words.clone()));
        }
    }
    let set = settings
        .iter()
        .find(|(set, _)| set.is(fixture))
        .map(|(_, keys)| keys);
    let mut takes = takes(signature, fixture, set, true)?;
    takes.stock = stock;
    path.push(fixture.clone());
    for inner in takes.fixtures() {
        walk(signature, settings, blocked, inner, path, order)?;
    }
    path.pop();
    order.push(takes);
    Ok(())
}

/// What `function` takes from fixtures, read by `signature`. A parameter that
/// `given` names takes its value there. Any other takes the fixture of a
/// default that is a `use(…)`. A parameter whose default is a value takes
/// nothing by name, and a `*args` or a `**kwargs` takes nothing. Where `rest`
/// holds, each key of `given` that names no parameter goes by name too.
fn takes<'py>(
    signature: &Bound<'py, PyAny>,
    function: &Bound<'py, PyAny>,
    given: Option<&Bound<'py, PyDict>>,
    rest: bool,
) -> Result<Takes<'py>, Unbuilt> {
    let py = function.py();
    let mut takes = Takes {
        function: function.clone(),
        by_place: Vec::new(),
        by_name: Vec::new(),
        stock: None,
    };
    let mut names = Vec::new();
    let parameters = signature
        .call1((function,))?
        .getattr(intern!(py, "parameters"))?
        .call_method0(intern!(py, "values"))?;
    for parameter in parameters.try_iter()? {
        let parameter = parameter?;
        let kind: String = parameter
            .getattr(intern!(py, "kind"))?
            .getattr(intern!(py, "name"))?
            .extract()?;
        if kind.starts_with("VAR_") {
            continue;
        }
        let name: String = parameter.getattr(intern!(py, "name"))?.extract()?;
        let default = parameter.getattr(intern!(py, "default"))?;
        let set = match given {
            Some(keys) => keys.get_item(&name)?,
            None => None,
        };
        let by_place = kind == "POSITIONAL_ONLY";
        let input = if let Some(value) = set {
            Some(Taken::of(&value))
        } else if let Some(used) = purba_kit::used(&default) {
            Some(Taken::Fixture(used.fixture))
        } else if default.is(parameter.getattr(intern!(py, "empty"))?) {
            return Err(Unbuilt::Refused(format!(
                "the parameter {name} of {} has no default, \
                 and purba cannot see which fixture builds it",
                named(function)
            )));
        } else {
            by_place.then_some(Taken::Value(default))
        };
        match (by_place, input) {
            (true, Some(input)) => takes.by_place.push(input),
            (false, Some(input)) => takes.by_name.push((name.clone(), input)),
            (_, None) => {}
        }
        names.push(name);
    }
    if rest && let Some(keys) = given {
        for (key, value) in keys.iter() {
            let key: String = key.extract()?;
            if !names.contains(&key) {
                takes.by_name.push((key, Taken::of(&value)));
            }
        }
    }
    Ok(takes)
}

/// The values that `takes` passes, from the value of each fixture in `built`.
fn arguments<'py>(
    takes: &Takes<'py>,
    built: &[(Bound<'py, PyAny>, Bound<'py, PyAny>)],
) -> PyResult<(Bound<'py, PyTuple>, Bound<'py, PyDict>)> {
    let py = takes.function.py();
    let value = |taken: &Taken<'py>| match taken {
        Taken::Fixture(fixture) => built
            .iter()
            .find(|(done, _)| done.is(fixture))
            .map(|(_, value)| value.clone())
            .expect("the walk builds each fixture before the function that names it"),
        Taken::Value(value) => value.clone(),
    };
    let args = PyTuple::new(py, takes.by_place.iter().map(value))?;
    let kwargs = PyDict::new(py);
    for (name, taken) in &takes.by_name {
        kwargs.set_item(name, value(taken))?;
    }
    Ok((args, kwargs))
}

/// The name of `function` in a line: its `__name__`, or else its text.
fn named(function: &Bound<'_, PyAny>) -> String {
    function
        .getattr(intern!(function.py(), "__name__"))
        .and_then(|name| name.extract())
        .unwrap_or_else(|_| function.to_string())
}

/// The key of the class of a stock: `<module>:<qualified name>`.
fn key(class: &Bound<'_, PyAny>) -> String {
    let module: String = class
        .getattr(intern!(class.py(), "__module__"))
        .and_then(|module| module.extract())
        .unwrap_or_default();
    format!("{module}:{}", purba_kit::qualname(class))
}

impl Stocks {
    /// Keeps `stock`, the object of the stock of `base`, and gives its value.
    fn open<'py>(
        &mut self,
        stock: &Bound<'py, PyAny>,
        base: Base,
    ) -> Result<Bound<'py, PyAny>, Unbuilt> {
        let name = purba_kit::qualname(stock.get_type().as_any());
        let call = |method: &str, args: Bound<'py, PyTuple>| {
            stock
                .call_method1(method, args)
                .map_err(|err| raised(&format!("{name}.{method}"), &err))
        };
        let py = stock.py();
        let (value, mark) = match base {
            Base::Samples => (call("sample", PyTuple::empty(py))?, None),
            Base::Checkpoints => {
                let value = call("open", PyTuple::empty(py))?;
                let first = call("fingerprint", PyTuple::new(py, [&value])?)?;
                let mark = call("checkpoint", PyTuple::new(py, [&value])?)?;
                (value, Some((mark.unbind(), first.unbind())))
            }
        };
        self.0.push(Stock {
            object: stock.clone().unbind(),
            value: value.clone().unbind(),
            mark,
        });
        Ok(value)
    }

    /// Undoes each stock in the reverse order of its build: `discard` for a
    /// `Samples` stock, and `restore` for a `Checkpoints` stock. When `check`
    /// holds, it takes the fingerprint after each `restore` before the next
    /// undo, also after a `restore` that raised, and compares it with the one
    /// taken as the case opened the stock. The line of a changed stock names
    /// where `restore` sits, from `root`. A fingerprint that raises leaves its
    /// stock unchecked.
    ///
    /// An interrupt stops the method that it lands in alone.
    #[must_use]
    pub fn undo(self, py: Python<'_>, root: &Path, check: bool, undoing: &Undoing<'_>) -> Undone {
        let mut undone = Undone::default();
        for Stock {
            object,
            value,
            mark,
        } in self.0.into_iter().rev()
        {
            let stock = object.bind(py);
            let value = value.bind(py);
            let class = stock.get_type();
            let name = purba_kit::qualname(class.as_any());
            let Some((mark, first)) = mark else {
                let _ = undone.call(stock, &name, "discard", (value,), "", undoing);
                continue;
            };
            let restore = (value, mark.bind(py));
            let _ = undone.call(stock, &name, "restore", restore, "", undoing);
            if !check {
                continue;
            }
            let after = " after restore";
            let taken = undone.call(stock, &name, "fingerprint", (value,), after, undoing);
            let second = match taken {
                Ok(second) => second,
                Err(kept) => {
                    if kept {
                        undone.changed.push(Changed {
                            key: key(class.as_any()),
                            name,
                            unchecked: true,
                        });
                    }
                    continue;
                }
            };
            let first = first.bind(py);
            // shortcut: two fingerprints whose `!=` raises count as changed;
            // name the raise once a tester meets one.
            if second.ne(first).unwrap_or(true) {
                undone.errors.push((
                    format!(
                        "[stock-left-changed] {name} after restore{}: {} != {}",
                        at(&class, root),
                        repr_of(&second),
                        repr_of(first)
                    ),
                    None,
                ));
                undone.changed.push(Changed {
                    key: key(class.as_any()),
                    name,
                    unchecked: false,
                });
            }
        }
        undone
    }
}

impl Undone {
    /// Calls `method` of `stock`, whose class is `name`, with `args`, and gives
    /// what it returned. When it raises, it keeps the words `<name>.<method>
    /// raised <exception>`, then `after`, beside the line of the frame that
    /// raised, and gives `Err(true)`. It keeps nothing, and gives `Err(false)`,
    /// for the `KeyboardInterrupt` of the first interrupt, which purba's signal
    /// handler kept during the call.
    fn call<'py>(
        &mut self,
        stock: &Bound<'py, PyAny>,
        name: &str,
        method: &str,
        args: impl PyCallArgs<'py>,
        after: &str,
        undoing: &Undoing<'_>,
    ) -> Result<Bound<'py, PyAny>, bool> {
        let kept = (undoing.kept)();
        stock.call_method1(method, args).map_err(|err| {
            if err.is_instance_of::<PyKeyboardInterrupt>(stock.py()) && !kept && (undoing.kept)() {
                return false;
            }
            // An exception with no message ends in `: `, as `KeyboardInterrupt: `.
            let raised = err.to_string();
            let words = format!("{name}.{method} raised {}{after}", raised.trim_end());
            self.errors.push((words, (undoing.frame)(&err)));
            true
        })
    }
}

/// ` at <path>:<line>` of the `restore` of `class`, the path from `root`, or
/// nothing when `restore` has no code of its own.
fn at(class: &Bound<'_, PyType>, root: &Path) -> String {
    let place = || -> PyResult<String> {
        let code = class
            .getattr(intern!(class.py(), "restore"))?
            .getattr(intern!(class.py(), "__code__"))?;
        let file: String = code
            .getattr(intern!(class.py(), "co_filename"))?
            .extract()?;
        let line: usize = code
            .getattr(intern!(class.py(), "co_firstlineno"))?
            .extract()?;
        let file = Path::new(&file)
            .canonicalize()
            .unwrap_or_else(|_| file.into());
        let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        let shown = file.strip_prefix(&root).unwrap_or(&file);
        Ok(format!(" at {}:{line}", shown.display()))
    };
    place().unwrap_or_default()
}

/// The `repr` of a fingerprint, or else its text.
fn repr_of(value: &Bound<'_, PyAny>) -> String {
    value
        .repr()
        .map_or_else(|_| value.to_string(), |repr| repr.to_string())
}
