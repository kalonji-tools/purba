//! Whether a file in purba's folders on `sys.path` hides another module, by what
//! Python's finder picks. Also which folder of the root holds a module that Python
//! did not find.

use std::collections::{BTreeSet, HashSet, VecDeque};
use std::ffi::OsStr;
use std::fs;
use std::iter;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use pyo3::exceptions::PyModuleNotFoundError;
use pyo3::types::{PyAnyMethods, PyList, PySlice};
use pyo3::{Bound, PyAny, PyErr, PyResult, Python};

use crate::folders::Place;

/// The words of each file that hides a module from the test module at `module`.
///
/// Such a file or package is in the base folder of `module` or in one of `folders`.
/// Python's finder picks it in place of another module. A path in the words starts
/// at `root`, when the file is in it.
///
/// # Errors
///
/// A finder of `sys.meta_path` raised.
pub fn hidden(
    py: Python<'_>,
    module: &Path,
    root: &Path,
    folders: &[PathBuf],
) -> PyResult<Option<String>> {
    let place = Place::of(py, module)?;
    let mut others = Vec::new();
    for name in names(iter::once(&place.base).chain(folders)) {
        let Some(spec) = pick(py, &name)? else {
            continue;
        };
        // Python reads the folders of a namespace package again when `sys.path` changes.
        let (other, below) = (file(&spec)?, inside(&spec)?);
        if other.is_some() || !below.is_empty() {
            others.push((name, other, below));
        }
    }
    if others.is_empty() {
        return Ok(None);
    }
    let path = py.import("sys")?.getattr("path")?;
    place.put(py, folders)?;
    let said: PyResult<Vec<String>> = others
        .iter()
        .filter_map(|(name, other, below)| {
            words(py, root, name, other.as_deref(), below).transpose()
        })
        .collect();
    // `load_shown` puts the folders on `sys.path` again.
    let put = isize::try_from(folders.len() + 1)?;
    path.del_item(PySlice::new(py, 0, put, 1))?;
    let said = said?.join("; ");
    Ok((!said.is_empty()).then(|| format!("[hides-a-module] {said}")))
}

/// The name of each module that an entry of `folders` can hold, sorted.
fn names<'f>(folders: impl Iterator<Item = &'f PathBuf>) -> BTreeSet<String> {
    folders
        .filter_map(|folder| fs::read_dir(folder).ok())
        .flatten()
        .flatten()
        .filter_map(|entry| stem(&entry.file_name()).map(str::to_owned))
        // An import of `__main__` gives the program that runs. Some builds of Python hold
        // `test`, and Python lists it as no standard module:
        // https://docs.python.org/3.14/library/sys.html#sys.stdlib_module_names
        .filter(|name| {
            !matches!(
                name.as_str(),
                "" | "__init__" | "__main__" | "__pycache__" | "test"
            )
        })
        .collect()
}

/// The part of `entry` before its first dot: the name of its module, if it holds one.
/// `None` when `entry` is not UTF-8.
fn stem(entry: &OsStr) -> Option<&str> {
    entry.to_str()?.split('.').next()
}

/// The words of the file that Python now picks for `name`, or `None` when it hides
/// nothing. Before, Python picked the file `other`, or the folders `below`.
fn words(
    py: Python<'_>,
    root: &Path,
    name: &str,
    other: Option<&Path>,
    below: &[PathBuf],
) -> PyResult<Option<String>> {
    let Some(spec) = pick(py, name)? else {
        return Ok(None);
    };
    let Some(own) = file(&spec)? else {
        return Ok(None);
    };
    // Python takes a folder in an entry of `sys.path` as a package, also one of data alone.
    let hides = other.map_or_else(
        || below.iter().any(|folder| holds(folder)),
        |other| !same(&own, other),
    );
    if !hides {
        return Ok(None);
    }
    // The tester renames the folder of a package, and not its `__init__.py`.
    let own = match own.parent() {
        Some(package) if own.file_name().and_then(stem) == Some("__init__") => package,
        _ => &own,
    };
    let own = match own.strip_prefix(root) {
        Ok(short) if short != Path::new("") => short,
        _ => own,
    }
    .display();
    let standard = py.import("sys")?.getattr("stdlib_module_names")?;
    Ok(Some(if standard.contains(name)? {
        format!("{own} hides the standard module {name}: rename {own}")
    } else {
        format!("{own} hides the installed module {name}")
    }))
}

