//! What Python's finder picks for a name: whether a file in purba's folders on
//! `sys.path` hides another module, and which folder of the root holds a
//! module that Python did not find.

use std::collections::{BTreeSet, VecDeque};
use std::fs;
use std::iter;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use pyo3::exceptions::PyModuleNotFoundError;
use pyo3::types::PyAnyMethods;
use pyo3::{Bound, PyAny, PyErr, PyResult, Python};

use crate::folders::Place;

/// What the first finder of `sys.meta_path` that knows `name` picks, as an
/// import asks it. `importlib.util.find_spec` reads `sys.modules` first.
fn pick<'py>(py: Python<'py>, name: &str) -> PyResult<Option<Bound<'py, PyAny>>> {
    for finder in py.import("sys")?.getattr("meta_path")?.try_iter()? {
        let spec = finder?.call_method1("find_spec", (name, py.None()))?;
        if !spec.is_none() {
            return Ok(Some(spec));
        }
    }
    Ok(None)
}

/// The file of `spec`, or `None` for a built-in module, a frozen one, or a
/// folder with no `__init__.py`.
fn file(spec: &Bound<'_, PyAny>) -> PyResult<Option<PathBuf>> {
    if spec.getattr("has_location")?.extract()? {
        return spec.getattr("origin")?.extract();
    }
    Ok(None)
}

/// Whether both paths name one file.
fn same(one: &Path, other: &Path) -> bool {
    let number = |path| fs::metadata(path).map(|met| (met.dev(), met.ino())).ok();
    one == other || number(one).is_some_and(|one| Some(one) == number(other))
}

/// The words of each file that hides a standard module or an installed one from
/// the test module at `module`: each file or package of its base folder and of
/// `folders` that Python's finder picks in place of another file.
pub fn hidden(
    py: Python<'_>,
    module: &Path,
    root: &Path,
    folders: &[PathBuf],
) -> PyResult<Option<String>> {
    let place = Place::of(py, module)?;
    let names: BTreeSet<String> = iter::once(&place.base)
        .chain(folders)
        .filter_map(|folder| fs::read_dir(folder).ok())
        .flatten()
        .flatten()
        .filter_map(|entry| Some(entry.file_name().to_str()?.split('.').next()?.to_owned()))
        // Some builds of Python hold `test`, and Python lists it as no standard module:
        // https://docs.python.org/3.14/library/sys.html#sys.stdlib_module_names
        .filter(|name| {
            !matches!(
                name.as_str(),
                "" | "__init__" | "__main__" | "__pycache__" | "test"
            )
        })
        .collect();
    let mut others = Vec::new();
    for name in names {
        if let Some(spec) = pick(py, &name)? {
            others.push((name, file(&spec)?));
        }
    }
    if others.is_empty() {
        return Ok(None);
    }
    let sys = py.import("sys")?;
    let before = sys.getattr("path")?.call_method0("copy")?;
    place.put(py, folders)?;
    let standard = sys.getattr("stdlib_module_names")?;
    let mut said = Vec::new();
    for (name, other) in others {
        let Some(own) = pick(py, &name)?
            .map(|spec| file(&spec))
            .transpose()?
            .flatten()
        else {
            continue;
        };
        if other.is_some_and(|other| same(&own, &other)) {
            continue;
        }
        // The tester renames the folder of a package, and not its `__init__.py`.
        let own = if own.file_stem().is_some_and(|stem| stem == "__init__") {
            own.parent().unwrap_or(&own)
        } else {
            &own
        };
        let own = own.strip_prefix(root).unwrap_or(own).display();
        said.push(if standard.contains(&name)? {
            format!("{own} hides the standard module {name}: rename {own}")
        } else {
            format!("{own} hides the installed module {name}")
        });
    }
    sys.setattr("path", before)?;
    Ok((!said.is_empty()).then(|| format!("[hides-a-module] {}", said.join("; "))))
}

/// The words that say which folder of `root` holds the module that `err` did not
/// find, and what to add to `pythonpath`. It is the nearest such folder to the
/// root, and it sits in no package.
pub fn missing(py: Python<'_>, err: &PyErr, root: &Path) -> Option<String> {
    if !err.is_instance_of::<PyModuleNotFoundError>(py) {
        return None;
    }
    let name: String = err.value(py).getattr("name").ok()?.extract().ok()?;
    // Python found the package of a name with a dot, and an import can fail for a
    // module that the finder does find.
    if name.contains('.') || pick(py, &name).ok()?.is_some() {
        return None;
    }
    let finder = py
        .import("importlib.machinery")
        .ok()?
        .getattr("PathFinder")
        .ok()?;
    let mut folders = VecDeque::from([root.to_owned()]);
    while let Some(folder) = folders.pop_front() {
        let mut below = Vec::new();
        let mut near = false;
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            let entry_name = entry.file_name();
            let Some(text) = entry_name.to_str() else {
                continue;
            };
            near |= text.split('.').next() == Some(&name);
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) && !passed(text, &entry.path()) {
                below.push(entry.path());
            }
        }
        if near {
            let spec = finder
                .call_method1("find_spec", (&name, [folder.as_os_str()]))
                .ok()?;
            if !spec.is_none() && file(&spec).ok()?.is_some() {
                let shown = match folder.strip_prefix(root) {
                    Ok(path) if path.as_os_str().is_empty() => Path::new("."),
                    Ok(path) => path,
                    Err(_) => &folder,
                }
                .display();
                return Some(format!(
                    "found {name} in {shown}: add \"{shown}\" to pythonpath under [tool.purba] \
                     of pyproject.toml"
                ));
            }
        }
        below.sort();
        folders.extend(below);
    }
    None
}

/// Whether the search passes by the folder at `path`: a package, whose modules
/// have other names, a virtual environment, or a folder that no project keeps
/// its code in.
fn passed(name: &str, path: &Path) -> bool {
    name.starts_with('.')
        || matches!(name, "__pycache__" | "node_modules")
        || path.join("__init__.py").exists()
        || path.join("pyvenv.cfg").exists()
}
