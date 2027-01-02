//! Fixtures: builds the inputs that a test names, each through the fixture
//! that its `use(…)` names, or from the value that its case gives, and undoes
//! each stock after the case.

use purba_kit::{
    Base, Broken, CHECKPOINT, DISCARD, FINGERPRINT, OPEN, RESTORE, SAMPLE, START, STOP,
};
use pyo3::exceptions::PyKeyboardInterrupt;
use pyo3::types::{PyAnyMethods, PyDict, PyDictMethods, PyTuple, PyTupleMethods};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, intern};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub mod shared;

/// The checks of the practice tier that fixtures sees before it calls any
/// fixture. A suppression of one lets the case run with its values.
pub const SUPPRESSIBLE: [&str; 2] = [VALUE_BY_POSITION, STOCK_PARAMETER_SET];

const VALUE_BY_POSITION: &str = "value-by-position";
const STOCK_PARAMETER_SET: &str = "stock-parameter-set";

/// The inputs of one test: the values that it takes by place, then by name,
/// and the words of each fault that a suppression let through.
pub struct Inputs<'py> {
    /// The values that the test takes by place, in order.
    pub args: Bound<'py, PyTuple>,
    /// The values that the test takes by name.
    pub kwargs: Bound<'py, PyDict>,
    /// The check and the words of each fault that a suppression reaches.
    pub suppressed: Vec<(&'static str, String)>,
}

/// A fault of a case that fixtures sees before it calls any fixture: the check
/// that names it, if any, and its words.
struct Fault {
    check: Option<&'static str>,
    words: String,
}

/// Why fixtures gives a test no inputs.
pub enum Unbuilt {
    /// The words of a project error of the test.
    Refused(String),
    /// The words of a project error of the test, which a fixture or a method
    /// of a stock raised, beside the lines under it: each line of each note
    /// of the exception, then the line of the frame that it came from, if one
    /// names it.
    Raised(String, Option<String>),
    /// The words that block the test: an earlier case left a stock that it
    /// takes changed.
    Blocked(String),
}

impl From<PyErr> for Unbuilt {
    fn from(err: PyErr) -> Self {
        Self::Refused(purba_kit::told(&err).text)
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
    /// The mark of a `Checkpoints` stock, the fingerprint that fixtures took as
    /// the case opened it, and its key from the walk, since an input or the
    /// case can drop the module of its class. A `Samples` stock has none of them.
    mark: Option<(Py<PyAny>, Py<PyAny>, String)>,
    /// The pid of the process that built it.
    pid: u32,
}

/// What the undo of the stocks of a case gives.
///
/// It holds each project error beside the case's outcome: the check that names
/// it, if one does, its words, and the lines under it: each line of each note
/// of the exception, then the line of the frame that raised it, if one did, or
/// the two fingerprints of a stock left changed. It also holds each stock that
/// the undo left changed or unchecked.
#[derive(Default)]
pub struct Undone {
    pub errors: Vec<(Option<&'static str>, String, Option<String>)>,
    pub changed: Vec<Changed>,
}

/// A stock that the undo of a case left changed, or unchecked.
///
/// A stock is unchecked when its fingerprint after `restore` raised. It holds
/// the key that the walk of a later case reads, `<file>:<qualified name>` of
/// its class, the name of its class, and the case that left it. The undo
/// leaves the case empty, and [`Changed::left_by`] writes it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Changed {
    pub key: String,
    pub name: String,
    pub unchecked: bool,
    pub case: String,
}

impl Changed {
    /// The stock, which `case` left changed or unchecked.
    #[must_use]
    pub fn left_by(self, case: &impl std::fmt::Display) -> Self {
        Self {
            case: case.to_string(),
            ..self
        }
    }

    /// The words that block a later case that takes the stock.
    fn blocks(&self) -> String {
        let left = if self.unchecked {
            "unchecked"
        } else {
            "changed"
        };
        format!("{} left {} {left}", self.case, self.name)
    }
}

/// What fixtures reads from the process that runs it, and what it tells that
/// process.
pub struct Undoing<'a> {
    /// The name of the test, unless it is `async`.
    pub sync: Option<String>,
    /// Calls a fixture or a method of a stock. In an async case it runs in the task of the
    /// case, which awaits what a coroutine function gives.
    pub runs: Runs<'a>,
    /// The name of a file as a line shows it.
    pub shown: Box<dyn Fn(&str) -> String + 'a>,
    /// The line of the frame that a raise came from, if it names one.
    pub frame: Frame<'a>,
    /// Whether purba's signal handler has kept the first interrupt.
    pub kept: Box<dyn Fn() -> bool + 'a>,
    /// Hears the name of each fixture and of each method of a stock, and the
    /// function, just before fixtures calls it. Its error, the raise of a signal
    /// handler, stands for a raise of that function.
    pub calls: Calls<'a>,
    /// Hears that a stock is about to open, and that its undo ended.
    pub holds: Holds<'a>,
    /// Hears each shared stock that the case takes, also when it takes none, just before the
    /// first input. Gives the value of each.
    pub shares: Shares<'a>,
}

type Shares<'a> = Box<dyn Fn(Vec<shared::Want>) -> Result<shared::Values, Unbuilt> + 'a>;

type Runs<'a> = Box<
    dyn for<'py> Fn(
            &Bound<'py, PyAny>,
            &Bound<'py, PyTuple>,
            Option<&Bound<'py, PyDict>>,
        ) -> PyResult<Bound<'py, PyAny>>
        + 'a,
>;

type Frame<'a> = Box<dyn Fn(&PyErr) -> Option<String> + 'a>;

type Holds<'a> = Box<dyn Fn(Held) + 'a>;

/// What fixtures says of a `Checkpoints` stock of the case.
pub enum Held {
    /// The case is about to open the stock, which stays unchecked when the process dies.
    Opens(Changed),
    /// The undo of the stock of this key ended.
    Undid(String),
}

type Calls<'a> = Box<dyn Fn(String, &Bound<'_, PyAny>) -> PyResult<()> + 'a>;

