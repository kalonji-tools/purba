//! PROTOTYPE (#1906), throwaway: which generators purba seeds.
//!
//! `PURBA_PROTO_SEED` picks the candidate:
//! - `seed`: `random` only, as the record says. It is the control;
//! - `name`: also the generator of numpy, Faker, factory_boy and model_bakery;
//! - `feed`: numpy by name, and a seed for each `random.Random` and each
//!   generator of numpy that asks for none.
//!
//! `PURBA_PROTO_GIVEN=own` keeps a seed only when the test module's own code
//! gave it as it loaded. By default, a seed that a library gave stays too.
//! `PURBA_PROTO_DREW` names a file that gets a line for each case: what it drew from.
//! The work is in `proto_seeds.py`.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use std::io::Write as _;

use pyo3::sync::PyOnceLock;
use pyo3::types::{PyAnyMethods, PyDict, PyDictMethods};
use pyo3::{Bound, Py, PyAny, Python};

use crate::fork::{key, mode};

static NAMES: PyOnceLock<Py<PyDict>> = PyOnceLock::new();

/// Whether a candidate of `proto_seeds.py` seeds this run.
pub fn on() -> bool {
    matches!(mode(), "name" | "feed")
}

fn names(py: Python<'_>) -> &Bound<'_, PyDict> {
    NAMES
        .get_or_init(py, || {
            let given = std::env::var("PURBA_PROTO_GIVEN").unwrap_or_else(|_| "any".into());
            let code = format!(
                "MODE = {:?}\nGIVEN = {given:?}\n{}",
                mode(),
                include_str!("proto_seeds.py")
            );
            let names = PyDict::new(py);
            names.set_item("__name__", "purba seeds").expect("a name");
            let run = py
                .import("builtins")
                .and_then(|builtins| {
                    builtins.call_method1("compile", (code, "<purba seeds>", "exec"))
                })
                .and_then(|code| {
                    py.import("builtins")?
                        .call_method1("exec", (code, &names))
                        .map(drop)
                });
            run.expect("PROTOTYPE: proto_seeds.py");
            names.unbind()
        })
        .bind(py)
}

fn call<'py>(
    py: Python<'py>,
    name: &str,
    args: impl pyo3::call::PyCallArgs<'py>,
) -> Bound<'py, PyAny> {
    names(py)
        .get_item(name)
        .ok()
        .flatten()
        .expect("PROTOTYPE: a function of proto_seeds.py")
        .call1(args)
        .unwrap_or_else(|error| panic!("PROTOTYPE: {name}: {error}"))
}

/// Seeds before the load of the module or the library `text`.
pub fn load(py: Python<'_>, text: &str, file: Option<&str>) {
    if on() {
        call(py, "load", (key(text), file));
    } else {
        crate::fork::seed_random(py, text);
    }
}

/// Seeds before a case or a replay builds its inputs.
pub fn case(py: Python<'_>, text: &str) {
    if on() {
        call(py, "case", (key(text),));
    } else {
        crate::fork::seed_random(py, text);
    }
}

/// The import of `module` ended.
pub fn loaded(py: Python<'_>, module: &str) {
    if on()
        && matches!(
            module,
            "numpy.random" | "faker.generator" | "factory.random" | "model_bakery.random_gen"
        )
    {
        call(py, "loaded", (module,));
    }
}

/// Writes what the case `named` drew from.
pub fn told(py: Python<'_>, named: &str) {
    let Some(path) = std::env::var_os("PURBA_PROTO_DREW").filter(|_| on()) else {
        return;
    };
    let drew = call(py, "drew", ());
    if let Ok(mut file) = std::fs::File::options()
        .append(true)
        .create(true)
        .open(path)
    {
        drop(file.write_all(format!("{named}\t{drew}\n").as_bytes()));
    }
}

/// Before purba's own fork: what the child puts back.
pub fn before_fork(py: Python<'_>) -> Option<Py<PyAny>> {
    (on() && NAMES.get(py).is_some()).then(|| call(py, "before_own_fork", ()).unbind())
}

/// After purba's own fork, on each side.
pub fn after_fork(py: Python<'_>, held: Option<Py<PyAny>>, child: bool) {
    if let Some(held) = held {
        let held = if child { held } else { py.None() };
        call(py, "after_own_fork", (held,));
    }
}
