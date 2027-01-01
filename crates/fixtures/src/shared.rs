//! A stock that the cases of a run share.
//!
//! The walk of a case lists each one that the case takes, as a [`Want`]. A process that runs
//! no test holds the stock, as [`Shared`], and the case gets a copy of its value, which
//! crosses as a pickle.
//!
//! `docs/decisions/the-cases-of-a-run-can-share-one-stock.md`

use purba_kit::{Base, FINGERPRINT, START, STOP};
use pyo3::types::{PyAnyMethods, PyDictMethods, PyListMethods, PyTuple};
use pyo3::{Bound, Py, PyAny, PyResult, Python, intern};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::{
    Fault, Raised, STOCK_PARAMETER_SET, Settings, Takes, Unbuilt, Undoing, Undone, Walk, awaitable,
    differ, gave_words, made, method_at, named, one_line, raised, repr_of, settings,
};

/// The pickle of the value of each shared stock that a case takes, by its key.
pub type Values = Vec<(String, Vec<u8>)>;

/// A shared stock that a case takes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Want {
    /// The key of the stock, as [`crate::Changed`] has it.
    pub key: String,
    /// The qualified name of its class.
    pub name: String,
    /// The module of its class, by its name and its file.
    pub module: String,
    pub file: Option<PathBuf>,
    /// The key of each shared stock that it takes itself.
    pub needs: Vec<String>,
    /// The key of each stock of one case that sits on it.
    pub holds: Vec<String>,
}

/// The first fingerprint of a start, which purba compares with that of a new start.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Print {
    /// Its pickle, or `None` when it has none. Its text stands for it then.
    pickle: Option<Vec<u8>>,
    text: String,
}

/// Each of `order` that `takes` reaches through its `use(…)`. Without `deep`, the walk stops
/// at a shared stock, since the process of a case builds nothing below one.
pub(crate) fn reached<'t, 'py>(
    order: &'t [Takes<'py>],
    takes: &'t Takes<'py>,
    deep: bool,
) -> Vec<&'t Takes<'py>> {
    let mut found: Vec<&Takes<'py>> = Vec::new();
    let mut todo = vec![takes];
    while let Some(at) = todo.pop() {
        for (_, fixture, _) in at.fixtures() {
            let Some(inner) = order.iter().find(|inner| inner.function.is(fixture)) else {
                continue;
            };
            if found.iter().any(|done| done.function.is(fixture)) {
                continue;
            }
            found.push(inner);
            if deep || !is_shared(inner) {
                todo.push(inner);
            }
        }
    }
    found
}

pub(crate) const fn is_shared(takes: &Takes<'_>) -> bool {
    matches!(takes.stock, Some((Base::Shared, _)))
}

/// Each shared stock of `order`, each after each one that it takes itself. It adds to
/// `faults` each value that `set`, the settings of the case, gives below such a stock.
///
/// # Errors
///
/// The words name a shared stock that takes a stock of one case.
pub(crate) fn wants<'py>(
    signature: &Bound<'py, PyAny>,
    order: &[Takes<'py>],
    set: &Settings<'py>,
    faults: &mut Vec<Fault>,
    undoing: &Undoing<'_>,
) -> Result<Vec<Want>, Unbuilt> {
    let mut wants: Vec<Want> = Vec::new();
    for takes in order {
        let below = reached(order, takes, true);
        let key = match &takes.stock {
            Some((Base::Shared, key)) => key,
            Some((_, key)) => {
                for under in below.iter().filter(|under| is_shared(under)) {
                    let want = wants
                        .iter_mut()
                        .find(|want| Some(&want.key) == key_of(under));
                    want.expect("the order holds each stock after those that it takes")
                        .holds
                        .push(key.clone());
                }
                continue;
            }
            None => continue,
        };
        let class = &takes.function;
        let name = named(class);
        if let Some(own) = below
            .iter()
            .find(|under| matches!(under.stock, Some((base, _)) if base != Base::Shared))
        {
            return Err(Unbuilt::Refused(format!(
                "{name}, which the cases of a run share, takes {}, a stock of one case: give \
                 {name} a value that outlives a case",
                named(&own.function)
            )));
        }
        let place = crate::Place::of(class, &*undoing.shown);
        let own = settings(signature, class, None, &name, &place)?;
        for setting in set {
            let here = |under: &&Takes<'_>| under.function.is(&setting.fixture);
            if below.iter().any(here)
                && !own.iter().any(|own| own.fixture.is(&setting.fixture))
                && purba_kit::stock(&setting.fixture, true).is_ok_and(|stock| stock.is_none())
            {
                let keys: Vec<String> = setting
                    .keys
                    .keys()
                    .iter()
                    .map(|key| key.to_string())
                    .collect();
                let fixture = named(&setting.fixture);
                faults.push(Fault {
                    check: None,
                    words: format!(
                        "[{STOCK_PARAMETER_SET}] use({fixture}, …) sets {} of {fixture}, which \
                         {name} takes, and the cases of a run share {name}: give the case a \
                         fixture of its own",
                        keys.join(", ")
                    ),
                });
            }
        }
        wants.push(Want {
            key: key.clone(),
            name: purba_kit::qualname(class),
            module: class
                .getattr(intern!(class.py(), "__module__"))
                .and_then(|module| module.extract())
                .unwrap_or_default(),
            file: crate::file_of(class),
            needs: below
                .iter()
                .filter(|under| is_shared(under))
                .filter_map(|under| key_of(under).cloned())
                .collect(),
            holds: Vec::new(),
        });
    }
    Ok(wants)
}