/// What a function, the test or a fixture, takes from fixtures.
struct Takes<'py> {
    function: Bound<'py, PyAny>,
    /// The name of each parameter that it takes by place, and its value, in
    /// order.
    by_place: Vec<(String, Taken<'py>)>,
    /// The name of each parameter that it takes by name, and its value.
    by_name: Vec<(String, Taken<'py>)>,
    /// The base and the key of the stock that the function builds, when it is
    /// the class of a stock.
    stock: Option<(Base, String)>,
    /// How a line names the fixture: the input that reaches it, and each
    /// fixture on the way, as `the fixture of db through app`.
    of: String,
}

/// The file and the line of a `use(…)`.
type At = (String, usize);

/// A value that a function takes.
enum Taken<'py> {
    /// The value of this fixture, and where the `use(…)` that names it sits.
    Fixture(Bound<'py, PyAny>, At),
    /// This value, as it is.
    Value(Bound<'py, PyAny>),
}

impl<'py> Taken<'py> {
    /// What a function takes for `value`, which a case or a `use(…)` gives: a
    /// `use(…)` gives the value of its fixture.
    fn of(value: &Bound<'py, PyAny>) -> Self {
        purba_kit::used(value).map_or_else(
            || Self::Value(value.clone()),
            |used| Self::Fixture(used.fixture, (used.file, used.line)),
        )
    }
}

impl<'py> Takes<'py> {
    /// Each fixture that the function takes, beside the name of its parameter
    /// and where the `use(…)` that names it sits, in the order of its
    /// parameters.
    fn fixtures(&self) -> impl Iterator<Item = (&str, &Bound<'py, PyAny>, &At)> {
        self.by_place
            .iter()
            .chain(&self.by_name)
            .filter_map(|(name, taken)| match taken {
                Taken::Fixture(fixture, at) => Some((name.as_str(), fixture, at)),
                Taken::Value(_) => None,
            })
    }
}

/// A fixture whose parameters a `use(…)` with a key or a value by position
/// sets for the whole case: each value under the name of its parameter, and
/// the faults of that `use(…)`.
struct Setting<'py> {
    fixture: Bound<'py, PyAny>,
    keys: Bound<'py, PyDict>,
    faults: Vec<Fault>,
}

type Settings<'py> = Vec<Setting<'py>>;

/// The inputs of `test`, from the keys of its case and the defaults of `test`.
///
/// `case` gives the name of the case and its object, for a test with cases. A
/// key of the case gives its input, and a `use(…)` in a default of `test` gives
/// the value of its fixture. Fixtures first walks each fixture, then calls
/// each once, each after the fixtures that it names. Of a stock, it gives the
/// value of `sample`, or of `open` once it took the first fingerprint and the
/// mark. `blocked` holds each stock that an earlier case left changed or
/// unchecked. `suppressed`
/// names each check of [`SUPPRESSIBLE`] that a suppression of the test
/// reaches.
///
/// The stocks come back whether the build ends or stops, and the caller undoes
/// them.
///
/// # Errors
///
/// The words name an object of the case that `case` did not give for `test`,
/// two `use(…)` that set the parameters of one fixture, a parameter with no
/// default, a cycle of fixtures, a fixture that is not callable, or a broken
/// stock, before fixtures calls any fixture. Or, joined by `; `, they name
/// each fixture that yields, or that is async in a sync test, and each value by position, key that
/// a fixture does not take, or key of a stock that no suppression reaches. Or
/// they name a fixture or a method of a stock that raised, beside the line of
/// its frame, or that gave a coroutine or an async generator. Or they block
/// the case, since it takes a stock of `blocked`. Or they name the
/// `KeyboardInterrupt` of an interrupt that landed in the build, after which no
/// later fixture starts.
pub fn inputs<'py>(
    test: &Bound<'py, PyAny>,
    case: Option<(&str, &Bound<'py, PyAny>)>,
    blocked: &[Changed],
    suppressed: &[&str],
    undoing: &Undoing<'_>,
) -> (Result<Inputs<'py>, Unbuilt>, Stocks) {
    let mut stocks = Stocks::default();
    let built = build(test, case, blocked, suppressed, undoing, &mut stocks);
    (built, stocks)
}

/// Whether `test`, as its `case` gives its inputs, takes a stock: itself, or through a fixture.
///
/// It calls no fixture. One whose fixtures it cannot follow to the end counts as one that
/// does. `sync` names the test, unless it is `async`.
#[must_use]
pub fn takes_a_stock(
    test: &Bound<'_, PyAny>,
    case: Option<(&str, &Bound<'_, PyAny>)>,
    sync: Option<&str>,
) -> bool {
    plan(test, case, &[], sync, &str::to_owned).map_or(true, |plan| {
        plan.order.iter().any(|takes| takes.stock.is_some())
    })
}

/// What a case takes, before fixtures calls anything.
struct Plan<'py> {
    signature: Bound<'py, PyAny>,
    settings: Settings<'py>,
    /// What the test itself takes.
    wants: Takes<'py>,
    /// Each fixture that the case reaches, after those that it takes.
    order: Vec<Takes<'py>>,
    faults: Vec<Fault>,
}

fn plan<'py>(
    test: &Bound<'py, PyAny>,
    case: Option<(&str, &Bound<'py, PyAny>)>,
    blocked: &[Changed],
    sync: Option<&str>,
    shown: &dyn Fn(&str) -> String,
) -> Result<Plan<'py>, Unbuilt> {
    let py = test.py();
    let signature = py
        .import(intern!(py, "inspect"))?
        .getattr(intern!(py, "signature"))?;
    let given = match case {
        None => None,
        Some((name, object)) => match purba_kit::cased(object) {
            Some(cased) if cased.test.is(test) => Some(placed(&signature, &cased)?),
            _ => {
                return Err(Unbuilt::Refused(format!(
                    "{name} is no case(…) of {}",
                    named(test)
                )));
            }
        },
    };
    let subject = case.map_or_else(|| named(test), |(name, _)| name.to_owned());
    let place = Place::of(test, shown);
    let settings = settings(&signature, test, given.as_ref(), &subject, &place)?;
    let wants = takes(&signature, test, given.as_ref(), false, shown)?;
    let mut walk = Walk {
        signature: &signature,
        settings: &settings,
        blocked,
        sync,
        shown,
        order: Vec::new(),
        faults: Vec::new(),
    };
    for (input, fixture, at) in wants.fixtures() {
        walk.walk(fixture, at, input, &mut Vec::new())?;
    }
    let Walk { order, faults, .. } = walk;
    Ok(Plan {
        signature,
        settings,
        wants,
        order,
        faults,
    })
}

fn build<'py>(
    test: &Bound<'py, PyAny>,
    case: Option<(&str, &Bound<'py, PyAny>)>,
    blocked: &[Changed],
    suppressed: &[&str],
    undoing: &Undoing<'_>,
    stocks: &mut Stocks,
) -> Result<Inputs<'py>, Unbuilt> {
    // A replay can start with an interrupt that its case met. That one stops nothing.
    let met = (undoing.kept)();
    let Plan {
        signature,
        settings,
        wants,
        order,
        mut faults,
    } = plan(
        test,
        case,
        blocked,
        undoing.sync.as_deref(),
        &*undoing.shown,
    )?;
    let shares = shared::wants(&signature, &order, &settings, &mut faults, undoing)?;
    let (suppressed, refused): (Vec<Fault>, Vec<Fault>) = faults
        .into_iter()
        .partition(|fault| fault.check.is_some_and(|check| suppressed.contains(&check)));
    if !refused.is_empty() {
        // shortcut: a fault that a suppression reaches gives no warning when
        // the case stops before its call: another fault, a raise, a coroutine,
        // a stock that does not open, or a block; carry it once a tester meets
        // one.
        let words: Vec<String> = refused
            .into_iter()
            .map(|fault| match fault.check {
                Some(check) => format!("[{check}] {}", fault.words),
                None => fault.words,
            })
            .collect();
        return Err(Unbuilt::Refused(words.join("; ")));
    }
    let values = (undoing.shares)(shares)?;
    let needed = shared::reached(&order, &wants, false);
    let mut built = Vec::new();
    for takes in &order {
        // The process that holds a shared stock builds what only that stock takes.
        if !needed.iter().any(|need| need.function.is(&takes.function)) {
            continue;
        }
        // The fixture before this one can catch the interrupt.
        if !met && (undoing.kept)() {
            return Err(PyKeyboardInterrupt::new_err(()).into());
        }
        if shared::is_shared(takes) {
            built.push((takes.function.clone(), shared::value(takes, &values)?));
            continue;
        }
        let value = made(takes, &built, undoing)?;
        let value = match &takes.stock {
            Some((base, key)) => stocks.open(&value, *base, key, undoing)?,
            None => value,
        };
        built.push((takes.function.clone(), value));
    }
    let (args, kwargs) = arguments(&wants, &built)?;
    Ok(Inputs {
        args,
        kwargs,
        suppressed: suppressed
            .into_iter()
            .filter_map(|fault| Some((fault.check?, fault.words)))
            .collect(),
    })
}

/// What the fixture of `takes` gives, from the value of each fixture in `built`.
fn made<'py>(
    takes: &Takes<'py>,
    built: &[(Bound<'py, PyAny>, Bound<'py, PyAny>)],
    undoing: &Undoing<'_>,
) -> Result<Bound<'py, PyAny>, Unbuilt> {
    let (args, kwargs) = arguments(takes, built)?;
    let value = (undoing.calls)(named(&takes.function), &takes.function)
        .and_then(|()| (undoing.runs)(&takes.function, &args, Some(&kwargs)))
        .map_err(|err| raised(&named(&takes.function), &err, &*undoing.frame))?;
    if let Some(gave) = awaitable(&value) {
        let name = named(&takes.function);
        let at = located(def_place(&takes.function), &*undoing.shown);
        let fix = match gave {
            COROUTINE if asks(&takes.function, "iscoroutinefunction") => {
                format!("await the coroutine in {name}")
            }
            COROUTINE => format!("make {name} async, and await the coroutine"),
            _ => format!("make {name} return the value"),
        };
        return Err(Unbuilt::Refused(format!(
            "{name}{at}, {}, gave {gave}: {fix}",
            takes.of
        )));
    }
    Ok(value)
}

