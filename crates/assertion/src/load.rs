//! The load: the rewritten module runs in Python, with each hook bound.

use pyo3::exceptions::{PyImportError, PyNameError};
use pyo3::types::{PyAnyMethods, PyDict, PyDictMethods, PyModule, PyModuleMethods};
use pyo3::{Bound, IntoPyObject, Py, PyAny, PyErr, PyResult, Python};
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::folders::Place;
use crate::hooks::{Ran, Read, Readings, State, Swallowed, Unread};
use crate::readers::{Ends, Readers, Reads, Verdict};
use crate::rewrite::{Expectation, Rewrite, Tested, Try};
use crate::{AROUND, ENTERS, MISSED, RAN, READ, READS, STEP, WITH};

/// A module that `load` made from a rewritten text.
pub struct Loaded<'py> {
    path: PathBuf,
    module: Bound<'py, PyModule>,
    code: Bound<'py, PyAny>,
    ran: Bound<'py, Ran>,
    read: Bound<'py, Read>,
    tests: Vec<Tested>,
}

/// One test of a loaded module, as [`Loaded::test`] gives it.
pub struct LoadedTest<'l> {
    tested: Option<&'l Tested>,
    expectations: &'l [Expectation],
}

impl LoadedTest<'_> {
    /// Whether it is an `async def`.
    #[must_use]
    pub fn is_async(&self) -> bool {
        self.tested.is_some_and(|tested| tested.is_async)
    }

    /// The line of its `def`, or `None` when it is no test of the rewrite.
    #[must_use]
    pub fn def(&self) -> Option<usize> {
        self.tested.map(|tested| tested.def)
    }

    /// The line of its first expectation, when it states one.
    #[must_use]
    pub fn first_expectation(&self) -> Option<usize> {
        let tested = self.tested?;
        self.expectations
            .get(tested.expectations.clone())?
            .first()
            .map(|expectation| expectation.line)
    }

    /// Each `try` of it, in source order.
    #[must_use]
    pub fn tries(&self) -> &[Try] {
        self.tested.map_or(&[], |tested| &tested.tries)
    }

    /// Whether it states an expectation.
    #[must_use]
    pub fn states_expectation(&self) -> bool {
        self.tested
            .is_some_and(|tested| !tested.expectations.is_empty())
    }

    /// The text of the expectation of the module at `index`.
    ///
    /// # Panics
    ///
    /// It panics when no expectation of the module has `index`. Each index of
    /// a reading passed the same list as the reading began.
    #[must_use]
    pub fn text(&self, index: usize) -> &str {
        &self.expectations[index].text
    }
}

