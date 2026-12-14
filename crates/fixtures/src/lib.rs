//! Fixtures: builds the inputs that a test names, each through the fixture
//! that its `use(…)` names, or from the value that its case gives.

use pyo3::types::{PyAnyMethods, PyDict, PyDictMethods, PyTuple};
use pyo3::{Bound, PyAny, PyErr, PyResult, intern};

/// The inputs of one test: the values that it takes by place, then by name.
pub struct Inputs<'py> {
    /// The values that the test takes by place, in order.
    pub args: Bound<'py, PyTuple>,
    /// The values that the test takes by name.
    pub kwargs: Bound<'py, PyDict>,
}

/// Why fixtures gives a test no inputs: the words of a project error of the
/// test.
pub struct Unbuilt(pub String);

impl From<PyErr> for Unbuilt {
    fn from(err: PyErr) -> Self {
        Self(err.to_string())
    }
}

/// What a function, the test or a fixture, takes from fixtures.
struct Takes<'py> {
    function: Bound<'py, PyAny>,
    /// Each value that it takes by place, in order.
    by_place: Vec<Taken<'py>>,
    /// The name of each parameter that it takes by name, and its value.
    by_name: Vec<(String, Taken<'py>)>,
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
/// each once, each after the fixtures that it names. `shown` gives the name of
/// a file as a line shows it.
///
/// # Errors
///
/// The words name an object of the case that `case` did not give for `test`,
/// two `use(…)` that set the parameters of one fixture, a parameter with no
/// default, a cycle of fixtures, or a fixture that is not callable, before
/// fixtures calls any fixture. Or they name a fixture that raised, and its
/// raise.
pub fn inputs<'py>(
    test: &Bound<'py, PyAny>,
    case: Option<(&str, &Bound<'py, PyAny>)>,
    shown: &dyn Fn(&str) -> String,
) -> Result<Inputs<'py>, Unbuilt> {
    let py = test.py();
    let signature = py
        .import(intern!(py, "inspect"))?
        .getattr(intern!(py, "signature"))?;
    let given = match case {
        None => None,
        Some((name, object)) => match purba_kit::cased(object) {
            Some((of, keys)) if of.is(test) => Some(keys),
            _ => {
                return Err(Unbuilt(format!("{name} is no case(…) of {}", named(test))));
            }
        },
    };
    let subject = case.map_or_else(|| named(test), |(name, _)| name.to_owned());
    let settings = settings(&signature, test, given.as_ref(), &subject, shown)?;
    let wants = takes(&signature, test, given.as_ref(), false)?;
    let mut order = Vec::new();
    for fixture in wants.fixtures() {
        walk(&signature, &settings, fixture, &mut Vec::new(), &mut order)?;
    }
    let mut built = Vec::new();
    for takes in &order {
        let (args, kwargs) = arguments(takes, &built)?;
        let value = takes
            .function
            .call(&args, Some(&kwargs))
            .map_err(|err| Unbuilt(format!("{} raised {err}", named(&takes.function))))?;
        built.push((takes.function.clone(), value));
    }
    let (args, kwargs) = arguments(&wants, &built)?;
    Ok(Inputs { args, kwargs })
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
            return Err(Unbuilt(format!(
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
/// the fixtures on the way to it.
fn walk<'py>(
    signature: &Bound<'py, PyAny>,
    settings: &Settings<'py>,
    fixture: &Bound<'py, PyAny>,
    path: &mut Vec<Bound<'py, PyAny>>,
    order: &mut Vec<Takes<'py>>,
) -> Result<(), Unbuilt> {
    if order.iter().any(|done| done.function.is(fixture)) {
        return Ok(());
    }
    if let Some(start) = path.iter().position(|on| on.is(fixture)) {
        let names: Vec<String> = path[start..].iter().chain([fixture]).map(named).collect();
        return Err(Unbuilt(format!(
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
    let set = settings
        .iter()
        .find(|(set, _)| set.is(fixture))
        .map(|(_, keys)| keys);
    let takes = takes(signature, fixture, set, true)?;
    path.push(fixture.clone());
    for inner in takes.fixtures() {
        walk(signature, settings, inner, path, order)?;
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
            return Err(Unbuilt(format!(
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