const COROUTINE: &str = "a coroutine";

/// Whether the function `test` of `inspect` holds for `object`.
fn asks(object: &Bound<'_, PyAny>, test: &str) -> bool {
    let py = object.py();
    py.import(intern!(py, "inspect"))
        .and_then(|inspect| inspect.call_method1(test, (object,)))
        .and_then(|is| is.is_truthy())
        .unwrap_or(false)
}

/// [`COROUTINE`] or `an async generator`, when `value` is one, or `None`. It
/// closes a coroutine, so that Python warns of no coroutine that nobody
/// awaited.
fn awaitable(value: &Bound<'_, PyAny>) -> Option<&'static str> {
    if asks(value, "iscoroutine") {
        // A coroutine that never started runs nothing as it closes.
        let _ = value.call_method0(intern!(value.py(), "close"));
        return Some(COROUTINE);
    }
    asks(value, "isasyncgen").then_some("an async generator")
}

/// Where a line says that a `use(…)` sits: `(line 15)` in the file of the
/// test, and `(shelves.py:8)` in another file.
struct Place<'a> {
    file: Option<String>,
    shown: &'a dyn Fn(&str) -> String,
}

impl<'a> Place<'a> {
    fn of(test: &Bound<'_, PyAny>, shown: &'a dyn Fn(&str) -> String) -> Self {
        let py = test.py();
        let file = test
            .getattr(intern!(py, "__code__"))
            .and_then(|code| code.getattr(intern!(py, "co_filename")))
            .and_then(|file| file.extract())
            .ok();
        Self { file, shown }
    }

    fn of_use(&self, used: &purba_kit::Used<'_>) -> String {
        if self.file.as_deref() == Some(used.file.as_str()) {
            format!("(line {})", used.line)
        } else {
            format!("({}:{})", (self.shown)(&used.file), used.line)
        }
    }
}

/// The project error of `err`, which `what` raised, beside each line of each
/// note of `err` and the line of the frame that it came from, which `frame`
/// reads.
fn raised(what: &str, err: &PyErr, frame: &dyn Fn(&PyErr) -> Option<String>) -> Unbuilt {
    let told = purba_kit::told(err);
    let under = purba_kit::under(&told.notes, frame(err));
    Unbuilt::Raised(format!("{what} raised {}", told.text), under)
}

/// Each key of the case `cased` with its value, and each value by position of
/// it under the name of the parameter of its test at its place, read by
/// `signature`. A key keeps its own value over a value by position.
fn placed<'py>(
    signature: &Bound<'py, PyAny>,
    cased: &purba_kit::Cased<'py>,
) -> PyResult<Bound<'py, PyDict>> {
    let keys = cased.keys.copy()?;
    put_by_place(signature, &cased.test, &keys, &cased.by_place)?;
    Ok(keys)
}

/// Puts each value of `by_place` into `keys`, under the name of the parameter
/// of `function` at its place, read by `signature`, unless a key names that
/// parameter. It gives the name of each parameter that a value fills.
fn put_by_place<'py>(
    signature: &Bound<'py, PyAny>,
    function: &Bound<'py, PyAny>,
    keys: &Bound<'py, PyDict>,
    by_place: &Bound<'py, PyTuple>,
) -> PyResult<Vec<String>> {
    if by_place.is_empty() {
        return Ok(Vec::new());
    }
    let places = parameters(signature, function)?
        .into_iter()
        .filter(|(_, kind)| kind.starts_with("POSITIONAL"))
        .map(|(name, _)| name);
    let mut filled = Vec::new();
    for (name, value) in places.zip(by_place.iter()) {
        if !keys.contains(&name)? {
            keys.set_item(&name, value)?;
        }
        filled.push(name);
    }
    Ok(filled)
}

/// The name and the kind of each parameter of `function`, read by `signature`,
/// in order.
fn parameters<'py>(
    signature: &Bound<'py, PyAny>,
    function: &Bound<'py, PyAny>,
) -> PyResult<Vec<(String, String)>> {
    let py = function.py();
    let mut found = Vec::new();
    for parameter in signature
        .call1((function,))?
        .getattr(intern!(py, "parameters"))?
        .call_method0(intern!(py, "values"))?
        .try_iter()?
    {
        let parameter = parameter?;
        let kind: String = parameter
            .getattr(intern!(py, "kind"))?
            .getattr(intern!(py, "name"))?
            .extract()?;
        found.push((parameter.getattr(intern!(py, "name"))?.extract()?, kind));
    }
    Ok(found)
}

/// Each fixture that a `use(…)` with a key or a value by position sets, read
/// from the defaults of `test`, from each value of the case `given`, and from
/// each `use(…)` that those reach: in its values and in the defaults of its
/// fixture. A default that a set value replaces counts too. One `use(…)` that
/// two ways reach is one.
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
    place: &Place<'_>,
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
        if used.keys.is_some() || !used.by_place.is_empty() {
            todo.extend(used.keys.iter().flat_map(PyDictMethods::values));
            todo.extend(used.by_place.iter());
            found.push(used);
        }
    }
    let mut settings: Settings<'py> = Vec::new();
    for (at, used) in found.iter().enumerate() {
        if settings
            .iter()
            .any(|setting| setting.fixture.is(&used.fixture))
        {
            continue;
        }
        let mut places: Vec<(String, usize)> = found[at..]
            .iter()
            .filter(|other| other.fixture.is(&used.fixture))
            .map(|other| ((place.shown)(&other.file), other.line))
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
        settings.push(setting(signature, used, place)?);
    }
    Ok(settings)
}

/// What `used` sets for the whole case, and its faults: each value by
/// position, each key that its fixture does not take, and, for the class of a
/// stock, each parameter that it sets. Where `signature` cannot read the
/// fixture, it takes any key, and a value by position names no key.
fn setting<'py>(
    signature: &Bound<'py, PyAny>,
    used: &purba_kit::Used<'py>,
    place: &Place<'_>,
) -> PyResult<Setting<'py>> {
    let fixture = &used.fixture;
    let name = named(fixture);
    let at = place.of_use(used);
    let keys = match &used.keys {
        Some(keys) => keys.copy()?,
        None => PyDict::new(fixture.py()),
    };
    let read = parameters(signature, fixture).ok();
    let mut faults = Vec::new();
    let filled = match read {
        Some(_) => put_by_place(signature, fixture, &keys, &used.by_place)?,
        None => Vec::new(),
    };
    if !used.by_place.is_empty() {
        let count = used.by_place.len();
        let (values, them) = if count == 1 {
            ("value", "it")
        } else {
            ("values", "each")
        };
        let names: Vec<String> = filled.iter().map(|name| format!("{name}=…")).collect();
        faults.push(Fault {
            check: Some(VALUE_BY_POSITION),
            words: format!(
                "use({name}, …) gives {count} {values} by position; name {them}: {} {at}",
                names.join(", ")
            ),
        });
    }
    let takes_any = read
        .as_ref()
        .is_none_or(|parameters| parameters.iter().any(|(_, kind)| kind == "VAR_KEYWORD"));
    let mut set = Vec::new();
    for key in used.keys.iter().flat_map(PyDictMethods::keys) {
        let key: String = key.extract()?;
        let taken = takes_any
            || read.as_ref().is_some_and(|parameters| {
                parameters
                    .iter()
                    .any(|(parameter, kind)| *parameter == key && !kind.starts_with("VAR_"))
            });
        if taken {
            set.push(key);
        } else {
            let names: Vec<&str> = read
                .iter()
                .flatten()
                .filter(|(_, kind)| !kind.starts_with("VAR_"))
                .map(|(parameter, _)| parameter.as_str())
                .collect();
            let way = match purba_errors::either(&purba_errors::near(&key, &names)) {
                Some(near) => format!("did you mean {near}?"),
                None if names.is_empty() => format!("{name} takes no parameter"),
                None => format!("{name} takes {}", names.join(", ")),
            };
            faults.push(Fault {
                check: None,
                words: format!(
                    "use({name}, …) gives {key}, which is no parameter of {name} {at}: {way}"
                ),
            });
        }
    }
    if matches!(purba_kit::stock(fixture, true), Ok(Some(_))) {
        for name in filled {
            if !set.contains(&name) {
                set.push(name);
            }
        }
        if !set.is_empty() {
            let stock = purba_kit::qualname(fixture);
            let what = if set.len() == 1 {
                "a parameter"
            } else {
                "parameters"
            };
            let words = format!(
                "use({name}, …) sets {}, {what} of the stock {stock} {at}: give each value \
                 a stock of its own, as a subclass of {stock}",
                set.join(", ")
            );
            // Each later case gets the value of a shared stock too, so no suppression
            // reaches its fault.
            let (check, words) = if purba_kit::shares(fixture) {
                (None, format!("[{STOCK_PARAMETER_SET}] {words}"))
            } else {
                (Some(STOCK_PARAMETER_SET), words)
            };
            faults.push(Fault { check, words });
        }
    }
    Ok(Setting {
        fixture: fixture.clone(),
        keys,
        faults,
    })
}