/// What [`Loaded::watch`] saw of one call.
pub struct Watched<'a, T> {
    /// The result of the call.
    pub result: PyResult<T>,
    /// The text of the last marked assert inside the call that did not hold, or
    /// else of the last one that ran, beside whether it held.
    pub mark: Option<(&'a str, bool)>,
    /// What the expectations gave.
    pub readings: Readings,
    /// The first fault of each check of the form, each beside the name of its
    /// check, in the order they came.
    pub form: Vec<(&'static str, String)>,
    /// Each exception that the entry or the cleanup of a `with` raised, in the
    /// order they raised, beside the text that names that `with`.
    pub raised: Vec<(Py<PyAny>, String)>,
    /// Each `with` that swallowed a raise and skipped a line.
    pub swallowed: Vec<Swallowed>,
    /// The words of each `try` of one path whose statement did not raise, and
    /// of each piece of the kit that failed, in the order they ran.
    pub missed: Vec<String>,
    /// How many pieces of the kit held: each is a check that ran.
    pub pieces: usize,
    /// The `AssertionError` of a piece that failed, which ended the call.
    pub ended: Option<Py<PyAny>>,
    /// Each [`Unread`], in the order they came.
    pub unread: Vec<Unread>,
}

impl<'py> Loaded<'py> {
    /// The module, whose namespace stays in Python.
    #[must_use]
    pub const fn module(&self) -> &Bound<'py, PyModule> {
        &self.module
    }

    /// The code object of the module's text, which holds the code of each
    /// function that the module defines.
    #[must_use]
    pub const fn code(&self) -> &Bound<'py, PyAny> {
        &self.code
    }

    /// The test that `name` names. A function that is not a test of the
    /// rewrite gives a test with no expectation and no `try`.
    #[must_use]
    pub fn test(&self, name: &str) -> LoadedTest<'_> {
        LoadedTest {
            tested: self.tests.iter().find(|tested| tested.name == name),
            expectations: &self.read.get().expectations,
        }
    }

    /// Whether one of its tests is an `async def`.
    #[must_use]
    pub fn has_async(&self) -> bool {
        self.tests.iter().any(|tested| tested.is_async)
    }

    /// Runs `call` with no assert and no reading recorded, with `readers` for
    /// the expectations. Gives its result, the last mark, the readings, and
    /// what the steps, the marks and the `with`s of the case saw.
    ///
    /// When `call` bound a name of a hook to anything but the hook, the result
    /// is the error that [`load`] gives such a module, and the hook is back.
    /// When this process is a reader and `call` ends, the reader ends with the
    /// verdict that its expectation raised.
    pub fn watch<T>(
        &self,
        readers: &'static dyn Readers,
        call: impl FnOnce() -> PyResult<T>,
    ) -> Watched<'_, T> {
        self.observe(readers, Some(readers), None, call)
    }

    /// Runs `call` as a replay of the expectation at `index`, which reads that
    /// one alone or after each one before it, as `reads` says. It passes by each
    /// other one, and gives what [`Self::watch`] gives. `ends` hears of each step
    /// and of each reading.
    pub fn replay<T>(
        &self,
        ends: &'static dyn Ends,
        index: usize,
        reads: Reads,
        call: impl FnOnce() -> PyResult<T>,
    ) -> Watched<'_, T> {
        self.observe(ends, None, Some((index, reads)), call)
    }

    fn observe<T>(
        &self,
        ends: &'static dyn Ends,
        readers: Option<&'static dyn Readers>,
        replay: Option<(usize, Reads)>,
        call: impl FnOnce() -> PyResult<T>,
    ) -> Watched<'_, T> {
        let ran = self.ran.get();
        let read = self.read.get();
        let _ = ran.take();
        *read.state() = State {
            readers,
            ends: Some(ends),
            reader: replay.map(|(index, _)| index),
            replay: replay.map(|(_, reads)| reads),
            started: replay.is_some(),
            ..State::default()
        };
        let result = match (
            call(),
            check(&self.module, &self.ran, &self.read, &self.path),
        ) {
            (result, Ok(())) => result,
            (_, Err(err)) => bind(&self.module, &self.ran, &self.read).and(Err(err)),
        };
        let state = std::mem::take(&mut *read.state());
        if state.reader.is_some() && replay.is_none() {
            ends.end(Verdict::Raises);
        }
        let mark = ran
            .take()
            .and_then(|(index, held)| Some((read.marks.get(index)?.text.as_str(), held)));
        Watched {
            result,
            mark,
            readings: state.readings,
            form: state.form,
            raised: state.raised,
            swallowed: state.swallowed,
            missed: state.missed,
            pieces: state.pieces.len(),
            ended: state.ended,
            unread: state.unread,
        }
    }
}

/// The object of a loaded module that holds a hook.
#[derive(Clone, Copy)]
enum Holder {
    Ran,
    Read,
}

/// Each hook: the name that the rewrite calls, the object that holds it, the
/// method of that object that it is, if any, and what the error of a module
/// that binds its name calls it.
const HOOKS: [(&str, Holder, Option<&str>, &str); 8] = [
    (RAN, Holder::Ran, None, "assert hook"),
    (READ, Holder::Read, None, "expectation hook"),
    (READS, Holder::Read, Some("reads"), "expectation hook"),
    (AROUND, Holder::Read, Some("around"), "expectation hook"),
    (STEP, Holder::Read, Some("step"), "step hook"),
    (WITH, Holder::Read, Some("wrap"), "with hook"),
    (ENTERS, Holder::Ran, Some("enters"), "with hook"),
    (MISSED, Holder::Read, Some("missed"), "try hook"),
];