fn key_of<'t>(takes: &'t Takes<'_>) -> Option<&'t String> {
    takes.stock.as_ref().map(|(_, key)| key)
}

/// The value of the shared stock `takes`, from `values`.
pub(crate) fn value<'py>(
    takes: &Takes<'py>,
    values: &Values,
) -> Result<Bound<'py, PyAny>, Unbuilt> {
    let pickle = values
        .iter()
        .find(|(key, _)| Some(key) == key_of(takes))
        .map(|(_, pickle)| pickle)
        .expect("purba gives a value for each shared stock that the walk found");
    let name = purba_kit::qualname(&takes.function);
    unpickled(takes.function.py(), pickle).map_err(|err| {
        Unbuilt::Refused(format!(
            "the value that {name}.{START} gave does not reach the process of the case: {}; give \
             an address, and let each case connect",
            purba_kit::told(&err).text
        ))
    })
}

fn pickled(value: &Bound<'_, PyAny>) -> PyResult<Vec<u8>> {
    let pickle = value.py().import("pickle")?;
    pickle.call_method1("dumps", (value,))?.extract()
}

fn unpickled<'py>(py: Python<'py>, pickle: &[u8]) -> PyResult<Bound<'py, PyAny>> {
    py.import("pickle")?.call_method1("loads", (pickle,))
}

/// What a fingerprint gives beside the first one of its start.
pub enum Compared {
    Same,
    /// The text of the first one, and of this one.
    Differs(String, String),
    Raised(Raised),
}

/// A shared stock, in the process that holds it.
pub struct Shared {
    stock: Py<PyAny>,
    value: Py<PyAny>,
    first: Option<Py<PyAny>>,
}

impl Shared {
    /// Starts the stock of `class`, with the `values` of the shared stocks that it takes.
    /// Gives the pickle of its value, or why no case can take it. The caller stops a stock
    /// that comes back either way.
    pub fn start(
        class: &Bound<'_, PyAny>,
        values: &Values,
        undoing: &Undoing<'_>,
    ) -> (Option<Self>, Result<Vec<u8>, Raised>) {
        let mut started = None;
        let gave = Self::starts(class, values, undoing, &mut started);
        (started, gave.map_err(told))
    }