/// The name of each function that the body of `class` defines and that is no
/// method of a base, or none when Python cannot read the body.
fn own_functions(class: &Bound<'_, PyAny>) -> Vec<String> {
    let py = class.py();
    let read = || -> PyResult<Vec<String>> {
        let isfunction = py
            .import(intern!(py, "inspect"))?
            .getattr(intern!(py, "isfunction"))?;
        let body = class.getattr(intern!(py, "__dict__"))?;
        let mut names = Vec::new();
        for name in body.try_iter()? {
            let name = name?;
            if isfunction.call1((body.get_item(&name)?,))?.is_truthy()? {
                let name: String = name.extract()?;
                if !purba_kit::is_method(&name) {
                    names.push(name);
                }
            }
        }
        Ok(names)
    };
    read().unwrap_or_default()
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

/// The walk of the fixtures of a case, before fixtures calls any of them.
struct Walk<'a, 'py> {
    signature: &'a Bound<'py, PyAny>,
    settings: &'a Settings<'py>,
    blocked: &'a [Changed],
    /// The name of the test, unless it is `async`.
    sync: Option<&'a str>,
    shown: &'a dyn Fn(&str) -> String,
    /// Each fixture, after each fixture that it names.
    order: Vec<Takes<'py>>,
    /// Each fault of the case, in the order of the walk.
    faults: Vec<Fault>,
}

impl<'py> Walk<'_, 'py> {
    /// Puts `fixture` in the order after each fixture that it names, and keeps
    /// its faults and the faults of the `use(…)` that sets it. The input
    /// `input` of the test reaches it through each fixture of `path`, beside
    /// the `use(…)` that reached each, and the `use(…)` at `at` reaches it. A
    /// cycle and a broken stock are refused, and a stock of `blocked` blocks
    /// the case.
    fn walk(
        &mut self,
        fixture: &Bound<'py, PyAny>,
        at: &At,
        input: &str,
        path: &mut Vec<(Bound<'py, PyAny>, At)>,
    ) -> Result<(), Unbuilt> {
        if self.order.iter().any(|done| done.function.is(fixture)) {
            return Ok(());
        }
        let stock = stops(self.blocked, fixture, at, path, self.sync, self.shown)?;
        let of = if path.is_empty() {
            format!("the fixture of {input}")
        } else {
            let names: Vec<String> = path.iter().map(|(on, _)| named(on)).collect();
            format!("the fixture of {input} through {}", names.join(" → "))
        };
        if let Some(words) = kind(fixture, &of, self.sync, self.shown) {
            self.faults.push(Fault { check: None, words });
        }
        let setting = self
            .settings
            .iter()
            .find(|setting| setting.fixture.is(fixture));
        if let Some(setting) = setting {
            self.faults.extend(setting.faults.iter().map(|fault| Fault {
                check: fault.check,
                words: fault.words.clone(),
            }));
        }
        let given = setting.map(|set| &set.keys);
        let mut takes = takes(self.signature, fixture, given, true, self.shown)?;
        takes.stock = stock;
        takes.of = of;
        let inner: Vec<(Bound<'py, PyAny>, At)> = takes
            .fixtures()
            .map(|(_, inner, at)| (inner.clone(), at.clone()))
            .collect();
        path.push((fixture.clone(), at.clone()));
        for (inner, at) in &inner {
            self.walk(inner, at, input, path)?;
        }
        path.pop();
        self.order.push(takes);
        Ok(())
    }
}

/// The words of `fixture` when its function yields, or is async in the test `sync`, which
/// is not, or `None`. `of` says how the line names the fixture.
fn kind(
    fixture: &Bound<'_, PyAny>,
    of: &str,
    sync: Option<&str>,
    shown: &dyn Fn(&str) -> String,
) -> Option<String> {
    let name = named(fixture);
    if let Some(test) = sync
        && asks(fixture, "iscoroutinefunction")
    {
        let at = located(def_place(fixture), shown);
        return Some(format!(
            "{name}{at}, {of}, is async, and {test} is not: make {test} async"
        ));
    }
    if !asks(fixture, "isgeneratorfunction") && !asks(fixture, "isasyncgenfunction") {
        return None;
    }
    let at = located(first_yield(fixture), shown);
    Some(format!(
        "{name}, {of}, yields{at}, and purba runs nothing after a yield: return the value, or \
         make {name} a class of Samples and Fingerprints, with the rest in {DISCARD}"
    ))
}

/// The file of the code of `function`, and the line of its first `yield`, or
/// of its `def` when the compiler dropped each `yield`.
fn first_yield(function: &Bound<'_, PyAny>) -> Option<(String, usize)> {
    let py = function.py();
    let code = function.getattr(intern!(py, "__code__")).ok()?;
    let file: String = code
        .getattr(intern!(py, "co_filename"))
        .ok()?
        .extract()
        .ok()?;
    // An `await` in an async generator is a `YIELD_VALUE` too. The compiler wraps the value
    // of each `yield` there:
    // https://docs.python.org/3.14/library/dis.html#opcode-CALL_INTRINSIC_1
    let is_async = asks(function, "isasyncgenfunction");
    let mut wrapped = false;
    let mut first: Option<usize> = None;
    for instruction in py
        .import(intern!(py, "dis"))
        .ok()?
        .call_method1(intern!(py, "get_instructions"), (&code,))
        .ok()?
        .try_iter()
        .ok()?
    {
        let instruction = instruction.ok()?;
        let opname: String = instruction
            .getattr(intern!(py, "opname"))
            .ok()?
            .extract()
            .ok()?;
        let after_wrap = std::mem::replace(
            &mut wrapped,
            instruction
                .getattr(intern!(py, "argrepr"))
                .ok()?
                .eq("INTRINSIC_ASYNC_GEN_WRAP")
                .ok()?,
        );
        if opname != "YIELD_VALUE" || is_async && !after_wrap {
            continue;
        }
        let line: Option<usize> = instruction
            .getattr(intern!(py, "positions"))
            .ok()?
            .getattr(intern!(py, "lineno"))
            .ok()?
            .extract()
            .ok()?;
        if let Some(line) = line {
            first = Some(first.map_or(line, |first| first.min(line)));
        }
    }
    let line = match first {
        Some(line) => line,
        None => code
            .getattr(intern!(py, "co_firstlineno"))
            .ok()?
            .extract()
            .ok()?,
    };
    Some((file, line))
}

/// Where the parameter `parameter` of `function` is written: the file, and the
/// line of the `def` of `function`, of the `__init__` of a class, or of a
/// class whose `__init__` Python wrote, such as a dataclass's. Also its
/// annotation as the source writes it, if it has one. A decorator that keeps
/// `__wrapped__` is looked through. `None` when no code or source names it.
fn written<'py>(
    function: &Bound<'py, PyAny>,
    parameter: &str,
) -> Option<(String, usize, Option<String>)> {
    let py = function.py();
    let inspect = py.import(intern!(py, "inspect")).ok()?;
    let unwrap = |object: &Bound<'py, PyAny>| -> Option<Bound<'py, PyAny>> {
        inspect.call_method1(intern!(py, "unwrap"), (object,)).ok()
    };
    // The file and the first line of the code of `object`, unless Python
    // wrote that code, in a file named in angle brackets such as `<string>`.
    let code = |object: &Bound<'_, PyAny>| -> Option<(String, usize)> {
        let code = object.getattr(intern!(py, "__code__")).ok()?;
        let file: String = code
            .getattr(intern!(py, "co_filename"))
            .ok()?
            .extract()
            .ok()?;
        let first: usize = code
            .getattr(intern!(py, "co_firstlineno"))
            .ok()?
            .extract()
            .ok()?;
        (!file.starts_with('<')).then_some((file, first))
    };
    let function = unwrap(function)?;
    let init = function
        .getattr(intern!(py, "__init__"))
        .ok()
        .and_then(|init| unwrap(&init))
        .and_then(|init| code(&init).map(|found| (init, found)));
    let (owner, found) = match (code(&function), init) {
        (Some(found), _) => (function, Some(found)),
        (None, Some((init, found))) => (init, Some(found)),
        (None, None) => (function, None),
    };
    let file = match &found {
        Some((file, _)) => file.clone(),
        None => inspect
            .call_method1(intern!(py, "getsourcefile"), (&owner,))
            .ok()?
            .extract()
            .ok()?,
    };
    match (source(&owner, parameter), found) {
        (Some((line, annotation)), _) => Some((file, line, annotation)),
        (None, Some((_, first))) => Some((file, first, None)),
        (None, None) => None,
    }
}