/// The hook that `holder` holds, of `ran` and `read`: its `method`, or else
/// the object itself.
fn hook<'py>(
    ran: &Bound<'py, Ran>,
    read: &Bound<'py, Read>,
    holder: Holder,
    method: Option<&str>,
) -> PyResult<Bound<'py, PyAny>> {
    let holder = match holder {
        Holder::Ran => ran.as_any(),
        Holder::Read => read.as_any(),
    };
    method.map_or_else(|| Ok(holder.clone()), |method| holder.getattr(method))
}

/// Gives `module` each hook.
fn bind(
    module: &Bound<'_, PyModule>,
    ran: &Bound<'_, Ran>,
    read: &Bound<'_, Read>,
) -> PyResult<()> {
    for (name, holder, method, _) in HOOKS {
        module.setattr(name, hook(ran, read, holder, method)?)?;
    }
    Ok(())
}

/// Loads the text of `rewrite` as the module at `path`, in this order:
///
/// 1. names the module from its base folder down, and refuses the name when
///    `sys.modules` holds it;
/// 2. makes the module, its `__spec__` and its `__package__` with `importlib`,
///    sets its `__file__` to `path`, and puts its base folder first on
///    `sys.path`;
/// 3. gives it `_purba_ran`, the hook of each assert of `rewrite`, by the index
///    that its mark records, and `_purba_read`, `_purba_reads`, `_purba_step`,
///    `_purba_with` and `_purba_missed`, the hooks of its expectations and of
///    its tests, and `_purba_enters`, the hook of each other `with`;
/// 4. puts it in `sys.modules` under that name;
/// 5. compiles the text, and checks that no function holds a name of a hook as
///    a local name;
/// 6. imports the module's package, when it has one, runs the text in the
///    module's namespace, and binds the module to its package;
/// 7. checks that each name of a hook still holds its hook;
/// 8. when a step from 5 to 7 raises or panics, puts back what `sys.modules`
///    held under that name, or takes the name out when it held nothing.
///
/// # Errors
///
/// `ImportError` when `sys.modules` holds the module's name. The error that
/// step 5 or 6 raises, such as one from `compile()`, the module's body or its
/// package.
/// `NameError` when the body bound a name of a hook to anything but the hook.
///
/// # Panics
///
/// A panic of a step from 5 to 7 goes on after step 8.
pub fn load<'py>(py: Python<'py>, path: &Path, rewrite: &Rewrite) -> PyResult<Loaded<'py>> {
    load_shown(py, path, path, rewrite, &[], || ())
}

/// [`load`], where each error names the module by `shown` in place of `path`. It
/// puts `folders` after the base folder on `sys.path`, and calls `starts` just
/// before it imports the package and runs the text.
///
/// # Errors
///
/// Those of [`load`].
///
/// # Panics
///
/// Where [`load`] panics.
pub fn load_shown<'py>(
    py: Python<'py>,
    path: &Path,
    shown: &Path,
    rewrite: &Rewrite,
    folders: &[PathBuf],
    starts: impl FnOnce(),
) -> PyResult<Loaded<'py>> {
    let text = rewrite.text.as_str();
    let place = Place::of(py, path)?;
    let name = place.name.as_str();
    let modules = py.import("sys")?.getattr("modules")?;
    if modules.contains(name)? {
        return Err(PyImportError::new_err(format!(
            "sys.modules already holds the name {name}"
        )));
    }
    let importlib = py.import("importlib.util")?;
    let spec = importlib.call_method1("spec_from_file_location", (name, path.as_os_str()))?;
    let module = importlib
        .call_method1("module_from_spec", (spec,))?
        .cast_into::<PyModule>()?;
    // The spec makes a relative `path` absolute.
    module.setattr("__file__", path.as_os_str())?;
    place.put(py, folders)?;
    let file = path.as_os_str().into_pyobject(py)?.into_any();
    let read = Bound::new(
        py,
        Read {
            expectations: rewrite.expectations.clone(),
            bodies: rewrite.bodies.clone(),
            missed: rewrite.missed.clone(),
            marks: rewrite.marks.clone(),
            file: file.unbind(),
            state: Mutex::new(State::default()),
        },
    )?;
    let ran = Bound::new(
        py,
        Ran {
            read: read.clone().unbind(),
            kept: Mutex::new(None),
        },
    )?;
    bind(&module, &ran, &read)?;
    let before = modules.get_item(name).ok();
    modules.set_item(name, &module)?;
    let ran_body = panic::catch_unwind(AssertUnwindSafe(|| {
        let code = run(py, (path, shown), text, &module, &place.package, starts)?;
        check(&module, &ran, &read, shown).map(|()| code)
    }));
    if !matches!(ran_body, Ok(Ok(_))) {
        let _ = before.map_or_else(
            || modules.del_item(name),
            |before| modules.set_item(name, before),
        );
    }
    let code = match ran_body {
        Ok(Ok(code)) => code,
        Ok(Err(err)) => return Err(err),
        Err(payload) => panic::resume_unwind(payload),
    };
    Ok(Loaded {
        path: path.to_owned(),
        module,
        code,
        ran,
        read,
        tests: rewrite.tests.clone(),
    })
}