/// What the first finder of `sys.meta_path` that knows `name` picks, as
/// [an import asks it][import]. `importlib.util.find_spec` reads `sys.modules` first.
///
/// [import]: https://github.com/python/cpython/blob/v3.14.4/Lib/importlib/_bootstrap.py#L1260-L1267
fn pick<'py>(py: Python<'py>, name: &str) -> PyResult<Option<Bound<'py, PyAny>>> {
    for finder in py.import("sys")?.getattr("meta_path")?.try_iter()? {
        let Some(find) = finder?.getattr_opt("find_spec")? else {
            continue;
        };
        let spec = find.call1((name, py.None(), py.None()))?;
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

/// The folders where Python looks for the submodules of `spec`: none for a module
/// that is no package.
fn inside(spec: &Bound<'_, PyAny>) -> PyResult<Vec<PathBuf>> {
    let folders = spec.getattr("submodule_search_locations")?;
    if folders.is_none() {
        return Ok(Vec::new());
    }
    folders
        .try_iter()?
        .map(|folder| folder?.extract())
        .collect()
}

/// Whether `folder`, or a folder in it, holds a `.py` or a `.so` file.
fn holds(folder: &Path) -> bool {
    let mut read = HashSet::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        // It reads each folder once, so the walk ends also when links make a loop.
        if !read.insert(number(&folder)) {
            continue;
        }
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path
                .extension()
                .is_some_and(|end| end == "py" || end == "so")
            {
                return true;
            }
        }
    }
    false
}

/// Whether both paths name one file.
fn same(one: &Path, other: &Path) -> bool {
    one == other || number(one).is_some_and(|one| Some(one) == number(other))
}

/// The device and the inode of the file or the folder at `path`, through each link.
fn number(path: &Path) -> Option<(u64, u64)> {
    fs::metadata(path).map(|met| (met.dev(), met.ino())).ok()
}

/// The words that say which folder of `root` holds the module that `err` names, and
/// what to add to `pythonpath`. The folder is the nearest such folder to the root,
/// and it sits in no package.
#[must_use]
pub fn missing(py: Python<'_>, err: &PyErr, root: &Path) -> Option<String> {
    // `PackageNotFoundError` is a subclass, and it names a distribution.
    if !err.get_type(py).is(py.get_type::<PyModuleNotFoundError>()) {
        return None;
    }
    let name: String = err.value(py).getattr("name").ok()?.extract().ok()?;
    let top = name.split('.').next()?;
    let lost = match pick(py, top).ok()? {
        // Python found a folder with no `__init__.py`, which gives way to a package.
        Some(spec) => top != name && file(&spec).ok()?.is_none() && !inside(&spec).ok()?.is_empty(),
        None => top == name,
    };
    if !lost {
        return None;
    }
    let mut folders = VecDeque::from([root.to_owned()]);
    while let Some(folder) = folders.pop_front() {
        let entries: Vec<_> = fs::read_dir(&folder)
            .into_iter()
            .flatten()
            .flatten()
            .collect();
        let near = |entry: &fs::DirEntry| stem(&entry.file_name()) == Some(top);
        if entries.iter().any(near) && finds(py, &folder, &name).unwrap_or(false) {
            let shown = match folder.strip_prefix(root) {
                Ok(short) if short != Path::new("") => short,
                _ => Path::new("."),
            }
            .display();
            return Some(format!(
                "found {name} in {shown}: add \"{shown}\" to pythonpath under [tool.purba] of \
                 pyproject.toml"
            ));
        }
        let mut below: Vec<PathBuf> = entries
            .iter()
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .map(fs::DirEntry::path)
            .filter(|path| !passed(path))
            .collect();
        below.sort();
        folders.extend(below);
    }
    None
}

/// Whether an import of `name` finds a module, when the import looks for the first
/// part of `name` in `folder`. That part is a file, or a package with an `__init__.py`.
fn finds(py: Python<'_>, folder: &Path, name: &str) -> PyResult<bool> {
    let finder = py.import("importlib.machinery")?.getattr("PathFinder")?;
    let mut folders = PyList::new(py, [folder.as_os_str()])?.into_any();
    let ends = name.match_indices('.').map(|(end, _)| end);
    for (depth, end) in ends.chain([name.len()]).enumerate() {
        // With no folders, the finder looks on `sys.path`.
        if folders.is_none() {
            return Ok(false);
        }
        let spec = finder.call_method1("find_spec", (&name[..end], folders))?;
        if spec.is_none() || (depth == 0 && file(&spec)?.is_none()) {
            return Ok(false);
        }
        folders = spec.getattr("submodule_search_locations")?;
    }
    Ok(true)
}

/// Whether the search does not enter the folder at `path`: a virtual environment, a
/// package, or a folder where no project keeps its code. A module in a package has a
/// longer name.
fn passed(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().as_encoded_bytes();
    name.starts_with(b".")
        || matches!(name, b"__pycache__" | b"node_modules")
        || path.join("__init__.py").exists()
        || path.join("pyvenv.cfg").exists()
}