/// The line of the `def` or the `class` of `owner` in its source, below any
/// decorator, and the annotation of its parameter `parameter`, or of its field
/// `parameter` for a class, if the source writes one. `None` with no source.
fn source(owner: &Bound<'_, PyAny>, parameter: &str) -> Option<(usize, Option<String>)> {
    let py = owner.py();
    let read = || -> PyResult<Option<(usize, Option<String>)>> {
        let ast = py.import(intern!(py, "ast"))?;
        let (lines, start): (Vec<String>, usize) = py
            .import(intern!(py, "inspect"))?
            .call_method1(intern!(py, "getsourcelines"), (owner,))?
            .extract()?;
        let source = py
            .import(intern!(py, "textwrap"))?
            .call_method1(intern!(py, "dedent"), (lines.concat(),))?;
        let node = ast
            .call_method1(intern!(py, "parse"), (source,))?
            .getattr(intern!(py, "body"))?
            .get_item(0)?;
        let is = |kind: &str| -> PyResult<bool> { node.is_instance(&ast.getattr(kind)?) };
        // Each name that the source writes, beside its annotation.
        let mut named = Vec::new();
        if is("FunctionDef")? || is("AsyncFunctionDef")? {
            let arguments = node.getattr(intern!(py, "args"))?;
            for kind in ["posonlyargs", "args", "kwonlyargs"] {
                for argument in arguments.getattr(kind)?.try_iter()? {
                    let argument = argument?;
                    let name: String = argument.getattr(intern!(py, "arg"))?.extract()?;
                    named.push((name, argument.getattr(intern!(py, "annotation"))?));
                }
            }
        } else if is("ClassDef")? {
            for statement in node.getattr(intern!(py, "body"))?.try_iter()? {
                let statement = statement?;
                let target = statement.getattr(intern!(py, "target"));
                if let Ok(target) = target
                    && statement.is_instance(&ast.getattr("AnnAssign")?)?
                    && target.is_instance(&ast.getattr("Name")?)?
                {
                    let name: String = target.getattr(intern!(py, "id"))?.extract()?;
                    named.push((name, statement.getattr(intern!(py, "annotation"))?));
                }
            }
        } else {
            return Ok(None);
        }
        let annotation = match named.iter().find(|(name, _)| name == parameter) {
            Some((_, written)) if !written.is_none() => Some(
                ast.call_method1(intern!(py, "unparse"), (written,))?
                    .extract()?,
            ),
            _ => None,
        };
        let line: usize = node.getattr(intern!(py, "lineno"))?.extract()?;
        Ok(Some((start + line - 1, annotation)))
    };
    read().ok().flatten()
}

/// The line of a broken stock of `fixture`: for each fault, what breaks it,
/// where that sits in a file as `shown` gives it, and what to change, joined by
/// `; `.
fn broken_words(
    fixture: &Bound<'_, PyAny>,
    broken: &[Broken],
    sync: Option<&str>,
    shown: &dyn Fn(&str) -> String,
) -> String {
    broken
        .iter()
        .map(|fault| fault_words(fixture, fault, sync, shown))
        .collect::<Vec<_>>()
        .join("; ")
}

/// The words of one fault of a broken stock of `fixture`.
fn fault_words(
    fixture: &Bound<'_, PyAny>,
    broken: &Broken,
    sync: Option<&str>,
    shown: &dyn Fn(&str) -> String,
) -> String {
    let name = purba_kit::qualname(fixture);
    let shown_at = |place| located(place, shown);
    let method_of = |method: &str| fixture.getattr(method).ok();
    let class = shown_at(class_place(fixture));
    match broken {
        Broken::Many { bases, drop } => {
            let way = match drop {
                Some(base) => format!("drop {base}, as {name} has no method of it"),
                None if bases.len() > 2 => "drop two of them".to_owned(),
                None => "drop one of them".to_owned(),
            };
            let (last, first) = bases.split_last().expect("a stock has more than one base");
            format!(
                "{name}{class} subclasses {} and {last}: {way}",
                first.join(", ")
            )
        }
        Broken::Neither => format!(
            "{name}{class} subclasses Fingerprints, and none of Samples, Checkpoints and Shared: \
             add Samples, Checkpoints or Shared"
        ),
        Broken::Unprinted(base) => {
            let def = if fixture.hasattr(FINGERPRINT).unwrap_or(false) {
                String::new()
            } else {
                format!(" and def {FINGERPRINT}(self, value, /)")
            };
            format!(
                "[stock-without-fingerprints] {name}{class} subclasses {base:?} and no \
                 Fingerprints: add Fingerprints{def}"
            )
        }
        Broken::Unnamed if name.contains("<locals>") => {
            format!("{name}{class} is made by a function: write its class at the top of the file")
        }
        Broken::Unnamed => format!(
            "{name}{class} is not what the name {name} gives in its file: write its class at the \
             top of the file, under a name of its own"
        ),
        Broken::Lacks { base, method } => {
            let own = own_functions(fixture);
            let names: Vec<&str> = own.iter().map(String::as_str).collect();
            let near: Vec<String> = purba_errors::near(method, &names)
                .into_iter()
                .map(|near| {
                    let def = shown_at(method_of(near).as_ref().and_then(def_place));
                    format!("{near}{def}")
                })
                .collect();
            let way = purba_errors::either(&near).map_or_else(
                || format!("add def {method}{}", signature(method)),
                |near| format!("rename {near} to {method}"),
            );
            format!("{name}{class} lacks {method} of {base}: {way}")
        }
        Broken::Async(method) => {
            let def = shown_at(method_of(method).as_ref().and_then(def_place));
            gave_words(fixture, method, &def, COROUTINE, "", sync)
        }
        Broken::Yields(method) => {
            let yielded = shown_at(method_of(method).as_ref().and_then(first_yield));
            let fix = match *method {
                SAMPLE => format!("return the value, and undo it in {DISCARD}"),
                OPEN => format!("return the value, and undo it in {RESTORE}"),
                START => format!("return the value, and end it in {STOP}"),
                other => format!("make {other} a plain def"),
            };
            format!("{name}.{method} yields{yielded}: {fix}")
        }
        Broken::Unread(words) => words.clone(),
    }
}

