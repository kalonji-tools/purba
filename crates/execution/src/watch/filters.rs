//! The watch of the warning filters. It removes each filter that a library adds, and
//! keeps the words of the first change that it refuses: a filter that the test
//! module's own code adds, or an edit by hand of the list.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use purba_kit::DebuggerOff;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyAnyMethods, PyDict, PyList, PyListMethods, PyTuple};
use pyo3::{Bound, Py, PyAny, PyResult, Python, pyclass, pymethods};

/// The rule that a refused change breaks.
pub const RULE: &str = "a test keeps the filters that the run began with";

/// A change that purba refuses.
enum Refused {
    /// A change whose line purba knows, in these words.
    Named(String),
    /// An edit by hand of the list. The next look names its line.
    Edited,
}

/// What the watch holds of the module and of the case that runs.
struct Now {
    /// The filters that the load began with, which each step puts back.
    held: Option<Py<PyList>>,
    /// Each other list that a function of `warnings` or an open `warns` left. A
    /// `catch_warnings` can put back any of them later. A list that is neither
    /// `held` nor one of them was edited by hand.
    known: Vec<Py<PyList>>,
    /// The list that applied after the last change, and a copy of what it then held.
    /// While that list applies, only an edit by hand can make it differ. `None` when
    /// two threads changed the filters at once.
    last: Option<(Py<PyList>, Py<PyList>)>,
    /// The filters that applied as the outermost import began.
    before_import: Option<Py<PyList>>,
    /// How many imports run now, on any thread.
    imports: usize,
    /// The file of the test module, as its code names it.
    file: String,
    /// The code of the test, while its call runs.
    test: Option<Py<PyAny>>,
    /// The line of the `def` of the test.
    def: usize,
    /// The code of the function that fixtures called last, or `None` when it sits in
    /// another file.
    called: Option<Py<PyAny>>,
    /// The first change that purba refuses since the last take.
    refused: Option<Refused>,
}

static NOW: Mutex<Now> = Mutex::new(Now {
    held: None,
    known: Vec::new(),
    last: None,
    before_import: None,
    imports: 0,
    file: String::new(),
    test: None,
    def: 0,
    called: None,
    refused: None,
});

/// How many imports and changes of the filters run now, on any thread, and how many
/// began. Each can leave a half-changed list in reach of another thread.
static BUSY: AtomicUsize = AtomicUsize::new(0);
static BEGAN: AtomicUsize = AtomicUsize::new(0);

fn now() -> MutexGuard<'static, Now> {
    NOW.lock().unwrap_or_else(PoisonError::into_inner)
}

/// An import or a change of the filters that runs, until it drops. It holds how many
/// began up to it.
struct Busy(usize);

impl Busy {
    fn new() -> Self {
        BUSY.fetch_add(1, Ordering::SeqCst);
        Self(BEGAN.fetch_add(1, Ordering::SeqCst) + 1)
    }