/// Compiles `text` as the file at `path`, calls `starts`, imports any
/// `package`, runs the text in the namespace of `module`, and gives its code. An
/// error names the module by `shown`.
fn run<'py>(
    py: Python<'py>,
    (path, shown): (&Path, &Path),
    text: &str,
    module: &Bound<'py, PyModule>,
    package: &str,
    starts: impl FnOnce(),
) -> PyResult<Bound<'py, PyAny>> {
    let builtins = py.import("builtins")?;
    let keywords = PyDict::new(py);
    keywords.set_item("optimize", 0)?;
    let code = builtins
        .getattr("compile")?
        .call((text, path.as_os_str(), "exec"), Some(&keywords))?;
    check_locals(&code, shown)?;
    let exec = builtins.getattr("exec")?;
    // An interrupt that landed in `compile` raises here, before the module starts.
    py.check_signals()?;
    starts();
    purba_kit::tester(py, || {
        let package = match package {
            "" => None,
            package => Some(py.import(package)?),
        };
        exec.call1((&code, module.dict()))?;
        // Once a module ran, Python binds it to its package.
        // https://docs.python.org/3.14/reference/import.html#submodules
        package.map_or(Ok(()), |package| {
            package.setattr(path.file_stem().unwrap_or_default(), module)
        })
    })?;
    Ok(code)
}

/// Checks that each name of a hook in the namespace of `module` holds its hook.
///
/// # Errors
///
/// `NameError` that names the file at `path` when one does not.
fn check(
    module: &Bound<'_, PyModule>,
    ran: &Bound<'_, Ran>,
    read: &Bound<'_, Read>,
    path: &Path,
) -> PyResult<()> {
    let names = module.dict();
    for (name, holder, method, words) in HOOKS {
        let hook = hook(ran, read, holder, method)?;
        // A bound method is a new object at each lookup, so it holds when it
        // equals the hook.
        let holds = match names.get_item(name)? {
            Some(held) if method.is_none() => held.is(&hook),
            Some(held) => held.eq(&hook)?,
            None => false,
        };
        if !holds {
            return Err(bound(path, name, words));
        }
    }
    Ok(())
}

/// Checks that no code object in `code`, at any depth, holds a name of a hook
/// among the local names of its function. Such a name hides the hook from each
/// assert of that function.
///
/// # Errors
///
/// `NameError` that names the file at `path` when one does.
fn check_locals(code: &Bound<'_, PyAny>, path: &Path) -> PyResult<()> {
    let code_type = code.get_type();
    let mut waiting = vec![code.clone()];
    while let Some(current) = waiting.pop() {
        for names in ["co_varnames", "co_cellvars", "co_freevars"] {
            let names = current.getattr(names)?;
            for (name, _, _, words) in HOOKS {
                if names.contains(name)? {
                    return Err(bound(path, name, words));
                }
            }
        }
        for constant in current.getattr("co_consts")?.try_iter()? {
            let constant = constant?;
            if constant.is_instance(&code_type)? {
                waiting.push(constant);
            }
        }
    }
    Ok(())
}

/// The error of a module at `path` that binds `name`, the name of purba's
/// `hook`.
fn bound(path: &Path, name: &str, hook: &str) -> PyErr {
    PyNameError::new_err(format!(
        "{} binds {name}, the name of purba's {hook}",
        path.display()
    ))
}