/// The parameters of `method` of a base, as its `def` writes them.
fn signature(method: &str) -> &'static str {
    match method {
        SAMPLE | OPEN | START => "(self)",
        RESTORE => "(self, value, mark, /)",
        _ => "(self, value, /)",
    }
}

/// The file of the code of `class`, and the line of its `class` statement.
fn class_place(class: &Bound<'_, PyAny>) -> Option<(String, usize)> {
    let py = class.py();
    let inspect = py.import(intern!(py, "inspect")).ok()?;
    let file: String = inspect
        .call_method1(intern!(py, "getsourcefile"), (class,))
        .ok()?
        .extract()
        .ok()?;
    let line: usize = inspect
        .call_method1(intern!(py, "getsourcelines"), (class,))
        .ok()?
        .get_item(1)
        .ok()?
        .extract()
        .ok()?;
    Some((file, line))
}

/// ` at <file>:<line>` of `place`, the file as `shown` gives it, or nothing.
fn located(place: Option<(String, usize)>, shown: &dyn Fn(&str) -> String) -> String {
    place.map_or_else(String::new, |(file, line)| {
        format!(" at {}:{line}", shown(&file))
    })
}

/// The file of the code of `function`, and the line of its `def`.
fn def_place(function: &Bound<'_, PyAny>) -> Option<(String, usize)> {
    let py = function.py();
    let code = function.getattr(intern!(py, "__code__")).ok()?;
    let file: String = code
        .getattr(intern!(py, "co_filename"))
        .ok()?
        .extract()
        .ok()?;
    let line: usize = code
        .getattr(intern!(py, "co_firstlineno"))
        .ok()?
        .extract()
        .ok()?;
    Some((file, line))
}

/// Refuses a cycle that `fixture`, which the `use(…)` at `at` reaches, closes
/// on `path`, a `fixture` that is not callable, and a broken stock. The line of
/// a cycle names where the `use(…)` of each step sits, and the line of a broken
/// stock where its fault sits, as `shown` shows each file. A stock of `blocked`
/// blocks the case. Gives the base and the key of `fixture` when it is the class
/// of a stock.
fn stops<'py>(
    blocked: &[Changed],
    fixture: &Bound<'py, PyAny>,
    at: &At,
    path: &[(Bound<'py, PyAny>, At)],
    sync: Option<&str>,
    shown: &dyn Fn(&str) -> String,
) -> Result<Option<(Base, String)>, Unbuilt> {
    if let Some(start) = path.iter().position(|(on, _)| on.is(fixture)) {
        let steps: Vec<String> = path[start + 1..]
            .iter()
            .map(|(on, at)| (on, at))
            .chain([(fixture, at)])
            .map(|(on, (file, line))| format!("{} ({}:{line})", named(on), shown(file)))
            .collect();
        return Err(Unbuilt::Refused(format!(
            "a cycle of fixtures: {} → {}: drop one use(…) of it",
            named(&path[start].0),
            steps.join(" → ")
        )));
    }
    // A call of an object that is not callable runs no code, and gives
    // CPython's own `TypeError`.
    if !fixture.is_callable()
        && let Err(err) = fixture.call0()
    {
        return Err(err.into());
    }
    let Some(base) = purba_kit::stock(fixture, sync.is_none())
        .map_err(|broken| Unbuilt::Refused(broken_words(fixture, &broken, sync, shown)))?
    else {
        return Ok(None);
    };
    let key = key(fixture);
    if let Some(changed) = blocked.iter().find(|changed| changed.key == key) {
        return Err(Unbuilt::Blocked(changed.blocks()));
    }
    Ok(Some((base, key)))
}

/// What `function` takes from fixtures, read by `signature`. A parameter that
/// `given` names takes its value there. Any other takes the fixture of a
/// default that is a `use(…)`. A parameter whose default is a value takes
/// nothing by name, and a `*args` or a `**kwargs` takes nothing. Where `rest`
/// holds, each key of `given` that names no parameter goes by name too. The
/// line of a parameter with no default names its `def`, as `shown` shows its
/// file.
fn takes<'py>(
    signature: &Bound<'py, PyAny>,
    function: &Bound<'py, PyAny>,
    given: Option<&Bound<'py, PyDict>>,
    rest: bool,
    shown: &dyn Fn(&str) -> String,
) -> Result<Takes<'py>, Unbuilt> {
    let py = function.py();
    let mut takes = Takes {
        function: function.clone(),
        by_place: Vec::new(),
        by_name: Vec::new(),
        stock: None,
        of: String::new(),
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
            Some(Taken::Fixture(used.fixture, (used.file, used.line)))
        } else if default.is(parameter.getattr(intern!(py, "empty"))?) {
            let written = written(function, &name);
            let at = written
                .as_ref()
                .map_or_else(String::new, |(file, line, _)| {
                    format!(" at {}:{line}", shown(file))
                });
            let annotation = written
                .and_then(|(_, _, annotation)| annotation)
                .map_or_else(String::new, |annotation| format!(": {annotation}"));
            return Err(Unbuilt::Refused(format!(
                "the parameter {name} of {}{at} has no default, and purba cannot see which \
                 fixture builds it: give {name} a default, `{name}{annotation} = use(…)`, or a \
                 value",
                named(function)
            )));
        } else {
            by_place.then_some(Taken::Value(default))
        };
        match (by_place, input) {
            (true, Some(input)) => takes.by_place.push((name.clone(), input)),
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
        Taken::Fixture(fixture, _) => built
            .iter()
            .find(|(done, _)| done.is(fixture))
            .map(|(_, value)| value.clone())
            .expect("the walk builds each fixture before the function that names it"),
        Taken::Value(value) => value.clone(),
    };
    let args = PyTuple::new(py, takes.by_place.iter().map(|(_, taken)| value(taken)))?;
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

/// The key of the class of a stock: `<file>:<qualified name>`. The file is the
/// `__file__` of its module, after each symbolic link resolves, or as it is when
/// the path does not resolve. A class whose module has no `__file__`, or is not
/// in `sys.modules`, gets the name of the module in place of the file.
///
/// It reads `__file__` itself, since `inspect.getfile` runs Python code, where
/// a raise of a signal handler could land.
fn key(class: &Bound<'_, PyAny>) -> String {
    let module = || -> PyResult<String> { class.getattr("__module__")?.extract() };
    let place = file_of(class).map_or_else(
        || module().unwrap_or_default(),
        |file| file.display().to_string(),
    );
    format!("{place}:{}", purba_kit::qualname(class))
}

/// The file of the module of `class`, as [`key`] says it.
fn file_of(class: &Bound<'_, PyAny>) -> Option<PathBuf> {
    let py = class.py();
    let file: PyResult<PathBuf> = py
        .import(intern!(py, "sys"))
        .and_then(|sys| sys.getattr(intern!(py, "modules")))
        .and_then(|modules| modules.get_item(class.getattr(intern!(py, "__module__"))?))
        .and_then(|module| module.getattr(intern!(py, "__file__")))
        .and_then(|file| file.extract());
    file.ok().map(|file| file.canonicalize().unwrap_or(file))
}