    /// Whether no other one runs, and none began since this one.
    fn alone(&self) -> bool {
        BUSY.load(Ordering::SeqCst) == 1 && BEGAN.load(Ordering::SeqCst) == self.0
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        BUSY.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The list of the filters that apply now and a copy of it, or `None` when they are no
/// list. It asks for no length, since another thread can change it before the copy.
fn applied(py: Python<'_>) -> PyResult<Option<[Bound<'_, PyList>; 2]>> {
    let filters = purba_kit::filters(py)?.cast_into::<PyList>().ok();
    Ok(filters.map(|filters| {
        let copy = filters.get_slice(0, usize::MAX);
        [filters, copy]
    }))
}

/// A copy of the filters that apply now, or `None` when they are no list.
fn copy(py: Python<'_>) -> PyResult<Option<Py<PyList>>> {
    Ok(applied(py)?.map(|[_, copy]| copy.unbind()))
}

/// Whether `filters` equals one of `lists`.
fn is_one_of(filters: &Bound<'_, PyList>, lists: Vec<Py<PyList>>) -> PyResult<bool> {
    for list in lists {
        if filters.eq(list.bind(filters.py()))? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Runs `act`, which changes the filters, and keeps the list that it leaves as one
/// that no edit by hand left. A list that drops can run Python code, so none drops
/// while `NOW` is locked.
fn change<R>(py: Python<'_>, act: impl FnOnce() -> R) -> PyResult<R> {
    let busy = Busy::new();
    let old = now().last.take();
    drop(old);
    let gave = act();
    let alone = busy.alone();
    // A signal handler can raise in the first look, and the change stays.
    let (left, gave) = match applied(py) {
        Ok(left) => (left, Ok(gave)),
        Err(raised) => (applied(py)?, Err(raised)),
    };
    let last = match left {
        Some([list, copy]) => {
            let known = now().known.iter().map(|list| list.clone_ref(py)).collect();
            if !is_one_of(&copy, known)? {
                now().known.push(copy.clone().unbind());
            }
            Some((list.unbind(), copy.unbind()))
        }
        None => None,
    };
    let mut now = now();
    let old = if alone && busy.alone() {
        std::mem::replace(&mut now.last, last)
    } else {
        None
    };
    drop(now);
    drop(old);
    gave
}

/// Whether an edit by hand left the filters that apply now. Gives `false` while an
/// import or a function that changes the filters runs, on any thread.
fn edited(py: Python<'_>) -> PyResult<bool> {
    let began = BEGAN.load(Ordering::SeqCst);
    if BUSY.load(Ordering::SeqCst) > 0 {
        return Ok(false);
    }
    let last = now()
        .last
        .as_ref()
        .map(|(list, copy)| (list.clone_ref(py), copy.clone_ref(py)));
    let filters = applied(py)?;
    if BEGAN.load(Ordering::SeqCst) != began {
        return Ok(false);
    }
    let Some([applies, filters]) = filters else {
        return Ok(true);
    };
    if let Some((last, left)) = last
        && applies.is(&last)
    {
        // A library can put the filters back by hand itself.
        let lists = std::iter::once(left).chain(to_put_back(py)).collect();
        return Ok(!is_one_of(&filters, lists)?);
    }
    let known = {
        let now = now();
        now.held
            .iter()
            .chain(&now.known)
            .map(|list| list.clone_ref(py))
            .chain(purba_kit::owned(py))
            .collect()
    };
    Ok(!is_one_of(&filters, known)?)
}

/// Refuses an edit by hand, if one left the filters that apply now.
fn refuse_an_edit(py: Python<'_>) -> PyResult<()> {
    if edited(py)? {
        now().refused.get_or_insert(Refused::Edited);
    }
    Ok(())
}

/// Calls `real`, the function that an object of this file took the place of. The
/// object keeps the debugger off around it when the tester's code called the object,
/// as `by_tester` says, and the debugger is then on in `real`.
fn call_real(
    real: &Py<PyAny>,
    by_tester: bool,
    args: &Bound<'_, PyTuple>,
    kwargs: Option<&Bound<'_, PyDict>>,
) -> PyResult<Py<PyAny>> {
    let py = args.py();
    if by_tester {
        purba_kit::tester(py, || real.call(py, args, kwargs))
    } else {
        real.call(py, args, kwargs)
    }
}

/// Takes the place of a function of `warnings` that changes the filters.
#[pyclass(frozen)]
struct Changes {
    real: Py<PyAny>,
}

#[pymethods]
impl Changes {
    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(
        &self,
        py: Python<'_>,
        args: &Bound<'_, PyTuple>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<Py<PyAny>> {
        let by_tester = purba_kit::runs_tester();
        let _off = by_tester.then(|| DebuggerOff::new(py));
        refuse_an_edit(py)?;
        if let Some(words) = added(py)? {
            now().refused.get_or_insert(Refused::Named(words));
        }
        change(py, || call_real(&self.real, by_tester, args, kwargs))?
    }
}

/// The words of the line of the test module that calls `warnings` now, or `None`
/// when a library calls it. The caller is the first frame outside `warnings` and
/// `contextlib`. A call that the test reaches names the line of the test too.
fn added(py: Python<'_>) -> PyResult<Option<String>> {
    let (file, test) = {
        let now = now();
        (
            now.file.clone(),
            now.test.as_ref().map(|test| test.clone_ref(py)),
        )
    };
    // A thread that `_thread` starts can call `resetwarnings` from no frame.
    let Ok(innermost) = py.import("sys")?.call_method1("_getframe", (0,)) else {
        return Ok(None);
    };
    let caller = outward(innermost, |frame| {
        let name = frame
            .getattr("f_globals")?
            .call_method1("get", ("__name__",))?;
        let name: Option<String> = name.extract().unwrap_or_default();
        Ok(!matches!(
            name.as_deref(),
            Some("warnings" | "_py_warnings" | "contextlib")
        ))
    })?;
    let Some(caller) = caller else {
        return Ok(None);
    };
    let code = caller.getattr("f_code")?;
    if !code.getattr("co_filename")?.eq(&file)? {
        return Ok(None);
    }
    let line: usize = caller.getattr("f_lineno")?.extract()?;
    // A decorator from another file can run the test, so the outermost frame in
    // the module's file stands for the test.
    let mut outermost = caller.clone();
    let run = match test {
        Some(test) => outward(caller.clone(), |frame| {
            let code = frame.getattr("f_code")?;
            if code.getattr("co_filename")?.eq(&file)? {
                outermost = frame.clone();
            }
            Ok(code.is(&test))
        })?,
        None => None,
    };
    let reaches = run.map(|_| outermost).filter(|test| !test.is(&caller));
    Ok(Some(match reaches {
        Some(test) => {
            let reaches: usize = test.getattr("f_lineno")?.extract()?;
            let name: String = code.getattr("co_name")?.extract()?;
            words(&format!(
                "line {reaches} reaches line {line} of {name}, which"
            ))
        }
        None => words(&format!("line {line}")),
    }))
}

/// The words of a refused change that sits at `place`.
fn words(place: &str) -> String {
    format!("{place} replaced the warning filters, and {RULE}")
}

/// The first frame from `frame` out that `is` accepts.
fn outward<'py>(
    mut frame: Bound<'py, PyAny>,
    mut is: impl FnMut(&Bound<'py, PyAny>) -> PyResult<bool>,
) -> PyResult<Option<Bound<'py, PyAny>>> {
    while !frame.is_none() {
        if is(&frame)? {
            return Ok(Some(frame));
        }
        frame = frame.getattr("f_back")?;
    }
    Ok(None)
}

/// Takes the place of `_find_and_load` of `_frozen_importlib`, which each import of
/// a module that is not loaded yet calls. As the outermost import ends, also by a
/// raise, it puts back the filters that applied as that import began. Imports on
/// two threads that overlap count as one.
#[pyclass(frozen)]
struct Loads {
    real: Py<PyAny>,
}

#[pymethods]
impl Loads {
    #[pyo3(signature = (*args, **kwargs))]
    fn __call__(
        &self,
        py: Python<'_>,
        args: &Bound<'_, PyTuple>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<Py<PyAny>> {
        let by_tester = purba_kit::runs_tester();
        let _off = by_tester.then(|| DebuggerOff::new(py));
        // The look imports `warnings` itself where the test took it out of
        // `sys.modules`, so that import looks at nothing.
        let looks = !args.get_item(0)?.eq("warnings")?;
        let mut before = if looks && now().imports == 0 {
            refuse_an_edit(py)?;
            copy(py)?
        } else {
            None
        };
        let busy = Busy::new();
        {
            let mut now = now();
            now.imports += 1;
            if now.before_import.is_none() {
                std::mem::swap(&mut now.before_import, &mut before);
            }
        }
        let gave = call_real(&self.real, by_tester, args, kwargs);
        let before = {
            let mut now = now();
            now.imports = now.imports.saturating_sub(1);
            if now.imports == 0 {
                now.before_import.take()
            } else {
                None
            }
        };
        if let Some(before) = before {
            change(py, || {
                drop(busy);
                purba_kit::set_filters(py, before.bind(py))
            })??;
        }
        gave
    }
}

/// Puts the filter `always` first, so that each warning shows whatever filters
/// `PYTHONWARNINGS` or `-W` set. Holds the filters that then apply, before the
/// module of `file` loads. The first call in a process, or in a process that it
/// forked from, puts each object of this file in its place.
///
/// # Errors
///
/// Python lacks a function that purba needs. Most are private names of `CPython`.
/// The error names the one that is not there.
pub fn begin(py: Python<'_>, file: &str) -> PyResult<()> {
    static PLACED: PyOnceLock<()> = PyOnceLock::new();
    PLACED.get_or_try_init(py, || {
        let warnings = py.import("warnings")?;
        // The kit calls it after each write.
        warnings.getattr("_filters_mutated")?;
        for name in ["_add_filter", "resetwarnings"] {
            let real = warnings.getattr(name)?.unbind();
            warnings.setattr(name, Py::new(py, Changes { real })?)?;
        }
        let importlib = py.import("_frozen_importlib")?;
        let real = importlib.getattr("_find_and_load")?.unbind();
        importlib.setattr("_find_and_load", Py::new(py, Loads { real })?)
    })?;
    py.import("warnings")?
        .call_method1("simplefilter", ("always",))?;
    let held = copy(py)?;
    let mut now = now();
    let old = (
        std::mem::replace(&mut now.held, held),
        std::mem::take(&mut now.known),
        now.last.take(),
    );
    now.refused = None;
    file.clone_into(&mut now.file);
    drop(now);
    drop(old);
    Ok(())
}

/// Says that the module loaded, and puts the filters back. Gives whether it changed
/// them in a way that purba refuses. The words of a load name no line.
///
/// # Errors
///
/// A signal handler raised, or Python could not compare the filters.
pub fn load_ended(py: Python<'_>) -> PyResult<bool> {
    passed(py, 0).map(|refused| refused.is_some())
}

/// Says that this process begins. No import of the process that it forked from runs
/// here, since a fork keeps only the thread that called it.
pub fn start() {
    let busy = BUSY.swap(0, Ordering::SeqCst) > 0;
    let mut now = now();
    now.imports = 0;
    let before = now.before_import.take();
    let last = if busy { now.last.take() } else { None };
    drop(now);
    drop((before, last));
}

/// Says that the case of the test whose `def` is at line `def` begins.
pub fn case(def: usize) {
    let mut now = now();
    now.def = def;
    now.called = None;
}

/// Says that the call of the test of `code` runs, or with `None` that it ended.
pub fn runs(code: Option<Py<PyAny>>) {
    now().test = code;
}

/// Says that fixtures calls the function of `code` next. Refuses an edit by hand
/// since the last look, at the line of the function that fixtures called before.
///
/// # Errors
///
/// A signal handler raised, or Python could not compare the filters.
pub fn calls(py: Python<'_>, code: Option<&Bound<'_, PyAny>>) -> PyResult<()> {
    look(py, || line_of_called(py))?;
    let file = now().file.clone();
    let code = match code {
        Some(code) if code.getattr("co_filename")?.eq(file)? => Some(code.clone().unbind()),
        _ => None,
    };
    now().called = code;
    Ok(())
}

/// The line of the `def` of the function that fixtures called last, or of the test
/// when that function has no line in the module.
fn line_of_called(py: Python<'_>) -> usize {
    let (file, def, code) = {
        let now = now();
        let code = now.called.as_ref().map(|code| code.clone_ref(py));
        (now.file.clone(), now.def, code)
    };
    let first = code.and_then(|code| {
        let first = code.bind(py).getattr("co_firstlineno").ok()?;
        first.extract::<usize>().ok()
    });
    first.map_or(def, |first| def_from(&file, first))
}

/// The line of the `def` of the code that begins at line `first` of `file`. Python
/// begins the code of a decorated function at its first decorator.
fn def_from(file: &str, first: usize) -> usize {
    let source = std::fs::read(file).unwrap_or_default();
    let source = String::from_utf8_lossy(&source);
    let mut lines = (1..).zip(source.lines()).skip(first.saturating_sub(1));
    let decorated = |(_, line): &(usize, &str)| line.trim_start().starts_with('@');
    if !lines.clone().next().is_some_and(|line| decorated(&line)) {
        return first;
    }
    let def = lines.find(|(_, line)| {
        let mut words = line.split_whitespace();
        matches!(
            (words.next(), words.next()),
            (Some("def"), _) | (Some("async"), Some("def"))
        )
    });
    def.map_or(first, |(at, _)| at)
}

/// Refuses an edit by hand since the last look, at the line that `line` gives.
fn look(py: Python<'_>, line: impl FnOnce() -> usize) -> PyResult<()> {
    refuse_an_edit(py)?;
    if !matches!(now().refused, Some(Refused::Edited)) {
        return Ok(());
    }
    let words = words(&format!("line {}", line()));
    now().refused = Some(Refused::Named(words));
    Ok(())
}

/// The filters that the innermost open `warns` set, or else those held.
fn to_put_back(py: Python<'_>) -> Option<Py<PyList>> {
    purba_kit::owned(py).or_else(|| now().held.as_ref().map(|held| held.clone_ref(py)))
}

/// Puts back the filters that [`to_put_back`] gives.
///
/// # Errors
///
/// A signal handler raised, or Python could not compare the filters.
pub fn put_back(py: Python<'_>) -> PyResult<()> {
    to_put_back(py).map_or(Ok(()), |to| {
        change(py, || purba_kit::set_filters(py, to.bind(py)))?
    })
}

/// Says that the step of the test at `line` ended, and puts the filters back. Gives
/// the words of the first change that it refuses since the last take.
///
/// # Errors
///
/// A signal handler raised, or Python could not compare the filters.
pub fn passed(py: Python<'_>, line: usize) -> PyResult<Option<String>> {
    look(py, || line)?;
    put_back(py)?;
    Ok(take())
}

/// Puts the filters back after a step of a case, and gives what [`passed`] gives.
/// `fixtures` says whether fixtures called the code of the step. If so, it refuses an
/// edit by hand at the line of the function that fixtures called last.
///
/// No code of the tester runs here, so a raise of a signal handler ends nothing.
pub fn end_step(py: Python<'_>, fixtures: bool) -> Option<String> {
    if fixtures {
        drop(look(py, || line_of_called(py)));
    }
    drop(put_back(py));
    take()
}

/// The words of the first change refused since the last take. An edit by hand that
/// no look named has none: the statement that made it raised, and that raise shows.
fn take() -> Option<String> {
    let refused = now().refused.take();
    match refused {
        Some(Refused::Named(words)) => Some(words),
        Some(Refused::Edited) | None => None,
    }
}