    fn starts(
        class: &Bound<'_, PyAny>,
        values: &Values,
        undoing: &Undoing<'_>,
        started: &mut Option<Self>,
    ) -> Result<Vec<u8>, Unbuilt> {
        let py = class.py();
        let signature = py.import("inspect")?.getattr("signature")?;
        let name = purba_kit::qualname(class);
        let place = crate::Place::of(class, &*undoing.shown);
        let settings = settings(&signature, class, None, &name, &place)?;
        let mut walk = Walk {
            signature: &signature,
            settings: &settings,
            blocked: &[],
            sync: None,
            shown: &*undoing.shown,
            order: Vec::new(),
            faults: Vec::new(),
        };
        walk.walk(class, &(String::new(), 0), "the run", &mut Vec::new())?;
        let order = walk.order;
        let own = order.last().expect("the walk ends in the class");
        let needed = reached(&order, own, false);
        let mut built = Vec::new();
        for takes in &order {
            let of_class = takes.function.is(class);
            if !of_class && !needed.iter().any(|need| need.function.is(&takes.function)) {
                continue;
            }
            let value = if is_shared(takes) && !of_class {
                value(takes, values)?
            } else {
                made(takes, &built, undoing)?
            };
            built.push((takes.function.clone(), value));
        }
        let (_, stock) = built.pop().expect("the order ends in the class");
        let value = (undoing.runs)(&stock.getattr(START)?, &PyTuple::empty(py), None)
            .map_err(|err| raised(&format!("{name}.{START}"), &err, &*undoing.frame))?;
        *started = Some(Self {
            stock: stock.unbind(),
            value: value.clone().unbind(),
            first: None,
        });
        if let Some(gave) = awaitable(&value) {
            let at = method_at(class, START, &*undoing.shown);
            return Err(Unbuilt::Refused(gave_words(
                class, START, &at, gave, "", None,
            )));
        }
        pickled(&value).map_err(|err| {
            Unbuilt::Refused(format!(
                "{name}.{START} gave a {}, which cannot reach the process of a case: {}; give an \
                 address, and let each case connect",
                named(value.get_type().as_any()),
                purba_kit::told(&err).text
            ))
        })
    }

    /// Takes the first fingerprint of this start. Gives it, and its text beside that of
    /// `was`, the first one of the first start, when the two differ.
    ///
    /// # Errors
    ///
    /// The fingerprint raised, or gave a coroutine.
    pub fn first(
        &mut self,
        py: Python<'_>,
        was: Option<&Print>,
        undoing: &Undoing<'_>,
    ) -> Result<(Print, Option<(String, String)>), Raised> {
        let first = self.print(py, undoing)?;
        let text = one_line(&repr_of(&first));
        let differs = was.filter(|was| {
            let pickle = was.pickle.as_ref();
            let value = pickle.and_then(|pickle| unpickled(py, pickle).ok());
            value.map_or(was.text != text, |was| differ(&was, &first))
        });
        let differs = differs.map(|was| (was.text.clone(), text.clone()));
        let print = Print {
            pickle: pickled(&first).ok(),
            text,
        };
        self.first = Some(first.unbind());
        Ok((print, differs))
    }

    /// Takes a fingerprint, and compares it with the first one.
    #[must_use]
    pub fn compare(&self, py: Python<'_>, undoing: &Undoing<'_>) -> Compared {
        let now = match self.print(py, undoing) {
            Ok(now) => now,
            Err(raised) => return Compared::Raised(raised),
        };
        match self.first.as_ref().map(|first| first.bind(py)) {
            Some(first) if differ(first, &now) => {
                Compared::Differs(one_line(&repr_of(first)), one_line(&repr_of(&now)))
            }
            _ => Compared::Same,
        }
    }

    fn print<'py>(
        &self,
        py: Python<'py>,
        undoing: &Undoing<'_>,
    ) -> Result<Bound<'py, PyAny>, Raised> {
        let mut undone = Undone::default();
        undone
            .call(
                self.stock.bind(py),
                FINGERPRINT,
                &[self.value.bind(py)],
                "",
                undoing,
            )
            .map_err(|_| {
                let error = undone.errors.pop();
                error.map_or_else(
                    || ("interrupted".to_owned(), None),
                    |(_, words, rows)| (words, rows),
                )
            })
    }

    /// Stops the stock, and gives what `stop` raised.
    #[must_use]
    pub fn stop(self, py: Python<'_>, undoing: &Undoing<'_>) -> Option<Raised> {
        let mut undone = Undone::default();
        let _ = undone.call(
            self.stock.bind(py),
            STOP,
            &[self.value.bind(py)],
            "",
            undoing,
        );
        undone.errors.pop().map(|(_, words, rows)| (words, rows))
    }
}

fn told(unbuilt: Unbuilt) -> Raised {
    match unbuilt {
        Unbuilt::Raised(words, rows) => (words, rows),
        Unbuilt::Refused(words) | Unbuilt::Blocked(words) => (words, None),
    }
}