impl Stocks {
    /// Keeps `stock`, the object of the stock of `base` whose key is `key`, and
    /// gives its value.
    fn open<'py>(
        &mut self,
        stock: &Bound<'py, PyAny>,
        base: Base,
        key: &str,
        undoing: &Undoing<'_>,
    ) -> Result<Bound<'py, PyAny>, Unbuilt> {
        let (shown, frame) = (&*undoing.shown, &*undoing.frame);
        let class = stock.get_type();
        let name = purba_kit::qualname(class.as_any());
        let call = |method: &str, args: Bound<'py, PyTuple>| {
            let hears = class.getattr(method).map_or(Ok(()), |function| {
                (undoing.calls)(format!("{name}.{method}"), &function)
            });
            let value = hears
                .and_then(|()| (undoing.runs)(&stock.getattr(method)?, &args, None))
                .map_err(|err| raised(&format!("{name}.{method}"), &err, frame))?;
            awaitable(&value).map_or_else(
                || Ok(value.clone()),
                |gave| {
                    let at = method_at(class.as_any(), method, shown);
                    let sync = undoing.sync.as_deref();
                    let words = gave_words(class.as_any(), method, &at, gave, "", sync);
                    Err(Unbuilt::Refused(words))
                },
            )
        };
        let py = stock.py();
        let (value, mark) = match base {
            Base::Shared => unreachable!("a process that runs no test holds a shared stock"),
            Base::Samples => (call(SAMPLE, PyTuple::empty(py))?, None),
            Base::Checkpoints => {
                (undoing.holds)(Held::Opens(Changed {
                    key: key.to_owned(),
                    name: name.clone(),
                    unchecked: true,
                    case: String::new(),
                }));
                let value = call(OPEN, PyTuple::empty(py))?;
                let first = call(FINGERPRINT, PyTuple::new(py, [&value])?)?;
                let mark = call(CHECKPOINT, PyTuple::new(py, [&value])?)?;
                let key = key.to_owned();
                (value, Some((mark.unbind(), first.unbind(), key)))
            }
        };
        self.0.push(Stock {
            object: stock.clone().unbind(),
            value: value.clone().unbind(),
            mark,
            pid: std::process::id(),
        });
        Ok(value)
    }

    /// Undoes each stock in the reverse order of its build: `discard` for a
    /// `Samples` stock, and `restore` for a `Checkpoints` stock. When `check`
    /// holds, it takes the fingerprint after each `restore` before the next
    /// undo, also after a `restore` that raised, and compares it with the one
    /// taken as the case opened the stock. The line of a changed stock names
    /// where `restore` sits, the file as `undoing` shows it. A fingerprint that
    /// raises leaves its stock unchecked.
    ///
    /// It calls no method of a stock that another process built, such as the
    /// stock that the child of a fork holds a copy of.
    ///
    /// An interrupt stops the method that it lands in alone.
    #[must_use]
    pub fn undo(self, py: Python<'_>, check: bool, undoing: &Undoing<'_>) -> Undone {
        let mut undone = Undone::default();
        let own = std::process::id();
        for Stock {
            object,
            value,
            mark,
            pid,
        } in self.0.into_iter().rev()
        {
            if pid != own {
                continue;
            }
            let stock = object.bind(py);
            let value = value.bind(py);
            let class = stock.get_type();
            let name = purba_kit::qualname(class.as_any());
            let Some((mark, first, key)) = mark else {
                let _ = undone.call(stock, DISCARD, &[value], "", undoing);
                continue;
            };
            let _ = undone.call(stock, RESTORE, &[value, mark.bind(py)], "", undoing);
            if !check {
                continue;
            }
            let after = format!(" after {RESTORE}");
            let taken = undone.call(stock, FINGERPRINT, &[value], &after, undoing);
            let second = match taken {
                Ok(second) => second,
                Err(kept) => {
                    if kept {
                        undone.changed.push(Changed {
                            key,
                            name,
                            unchecked: true,
                            case: String::new(),
                        });
                    }
                    continue;
                }
            };
            let first = first.bind(py);
            if differ(first, &second) {
                undone.errors.push((
                    Some("stock-left-changed"),
                    format!(
                        "{name} after {RESTORE}{}",
                        method_at(class.as_any(), RESTORE, &*undoing.shown)
                    ),
                    Some(format!(
                        "expected  {}\nreading   {}",
                        one_line(&repr_of(first)),
                        one_line(&repr_of(&second))
                    )),
                ));
                undone.changed.push(Changed {
                    key,
                    name,
                    unchecked: false,
                    case: String::new(),
                });
            } else {
                (undoing.holds)(Held::Undid(key));
            }
        }
        undone
    }

    /// The object and the value of each stock, for the fingerprints around a
    /// reading.
    #[must_use]
    pub fn watched(&self, py: Python<'_>) -> Watched {
        let pair = |stock: &Stock| (stock.object.clone_ref(py), stock.value.clone_ref(py));
        Watched(self.0.iter().map(pair).collect())
    }
}

/// The words of a fingerprint that raised or gave a coroutine, and the lines under
/// them.
pub type Raised = (String, Option<String>);

/// The object and the value of each stock of a case, in the order of its build.
pub struct Watched(Vec<(Py<PyAny>, Py<PyAny>)>);

impl Watched {
    /// How many stocks it holds.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether it holds no stock.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether the fingerprint of the stock at `index` is a coroutine function.
    #[must_use]
    pub fn is_async(&self, py: Python<'_>, index: usize) -> bool {
        self.0[index]
            .0
            .bind(py)
            .getattr(FINGERPRINT)
            .is_ok_and(|print| asks(&print, "iscoroutinefunction"))
    }

    /// Calls the fingerprint of the stock at `index`, and gives what it gave.
    ///
    /// # Errors
    ///
    /// The raise of the fingerprint, or of `undoing.calls`.
    pub fn starts<'py>(
        &self,
        py: Python<'py>,
        index: usize,
        undoing: &Undoing<'_>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let (object, value) = &self.0[index];
        let stock = object.bind(py);
        let class = stock.get_type();
        let name = purba_kit::qualname(class.as_any());
        hears(class.as_any(), &name, FINGERPRINT, undoing)?;
        let args = PyTuple::new(py, [value])?;
        (undoing.runs)(&stock.getattr(FINGERPRINT)?, &args, None)
    }

    /// The fingerprint of the stock at `index`, from what [`Self::starts`] gave, or the words
    /// of its raise or of the coroutine that it gave. `kept` says whether purba's signal
    /// handler had kept an interrupt before the call.
    ///
    /// # Errors
    ///
    /// A raise that belongs to the test: the first interrupt, a raise of a signal handler, or
    /// the cancel of the test's task.
    pub fn ends(
        &self,
        py: Python<'_>,
        index: usize,
        gave: PyResult<Bound<'_, PyAny>>,
        kept: bool,
        undoing: &Undoing<'_>,
    ) -> PyResult<Result<Py<PyAny>, Raised>> {
        let stock = self.0[index].0.bind(py);
        match print_of(stock, FINGERPRINT, gave, "", kept, undoing) {
            Ok(print) => Ok(Ok(print.unbind())),
            Err(Lost::Interrupt(err)) => Err(err),
            Err(Lost::Raised(_, Some(err)))
                if purba_kit::of_a_handler(py, &err) || purba_kit::is_cancel(py, &err) =>
            {
                Err(err)
            }
            Err(Lost::Raised(raised, _)) => Ok(Err(raised)),
        }
    }

    /// The name of the first stock whose fingerprint of `after` differs from its
    /// fingerprint of `before`, and the text of the two. As after a `restore`, two
    /// whose `!=` raises count as changed.
    ///
    /// # Errors
    ///
    /// As for [`Watched::ends`].
    pub fn changed(
        &self,
        py: Python<'_>,
        before: &[Py<PyAny>],
        after: &[Py<PyAny>],
        undoing: &Undoing<'_>,
    ) -> PyResult<Option<(String, String, String)>> {
        for ((object, _), (before, after)) in self.0.iter().zip(before.iter().zip(after)) {
            let (before, after) = (before.bind(py), after.bind(py));
            let class = object.bind(py).get_type();
            let name = purba_kit::qualname(class.as_any());
            hears(class.as_any(), &name, FINGERPRINT, undoing)?;
            if owned(py, undoing, || after.ne(before))?.unwrap_or(true) {
                let (first, second) = (shown(before, undoing)?, shown(after, undoing)?);
                return Ok(Some((name, first, second)));
            }
        }
        Ok(None)
    }
}

