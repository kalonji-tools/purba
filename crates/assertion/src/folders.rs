//! The folders on `sys.path`: the base folder of a test module, then those of
//! `pythonpath`, the dial that lists folders of the root.

use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};

use purba_config::{Dial, kind};
use pyo3::types::{PyAnyMethods, PyString};
use pyo3::{PyResult, Python};

/// `pythonpath` under `[tool.purba]`: the folders that join `sys.path` after
/// the base folder of a test module, as the project's file writes them.
pub static PYTHONPATH: Dial<Vec<toml::Value>> = Dial::new("pythonpath", read, Vec::new);

/// The items of the value of `pythonpath`, or the words of its error.
fn read(value: &toml::Value) -> Result<Vec<toml::Value>, Vec<String>> {
    value.as_array().cloned().ok_or_else(|| {
        vec![format!(
            r#"pythonpath under [tool.purba] is {}; write a list, such as ["src"]"#,
            kind(value)
        )]
    })
}

/// The path of each folder that `items`, the value of [`PYTHONPATH`], names in
/// the project at `root`.
///
/// # Errors
///
/// The error of each item that is no folder of the root, with the folders beside
/// it that [`purba_errors::near`] names.
pub fn folders(root: &Path, items: &[toml::Value]) -> Result<Vec<PathBuf>, Vec<String>> {
    let mut errors = Vec::new();
    let mut folders = Vec::with_capacity(items.len());
    for item in items {
        let name = item.as_str();
        if let Some(folder) = name.and_then(|name| under(root, name)) {
            folders.push(folder);
            continue;
        }
        let shown = name.map_or_else(|| item.to_string(), str::to_owned);
        let line =
            format!("pythonpath under [tool.purba] names {shown}, which is no folder of the root");
        let name = name.unwrap_or_default().trim_end_matches('/');
        let beside = beside(root, name);
        let beside: Vec<&str> = beside.iter().map(String::as_str).collect();
        errors.push(
            match purba_errors::either(&purba_errors::near(name, &beside)) {
                Some(near) => format!("{line}; the nearest is {near}"),
                None => line,
            },
        );
    }
    if errors.is_empty() {
        Ok(folders)
    } else {
        Err(errors)
    }
}

/// The folder `name` of `root`, or `None` when `name` holds `..` or names no
/// folder of `root`.
fn under(root: &Path, name: &str) -> Option<PathBuf> {
    // Python builds each `__file__` from this path, so purba drops each `.` and the last `/`.
    let folder: PathBuf = root.join(name).components().collect();
    let climbs = folder.components().any(|part| part == Component::ParentDir);
    (!climbs && folder.starts_with(root) && folder.is_dir()).then_some(folder)
}

/// Each folder of `root` that sits where `name` would sit, as the project's
/// file would write it, sorted. No folder sits beside an empty `name`.
fn beside(root: &Path, name: &str) -> Vec<String> {
    let Some(parent) = Path::new(name).parent() else {
        return Vec::new();
    };
    let mut beside: Vec<String> = fs::read_dir(root.join(parent))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| parent.join(entry.file_name()).to_str().map(str::to_owned))
        .filter(|name| under(root, name).is_some())
        .collect();
    beside.sort();
    beside
}

/// The base folder, the dotted package and the dotted name of a test module.
/// `package` is empty for a module in no package.
pub struct Place {
    pub base: PathBuf,
    pub package: String,
    pub name: String,
}

/// The base folder, the package and the name of the test module at `path`.
///
/// # Errors
///
/// Python could not read the name of a folder.
pub fn place(py: Python<'_>, path: &Path) -> PyResult<(PathBuf, String, String)> {
    Place::of(py, path).map(|place| (place.base, place.package, place.name))
}

impl Place {
    /// The place of the module at `path`, by the rule of pytest:
    /// <https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/pathlib.py#L873-L887>
    pub fn of(py: Python<'_>, path: &Path) -> PyResult<Self> {
        let mut base = path.parent().unwrap_or_else(|| Path::new("")).to_owned();
        let mut folders = Vec::new();
        while base.join("__init__.py").is_file()
            && let Some(folder) = base.file_name().and_then(OsStr::to_str)
            && PyString::new(py, folder)
                .call_method0("isidentifier")?
                .extract()?
        {
            folders.insert(0, folder.to_owned());
            base.pop();
        }
        let package = folders.join(".");
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let name = if package.is_empty() {
            stem.into_owned()
        } else {
            format!("{package}.{stem}")
        };
        Ok(Self {
            base,
            package,
            name,
        })
    }

    /// Puts the base folder first on `sys.path`, and `folders` after it.
    pub fn put(&self, py: Python<'_>, folders: &[PathBuf]) -> PyResult<()> {
        let path = py.import("sys")?.getattr("path")?;
        for folder in folders.iter().rev().chain([&self.base]) {
            path.call_method1("insert", (0, folder.as_os_str()))?;
        }
        Ok(())
    }
}
