//! The frame that a raise came from, as the line of a raised case or of an exception that
//! `CPython` ignored names it, and the frame that runs now.

use pyo3::types::{PyAnyMethods, PyModule, PyString, PyStringMethods};
use pyo3::{Bound, IntoPyObject, PyAny, PyErr, PyResult, Python};
use std::path::PathBuf;

/// The folders of a run.
#[derive(Clone)]
pub struct Folders {
    /// The root, which the path of each raise starts from.
    pub root: PathBuf,
    /// The folder that the run started in, which a relative file name resolves
    /// against.
    pub run: PathBuf,
    /// The folders of `pythonpath`.
    pub pythonpath: Vec<PathBuf>,
}

/// `file`, as Python names it, from the root when it sits under the root, and
/// else as it is.
pub fn from_root(folders: &Folders, file: &str) -> String {
    let real = |path: &std::path::Path| path.canonicalize().ok();
    match (real(&folders.run.join(file)), real(&folders.root)) {
        (Some(real), Some(root)) => real.strip_prefix(&root).map_or_else(
            |_| real.display().to_string(),
            |path| path.display().to_string(),
        ),
        _ => file.to_owned(),
    }
}

/// The flag of the code of a generator function.
/// <https://docs.python.org/3.12/library/inspect.html#inspect.CO_GENERATOR>
const GENERATOR: u32 = 0x20;

/// The line that names the frame that `err` came from: the innermost frame of
/// its traceback outside Python's standard library. A file named in angle
/// brackets, such as `<string>` or `<frozen os>`, counts as the standard
/// library's, since the standard library generates such code and the tester
/// cannot open it.
///
/// It is `None` when every frame lies in the standard library, and when that
/// frame runs the code of `test`, or of a comprehension or a `lambda` inside
/// it, since a raise in the test's own code needs no line of its own. A raise
/// that no test made, such as one of a stock's method, has no `test`, and its
/// own frame counts.
///
/// The path is relative to the root of `folders`, after each symbolic link
/// resolves, and absolute outside it.
pub fn of(
    py: Python<'_>,
    folders: &Folders,
    err: &PyErr,
    test: Option<&Bound<'_, PyAny>>,
) -> Option<String> {
    line(py, folders, err, test).ok().flatten()
}

fn line(
    py: Python<'_>,
    folders: &Folders,
    err: &PyErr,
    test: Option<&Bound<'_, PyAny>>,
) -> PyResult<Option<String>> {
    let files = Files::new(py, folders)?;
    let start = folders.root.as_path().into_pyobject(py)?.into_any();
    let mut innermost = None;
    let mut traceback = err.traceback(py).map(Bound::into_any);
    while let Some(entry) = traceback {
        let code = entry.getattr("tb_frame")?.getattr("f_code")?;
        if !files.in_library(&code.getattr("co_filename")?.str()?)? {
            innermost = Some((code, entry.getattr("tb_lineno")?.extract::<usize>()?));
        }
        traceback = Some(entry.getattr("tb_next")?).filter(|next| !next.is_none());
    }
    let Some((code, lineno)) = innermost else {
        return Ok(None);
    };
    if test.is_some_and(|test| {
        test.getattr("__code__")
            .is_ok_and(|own| is_own(&own, &code).unwrap_or(false))
    }) {
        return Ok(None);
    }
    let file = files.real(&code.getattr("co_filename")?)?;
    let folder = files.real(&start)?;
    let shown = file
        .strip_prefix(&format!("{folder}/"))
        .map_or_else(|| file.clone(), str::to_owned);
    let function: String = code.getattr("co_name")?.extract()?;
    let flags: u32 = code.getattr("co_flags")?.extract()?;
    Ok(Some(if flags & GENERATOR == 0 {
        format!("raised in {function}() at {shown}:{lineno}")
    } else {
        format!("raised inside the generator {function}() at {shown}:{lineno}")
    }))
}