/// What `run` gave, or the raise that is the stock's own.
///
/// # Errors
///
/// As for [`Watched::ends`].
fn owned<T>(
    py: Python<'_>,
    undoing: &Undoing<'_>,
    run: impl FnOnce() -> PyResult<T>,
) -> PyResult<PyResult<T>> {
    let kept = (undoing.kept)();
    match run() {
        Err(err) if interrupted(py, &err, kept, undoing) || purba_kit::of_a_handler(py, &err) => {
            Err(err)
        }
        gave => Ok(gave),
    }
}

/// Whether `err` is the `KeyboardInterrupt` of the first interrupt, which purba's
/// signal handler kept during the call. `kept` says whether it held one before.
fn interrupted(py: Python<'_>, err: &PyErr, kept: bool, undoing: &Undoing<'_>) -> bool {
    err.is_instance_of::<PyKeyboardInterrupt>(py) && !kept && (undoing.kept)()
}

/// The `repr` of the fingerprint `print` on one line, or else its text.
///
/// # Errors
///
/// As for [`Watched::ends`].
fn shown(print: &Bound<'_, PyAny>, undoing: &Undoing<'_>) -> PyResult<String> {
    let py = print.py();
    let text = match owned(py, undoing, || print.repr())? {
        Err(_) => owned(py, undoing, || print.str())?,
        repr => repr,
    };
    Ok(text.map_or_else(
        |_| {
            let class = purba_kit::qualname(print.get_type().as_any());
            format!("<unprintable {class} object>")
        },
        |text| one_line(&purba_kit::plain(&text)),
    ))
}

/// Whether the fingerprint `second` differs from the `first`.
// shortcut: two fingerprints whose `!=` raises count as changed; name the raise once a
// tester meets one.
fn differ(first: &Bound<'_, PyAny>, second: &Bound<'_, PyAny>) -> bool {
    second.ne(first).unwrap_or(true)
}

impl Undone {
    /// Gives what [`called`] gives. It keeps the words of a raise or of a
    /// coroutine, and gives `Err(true)`. For the first interrupt it keeps
    /// nothing, and gives `Err(false)`.
    fn call<'py>(
        &mut self,
        stock: &Bound<'py, PyAny>,
        method: &str,
        args: &[&Bound<'py, PyAny>],
        after: &str,
        undoing: &Undoing<'_>,
    ) -> Result<Bound<'py, PyAny>, bool> {
        called(stock, method, args, after, undoing).map_err(|lost| match lost {
            Lost::Interrupt(_) => false,
            Lost::Raised((words, under), _) => {
                self.errors.push((None, words, under));
                true
            }
        })
    }
}

/// Says to `undoing` that code of `method` of `class` runs next, which a line names as
/// `<name>.<method>`.
fn hears(
    class: &Bound<'_, PyAny>,
    name: &str,
    method: &str,
    undoing: &Undoing<'_>,
) -> PyResult<()> {
    class.getattr(method).map_or(Ok(()), |function| {
        (undoing.calls)(format!("{name}.{method}"), &function)
    })
}

/// Why a method of a stock gave no value.
enum Lost {
    /// The first interrupt, as [`interrupted`] says.
    Interrupt(PyErr),
    /// It raised, or gave a coroutine or an async generator, which is no raise.
    Raised(Raised, Option<PyErr>),
}

/// Calls `method` of `stock` with `args`, and gives what it returned. The words of
/// a raise are `<name>.<method> raised <exception>`, where `<name>` is the
/// qualified name of its class, then `after`, beside the line of the frame that
/// raised. The words of a coroutine or an async generator name where `method`
/// sits, the file as `undoing` shows it.
fn called<'py>(
    stock: &Bound<'py, PyAny>,
    method: &str,
    args: &[&Bound<'py, PyAny>],
    after: &str,
    undoing: &Undoing<'_>,
) -> Result<Bound<'py, PyAny>, Lost> {
    let class = stock.get_type();
    let name = purba_kit::qualname(class.as_any());
    let kept = (undoing.kept)();
    let gave = hears(class.as_any(), &name, method, undoing).and_then(|()| {
        let args = PyTuple::new(stock.py(), args)?;
        (undoing.runs)(&stock.getattr(method)?, &args, None)
    });
    print_of(stock, method, gave, after, kept, undoing)
}

/// What [`called`] gives, from what `method` of `stock` gave.
fn print_of<'py>(
    stock: &Bound<'py, PyAny>,
    method: &str,
    gave: PyResult<Bound<'py, PyAny>>,
    after: &str,
    kept: bool,
    undoing: &Undoing<'_>,
) -> Result<Bound<'py, PyAny>, Lost> {
    let class = stock.get_type();
    let name = purba_kit::qualname(class.as_any());
    let value = gave.map_err(|err| {
        if interrupted(stock.py(), &err, kept, undoing) {
            return Lost::Interrupt(err);
        }
        // An exception with no message ends in `: `, as `KeyboardInterrupt: `.
        let told = purba_kit::told(&err);
        let words = format!("{name}.{method} raised {}{after}", told.text.trim_end());
        let under = purba_kit::under(&told.notes, (undoing.frame)(&err));
        Lost::Raised((words, under), Some(err))
    })?;
    if let Some(gave) = awaitable(&value) {
        let at = method_at(class.as_any(), method, &*undoing.shown);
        let sync = undoing.sync.as_deref();
        let words = gave_words(class.as_any(), method, &at, gave, after, sync);
        return Err(Lost::Raised((words, None), None));
    }
    Ok(value)
}

/// The words of `method` of the stock `class`, which sits `at`, and gave `gave`,
/// a coroutine or an async generator, then `after`, and what to change. `sync` names the
/// test, unless it is `async`.
fn gave_words(
    class: &Bound<'_, PyAny>,
    method: &str,
    at: &str,
    gave: &str,
    after: &str,
    sync: Option<&str>,
) -> String {
    let is_async = || {
        let function = class.getattr(method);
        function.is_ok_and(|function| asks(&function, "iscoroutinefunction"))
    };
    let fix = match (gave, sync, method) {
        (COROUTINE, ..) if purba_kit::shares(class) => {
            format!(": make {method} a plain def, which can call asyncio.run")
        }
        (COROUTINE, Some(test), _) => {
            format!(", and {test} is not async: make {test} async")
        }
        (COROUTINE, None, _) if is_async() => format!(": await the coroutine in {method}"),
        (COROUTINE, None, _) => format!(": make {method} async, and await the coroutine"),
        (_, _, DISCARD | RESTORE | STOP) => {
            format!(": make {method} do its work with no async generator")
        }
        _ => format!(": make {method} return the value"),
    };
    let name = purba_kit::qualname(class);
    format!("{name}.{method}{at} gave {gave}{after}{fix}")
}

/// ` at <file>:<line>` of the `def` of `method` of `class`, the file as
/// `shown` gives it, or nothing when `method` has no code of its own.
fn method_at(class: &Bound<'_, PyAny>, method: &str, shown: &dyn Fn(&str) -> String) -> String {
    located(
        class.getattr(method).ok().as_ref().and_then(def_place),
        shown,
    )
}

/// The `repr` of a fingerprint, or else its text.
fn repr_of(value: &Bound<'_, PyAny>) -> String {
    value
        .repr()
        .map_or_else(|_| value.to_string(), |repr| repr.to_string())
}

/// `text` on one line, as a failed `==` prints a value: each line of it,
/// trimmed, joined by a space.
fn one_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
