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
/// The words of each item that is no folder of the root, with each folder
/// beside it that is [`purba_errors::near`] it.
pub fn folders(root: &Path, items: &[toml::Value]) -> Result<Vec<PathBuf>, Vec<String>> {
    let mut errors = Vec::new();
    let mut folders = Vec::with_capacity(items.len());
    for item in items {
        if let Some(folder) = item.as_str().and_then(|name| under(root, name)) {
            folders.push(folder);
            continue;
        }
        let shown = item
            .as_str()
            .map_or_else(|| item.to_string(), str::to_owned);
        let line =
            format!("pythonpath under [tool.purba] names {shown}, which is no folder of the root");
        let beside = beside(root, &shown);
        let beside: Vec<&str> = beside.iter().map(String::as_str).collect();
        errors.push(
            match purba_errors::either(&purba_errors::near(&shown, &beside)) {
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

/// The folder `name` of `root`, or `None` when `root` holds no such folder.
fn under(root: &Path, name: &str) -> Option<PathBuf> {
    let folder = root.join(name);
    let climbs = folder.components().any(|part| part == Component::ParentDir);
    (!climbs && folder.starts_with(root) && folder.is_dir()).then_some(folder)
}

/// Each folder of `root` that sits where `name` would sit, as the project's
/// file would write it, sorted.
fn beside(root: &Path, name: &str) -> Vec<String> {
    let parent = Path::new(name).parent().unwrap_or_else(|| Path::new(""));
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

/// Where a test module stands: its base folder, its package from there down,
/// which is empty where its own folder is the base folder, and its name.
pub struct Place {
    pub base: PathBuf,
    pub package: String,
    pub name: String,
}

impl Place {
    /// The place of the module at `path`. A folder with `__init__.py` whose name is
    /// an identifier belongs to the package, as in pytest:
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