/// The innermost of `frames`, each the file and the line of a frame, the innermost last,
/// outside Python's standard library, as [`of`] says it. `None` when no frame is outside.
pub fn outside_library<'a>(
    py: Python<'_>,
    folders: &Folders,
    frames: &'a [(String, usize)],
) -> Option<(&'a str, usize)> {
    let files = Files::new(py, folders).ok()?;
    let outside = |file: &str| {
        files
            .in_library(&PyString::new(py, file))
            .is_ok_and(|inside| !inside)
    };
    frames
        .iter()
        .rfind(|(file, _)| outside(file))
        .map(|(file, line)| (file.as_str(), *line))
}

/// The innermost of `frames`, each the file and the line of a frame, the innermost first, in a
/// file of the tester, or else outside Python's standard library.
pub fn of_tester<'a>(
    py: Python<'_>,
    folders: &Folders,
    frames: &'a [(String, usize)],
) -> Option<(&'a str, usize)> {
    let files = Files::new(py, folders).ok()?;
    let outside = |file: &str| {
        files
            .in_library(&PyString::new(py, file))
            .is_ok_and(|inside| !inside)
    };
    let root = folders.root.canonicalize().ok()?;
    let own = |file: &str| {
        folders.run.join(file).canonicalize().is_ok_and(|file| {
            file.starts_with(&root) && !file.to_string_lossy().contains("-packages/")
        })
    };
    frames
        .iter()
        .find(|(file, _)| own(file))
        .or_else(|| frames.iter().find(|(file, _)| outside(file)))
        .map(|(file, line)| (file.as_str(), *line))
}

/// The files of a run, as Python names them.
struct Files<'py> {
    path: Bound<'py, PyModule>,
    run: Bound<'py, PyAny>,
    /// The folders of Python's standard library.
    library: Vec<String>,
}

impl<'py> Files<'py> {
    fn new(py: Python<'py>, folders: &Folders) -> PyResult<Self> {
        let mut files = Self {
            path: py.import("os.path")?,
            run: folders.run.as_path().into_pyobject(py)?.into_any(),
            library: Vec::new(),
        };
        let paths = py.import("sysconfig")?.getattr("get_paths")?.call0()?;
        for key in ["stdlib", "platstdlib"] {
            let folder = files.real(&paths.get_item(key)?)?;
            files.library.push(format!("{folder}/"));
        }
        Ok(files)
    }

    /// `name` with each symbolic link resolved. A relative name resolves against the folder
    /// of the run, and not against the root, nor against the folder that the case may have
    /// changed to.
    fn real(&self, name: &Bound<'_, PyAny>) -> PyResult<String> {
        let joined = self.path.getattr("join")?.call1((&self.run, name))?;
        self.path.getattr("realpath")?.call1((joined,))?.extract()
    }

    fn in_library(&self, name: &Bound<'_, PyString>) -> PyResult<bool> {
        if name.to_cow()?.starts_with('<') {
            return Ok(true);
        }
        let file = self.real(name)?;
        Ok(!file.contains("-packages/")
            && self.library.iter().any(|folder| file.starts_with(folder)))
    }
}

/// The frame that runs in this thread, if any does. As the last frame of a test lets go of
/// its locals, `sys._getframe` gives a frame of `CPython`'s own to a hook in Rust, and a read
/// of that frame crashes.
pub fn running(py: Python<'_>) -> Option<Bound<'_, PyAny>> {
    // SAFETY: `py` shows that this thread is attached. The call gives a borrowed reference, or
    // null when no frame runs.
    unsafe { Bound::from_borrowed_ptr_or_opt(py, pyo3::ffi::PyEval_GetFrame().cast()) }
}

/// Whether `code` is `own`, the code of a test, or the code of a comprehension
/// or a `lambda` that `own` holds, at any depth.
fn is_own(own: &Bound<'_, PyAny>, code: &Bound<'_, PyAny>) -> PyResult<bool> {
    let kind = own.get_type();
    let mut pending = vec![own.clone()];
    while let Some(current) = pending.pop() {
        if current.is(code) {
            return Ok(true);
        }
        for constant in current.getattr("co_consts")?.try_iter()? {
            let constant = constant?;
            if constant.is_instance(&kind)?
                && constant
                    .getattr("co_name")?
                    .extract::<String>()?
                    .starts_with('<')
            {
                pending.push(constant);
            }
        }
    }
    Ok(false)
}
