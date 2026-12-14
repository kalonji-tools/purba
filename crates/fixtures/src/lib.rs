//! Fixtures: builds the inputs that a test names, each through the fixture
//! that its `use(…)` names.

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
    /// The name of each parameter that it takes by name, and its fixture.
    by_name: Vec<(String, Bound<'py, PyAny>)>,
}

/// A value that a function takes by place.
enum Taken<'py> {
    /// The value of this fixture.
    Fixture(Bound<'py, PyAny>),
    /// The parameter's own default.
    Default(Bound<'py, PyAny>),
}

impl<'py> Takes<'py> {
    /// Each fixture that the function names, in the order of its parameters.
    fn fixtures(&self) -> impl Iterator<Item = &Bound<'py, PyAny>> {
        self.by_place
            .iter()
            .filter_map(|taken| match taken {
                Taken::Fixture(fixture) => Some(fixture),
                Taken::Default(_) => None,
            })
            .chain(self.by_name.iter().map(|(_, fixture)| fixture))
    }
}

/// The inputs of `test`: the value of each fixture that a `use(…)` in a
/// default of `test` names. Fixtures first walks each fixture, then calls each
/// once, each after the fixtures that it names.
///
/// # Errors
///
/// The words name a parameter of a fixture with no default, a cycle of
/// fixtures, or a fixture that is not callable, before fixtures calls any
/// fixture. Or they name a fixture that raised, and its raise.
pub fn inputs<'py>(test: &Bound<'py, PyAny>) -> Result<Inputs<'py>, Unbuilt> {
    let py = test.py();
    let signature = py
        .import(intern!(py, "inspect"))?
        .getattr(intern!(py, "signature"))?;
    let wants = takes(&signature, test)?;
    let mut order = Vec::new();
    for fixture in wants.fixtures() {
        walk(&signature, fixture, &mut Vec::new(), &mut order)?;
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

/// Puts `fixture` in `order` after each fixture that it names. `path` holds
/// the fixtures on the way to it.
fn walk<'py>(
    signature: &Bound<'py, PyAny>,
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
    let takes = takes(signature, fixture)?;
    path.push(fixture.clone());
    for inner in takes.fixtures() {
        walk(signature, inner, path, order)?;
    }
    path.pop();
    order.push(takes);
    Ok(())
}

/// What `function` takes from fixtures, read by `signature`. A parameter whose
/// default is a value takes nothing by name, and a `*args` or a `**kwargs`
/// takes nothing.
fn takes<'py>(
    signature: &Bound<'py, PyAny>,
    function: &Bound<'py, PyAny>,
) -> Result<Takes<'py>, Unbuilt> {
    let py = function.py();
    let mut takes = Takes {
        function: function.clone(),
        by_place: Vec::new(),
        by_name: Vec::new(),
    };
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
        let fixture = purba_kit::used(&default);
        if fixture.is_none() && default.is(parameter.getattr(intern!(py, "empty"))?) {
            return Err(Unbuilt(format!(
                "the parameter {name} of {} has no default, \
                 and purba cannot see which fixture builds it",
                named(function)
            )));
        }
        match (kind == "POSITIONAL_ONLY", fixture) {
            (true, Some(fixture)) => takes.by_place.push(Taken::Fixture(fixture)),
            (true, None) => takes.by_place.push(Taken::Default(default)),
            (false, Some(fixture)) => takes.by_name.push((name, fixture)),
            (false, None) => {}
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
    let value = |fixture: &Bound<'py, PyAny>| {
        built
            .iter()
            .find(|(done, _)| done.is(fixture))
            .map(|(_, value)| value.clone())
            .expect("the walk builds each fixture before the function that names it")
    };
    let args = PyTuple::new(
        py,
        takes.by_place.iter().map(|taken| match taken {
            Taken::Fixture(fixture) => value(fixture),
            Taken::Default(default) => default.clone(),
        }),
    )?;
    let kwargs = PyDict::new(py);
    for (name, fixture) in &takes.by_name {
        kwargs.set_item(name, value(fixture))?;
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
