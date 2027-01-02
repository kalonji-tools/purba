//! The frame that a raise came from, as the line of a raised case or of an exception that
//! `CPython` ignored names it, and the frame that runs now.

use pyo3::types::{PyAnyMethods, PyModule, PyString, PyStringMethods};
use pyo3::{Bound, IntoPyObject, Py, PyAny, PyErr, PyResult, Python};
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

/// Whether `shown`, a file as [`from_root`] gives it, is the tester's own. A path under the root
/// starts at the root.
pub fn is_testers(shown: &str) -> bool {
    !shown.starts_with(['/', '<']) && !shown.contains("-packages/")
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
    line(py, folders, &frames(py, err).ok()?, test)
        .ok()
        .flatten()
}

/// The code and the line of each frame of a raise or of a stack, the innermost last.
pub type Frames = Vec<(Py<PyAny>, usize)>;

/// The frames of `err`, which hold none of what the code held.
pub fn frames(py: Python<'_>, err: &PyErr) -> PyResult<Frames> {
    let mut frames = Vec::new();
    let mut traceback = err.traceback(py).map(Bound::into_any);
    while let Some(entry) = traceback {
        let code = entry.getattr("tb_frame")?.getattr("f_code")?;
        frames.push((code.unbind(), entry.getattr("tb_lineno")?.extract()?));
        traceback = Some(entry.getattr("tb_next")?).filter(|next| !next.is_none());
    }
    Ok(frames)
}

/// What [`of`] says of the raise whose frames [`frames`] gave.
pub fn of_frames(py: Python<'_>, folders: &Folders, frames: &Frames) -> Option<String> {
    line(py, folders, frames, None).ok().flatten()
}

/// The lines that name where a load raised `err`. The first names the line that ran at the top
/// of the module, or of the `__init__.py` of a package around it. The second is the line of
/// [`of`], and comes only when another frame raised.
///
/// It is `None` when every frame lies in the standard library, as for a module that `CPython`
/// cannot compile.
pub fn of_load(py: Python<'_>, folders: &Folders, err: &PyErr) -> Option<String> {
    load_lines(py, folders, err).ok().flatten()
}

fn load_lines(py: Python<'_>, folders: &Folders, err: &PyErr) -> PyResult<Option<String>> {
    let files = Files::new(py, folders)?;
    let frames = frames(py, err)?;
    let Some((top, ran)) = files.outside(py, frames.iter())? else {
        return Ok(None);
    };
    let at = format!("at {}:{ran}", files.shown(folders, &top)?);
    let raised = files
        .outside(py, frames.iter().rev())?
        .filter(|(code, _)| !code.is(&top))
        .map(|(code, lineno)| files.raised(folders, &code, lineno))
        .transpose()?;
    Ok(purba_kit::under(&[at], raised))
}

fn line(
    py: Python<'_>,
    folders: &Folders,
    frames: &Frames,
    test: Option<&Bound<'_, PyAny>>,
) -> PyResult<Option<String>> {
    let files = Files::new(py, folders)?;
    let Some((code, lineno)) = files.outside(py, frames.iter().rev())? else {
        return Ok(None);
    };
    if test.is_some_and(|test| {
        test.getattr("__code__")
            .is_ok_and(|own| is_own(&own, &code).unwrap_or(false))
    }) {
        return Ok(None);
    }
    files.raised(folders, &code, lineno).map(Some)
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

    /// The first of `frames` outside Python's standard library.
    fn outside<'a>(
        &self,
        py: Python<'py>,
        frames: impl Iterator<Item = &'a (Py<PyAny>, usize)>,
    ) -> PyResult<Option<(Bound<'py, PyAny>, usize)>> {
        for (code, lineno) in frames {
            let code = code.bind(py);
            if !self.in_library(&code.getattr("co_filename")?.str()?)? {
                return Ok(Some((code.clone(), *lineno)));
            }
        }
        Ok(None)
    }

    /// The file of `code`, as [`of`] says its path.
    fn shown(&self, folders: &Folders, code: &Bound<'py, PyAny>) -> PyResult<String> {
        let root = folders.root.as_path().into_pyobject(code.py())?.into_any();
        let folder = self.real(&root)?;
        let file = self.real(&code.getattr("co_filename")?)?;
        Ok(file
            .strip_prefix(&format!("{folder}/"))
            .map_or_else(|| file.clone(), str::to_owned))
    }

    /// The line that names `code`, which raised at `lineno`.
    fn raised(
        &self,
        folders: &Folders,
        code: &Bound<'py, PyAny>,
        lineno: usize,
    ) -> PyResult<String> {
        let shown = self.shown(folders, code)?;
        let function: String = code.getattr("co_name")?.extract()?;
        let flags: u32 = code.getattr("co_flags")?.extract()?;
        Ok(if flags & GENERATOR == 0 {
            format!("raised in {function}() at {shown}:{lineno}")
        } else {
            format!("raised inside the generator {function}() at {shown}:{lineno}")
        })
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
