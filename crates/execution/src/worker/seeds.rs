//! The seeds of a process of a run. Before a module loads, and before each
//! case, each generator that the tester leaves unseeded gets a seed from the
//! seed of the run.
//!
//! What takes the place of a function of `random` or of numpy is Rust, because
//! a debugger of the tester stops in each function of Python.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use pyo3::sync::PyOnceLock;
use pyo3::types::{
    PyAnyMethods, PyCFunction, PyDict, PyDictMethods, PyListMethods, PyTuple, PyTupleMethods,
};
use pyo3::{Bound, Py, PyAny, PyResult, Python, pyclass, pyfunction, pymethods, wrap_pyfunction};

use crate::process;

const NUMPY: &str = "numpy.random";

/// Python's own functions, and what they draw from.
struct Own {
    /// The generator that `random.random()` and its like share.
    shared: Py<PyAny>,
    /// `Random.seed` and `Random.setstate`.
    seed: Py<PyAny>,
    setstate: Py<PyAny>,
    /// The three functions of C that `Random.seed`, `Random.getstate` and
    /// `Random.setstate` call. A debugger of the tester sees none of them.
    put_seed: Py<PyAny>,
    state: Py<PyAny>,
    put_state: Py<PyAny>,
    /// It gives a seed to each generator that code builds with none.
    source: Py<PyAny>,
}

impl Own {
    /// Gives `generator` the seed `key`, as `Random.seed` does with a number.
    fn reseed(&self, py: Python<'_>, generator: &Py<PyAny>, key: u128) -> PyResult<()> {
        self.put_seed.call1(py, (generator, key))?;
        generator.setattr(py, "gauss_next", py.None())
    }
}

static PYTHON: PyOnceLock<Own> = PyOnceLock::new();

/// numpy's own `numpy.random.seed`, once numpy loaded.
static NUMPY_SEED: PyOnceLock<Py<PyAny>> = PyOnceLock::new();

/// The state of `shared` that purba's own fork keeps for its child.
static HELD: Mutex<Option<(Py<PyAny>, Py<PyAny>)>> = Mutex::new(None);

static NOW: Mutex<Now> = Mutex::new(Now {
    key: 0,
    loading: None,
    built: 0,
    kept: BTreeMap::new(),
    random_stays: false,
    numpy_stays: false,
    forks: 0,
    of_libraries: (0, BTreeMap::new()),
});

/// What the process seeds from now.
struct Now {
    /// The hash of the run's seed and of what loads or runs.
    key: u64,
    /// The file of the module that loads.
    loading: Option<String>,
    /// How many generators the load built with no seed.
    built: u64,
    /// Each of them that still has none, by its address: its place in the load,
    /// and a weak reference to it.
    kept: BTreeMap<usize, (u64, Py<PyAny>)>,
    /// Whether the module gave the shared generator a seed as it loaded.
    random_stays: bool,
    numpy_stays: bool,
    /// How many processes the tester's code forked.
    forks: u64,
    /// What `built` and `kept` were as the holder forked this zygote.
    of_libraries: (u64, BTreeMap<usize, (u64, Py<PyAny>)>),
}

impl Now {
    /// Keeps the generator at `address`, which the load built with no seed.
    fn keep(&mut self, address: usize, weak: Py<PyAny>) {
        self.built += 1;
        self.kept.insert(address, (self.built, weak));
    }
}

fn now() -> MutexGuard<'static, Now> {
    NOW.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The FNV-1a hash of `seed` and of each of `names`:
/// <https://www.rfc-editor.org/info/rfc9923/>
/// Rust can change the hash of its `DefaultHasher` in each release, and a seed
/// that a run printed must then still draw the same.
fn key(seed: u64, names: &[&[u8]]) -> u64 {
    // No path and no name holds a zero byte.
    let names = names
        .iter()
        .flat_map(|name| name.iter().copied().chain([0]));
    seed.to_le_bytes()
        .into_iter()
        .chain(names)
        .fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
}

/// The seed of the generator `index` under `key`. The source has the index 0.
fn of(key: u64, index: u64) -> u128 {
    u128::from(key) << 64 | u128::from(index)
}

/// Seeds for the import of the library `name` in a holder, under the seed `run`. Each
/// generator that the library builds with no seed stays kept, as in a load.
pub fn library(py: Python<'_>, run: u32, name: &str) -> PyResult<()> {
    let own = python(py)?;
    let key = key(run.into(), &[b"a library", name.as_bytes()]);
    {
        let mut now = now();
        now.key = key;
        // No file has an empty name.
        now.loading = Some(String::new());
    }
    seed_each(py, own, key)
}

/// In a zygote that a holder forked: the load starts from what the libraries built.
pub fn hold() {
    let mut now = now();
    now.of_libraries = (now.built, std::mem::take(&mut now.kept));
}

/// Seeds for the load of `module`, a path from the root whose file is at
/// `file`, under the seed `run`.
///
/// # Errors
///
/// Python has no `random` with the functions that purba replaces.
pub fn load(py: Python<'_>, run: u32, module: &Path, file: &Path) -> PyResult<()> {
    let own = python(py)?;
    let key = key(run.into(), &[module.as_os_str().as_encoded_bytes()]);
    {
        let mut now = now();
        now.key = key;
        now.loading = Some(file.to_string_lossy().into_owned());
        now.built = now.of_libraries.0;
        let kept = now.of_libraries.1.iter();
        now.kept = kept
            .map(|(at, (index, weak))| (*at, (*index, weak.clone_ref(py))))
            .collect();
        now.random_stays = false;
        now.numpy_stays = false;
    }
    // A program that calls purba's `_main` can have loaded numpy.
    if NUMPY_SEED.get(py).is_none()
        && let Ok(numpy) = py.import("sys")?.getattr("modules")?.get_item(NUMPY)
    {
        drop(replace_in_numpy(&numpy));
    }
    seed_each(py, own, key)
}

/// Seeds for a case or its replay: the case `case` of the test `function` in
/// `module`, a path from the root, under the seed `run`.
///
/// # Errors
///
/// Python refused a seed.
pub fn case(
    py: Python<'_>,
    run: u32,
    module: &Path,
    function: &str,
    case: Option<&str>,
) -> PyResult<()> {
    let module = module.as_os_str().as_encoded_bytes();
    let names = [
        module,
        function.as_bytes(),
        case.unwrap_or_default().as_bytes(),
    ];
    let key = key(run.into(), &names);
    {
        let mut now = now();
        now.key = key;
        now.loading = None;
    }
    seed_each(py, python(py)?, key)
}

/// Seeds the source, and each generator that the tester left unseeded.
fn seed_each(py: Python<'_>, own: &Own, key: u64) -> PyResult<()> {
    let (random, numpy, kept) = {
        let now = now();
        let kept: Vec<_> = now
            .kept
            .values()
            .map(|(index, generator)| (*index, generator.clone_ref(py)))
            .collect();
        (!now.random_stays, !now.numpy_stays, kept)
    };
    own.source.call_method1(py, "seed", (of(key, 0),))?;
    if random {
        own.reseed(py, &own.shared, key.into())?;
    }
    if numpy {
        seed_numpy(py, key);
    }
    for (index, generator) in kept {
        let generator = generator.call0(py)?;
        if !generator.is_none(py) {
            own.reseed(py, &generator, of(key, index))?;
        }
    }
    Ok(())
}

/// Seeds numpy's shared generator, once numpy loaded. Its seed has 32 bits.
fn seed_numpy(py: Python<'_>, key: u64) {
    if let Some(seed) = NUMPY_SEED.get(py) {
        // It refuses a seed where the tester gave numpy another bit generator:
        // https://github.com/numpy/numpy/blob/v2.3.0/numpy/random/mtrand.pyx#L252-L253
        drop(seed.call1(py, (key & u64::from(u32::MAX),)));
    }
}

/// Python's own functions. The first call imports `random`, and puts purba's
/// functions in place.
fn python(py: Python<'_>) -> PyResult<&'static Own> {
    PYTHON.get_or_try_init(py, || {
        let random = py.import("random")?;
        let class = random.getattr("Random")?;
        let shared = random.getattr("_inst")?;
        let native = py.import("_random")?.getattr("Random")?;
        let own = Own {
            seed: class.getattr("seed")?.unbind(),
            setstate: class.getattr("setstate")?.unbind(),
            put_seed: native.getattr("seed")?.unbind(),
            state: native.getattr("getstate")?.unbind(),
            put_state: native.getattr("setstate")?.unbind(),
            source: native.call0()?.unbind(),
            shared: shared.clone().unbind(),
        };
        class.setattr(
            "seed",
            Method(wrap_pyfunction!(seed, py)?.into_any().unbind()),
        )?;
        class.setattr(
            "setstate",
            Method(wrap_pyfunction!(setstate, py)?.into_any().unbind()),
        )?;
        random.setattr("seed", shared.getattr("seed")?)?;
        random.setattr("setstate", shared.getattr("setstate")?)?;
        // Python calls these after the function that `random` registered, which
        // gives the shared generator a new seed in each child.
        let hooks = PyDict::new(py);
        hooks.set_item("before", closure(py, |args, _| before_fork(args.py()))?)?;
        hooks.set_item(
            "after_in_child",
            closure(py, |args, _| in_child(args.py()))?,
        )?;
        py.import("os")?
            .getattr("register_at_fork")?
            .call((), Some(&hooks))?;
        py.import("sys")?
            .getattr("meta_path")?
            .call_method1("insert", (0, NumpyFinder))?;
        Ok(own)
    })
}

/// A function of Python that runs `work`.
fn closure<'py, R>(
    py: Python<'py>,
    work: impl Fn(&Bound<'_, PyTuple>, Option<&Bound<'_, PyDict>>) -> PyResult<R>
    + Send
    + Sync
    + 'static,
) -> PyResult<Bound<'py, PyCFunction>>
where
    R: for<'a> pyo3::IntoPyObject<'a> + Send + 'static,
{
    PyCFunction::new_closure(py, None, None, work)
}

/// A function that binds as a method, which a function of Rust does not.
#[pyclass(frozen)]
struct Method(Py<PyAny>);

#[pymethods]
impl Method {
    fn __get__<'py>(
        &self,
        py: Python<'py>,
        object: Option<&Bound<'py, PyAny>>,
        _class: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        match object {
            Some(object) => py
                .import("types")?
                .getattr("MethodType")?
                .call1((&self.0, object)),
            None => Ok(self.0.bind(py).clone()),
        }
    }
}

/// `Random.seed`, but for a call with no seed, which takes one from the source.
#[pyfunction]
#[pyo3(signature = (generator, a=None, version=None))]
fn seed(
    generator: &Bound<'_, PyAny>,
    a: Option<&Bound<'_, PyAny>>,
    version: Option<&Bound<'_, PyAny>>,
) -> PyResult<()> {
    let py = generator.py();
    let own = python(py)?;
    let drawn = match a {
        Some(a) => a.clone(),
        None => draw(py, own, 128)?,
    };
    match version {
        Some(version) => own.seed.call1(py, (generator, drawn, version))?,
        None => own.seed.call1(py, (generator, drawn))?,
    };
    took(generator, own, a.is_some())
}

/// `Random.setstate`.
#[pyfunction]
fn setstate(generator: &Bound<'_, PyAny>, state: &Bound<'_, PyAny>) -> PyResult<()> {
    let py = generator.py();
    let own = python(py)?;
    own.setstate.call1(py, (generator, state))?;
    took(generator, own, true)
}

fn draw<'py>(py: Python<'py>, own: &Own, bits: u32) -> PyResult<Bound<'py, PyAny>> {
    own.source.bind(py).call_method1("getrandbits", (bits,))
}

/// Notes that `generator` took a seed, which the tester's code `gave` or purba
/// drew. The last seed that a generator takes as the module loads decides
/// whether it stays.
fn took(generator: &Bound<'_, PyAny>, own: &Own, gave: bool) -> PyResult<()> {
    let py = generator.py();
    if generator.is(&own.shared) {
        let stays = gave && module_asks(py)?;
        now().random_stays = stays;
        return Ok(());
    }
    let address = generator.as_ptr() as usize;
    if gave {
        now().kept.remove(&address);
        return Ok(());
    }
    if now().loading.is_none() {
        return Ok(());
    }
    let weak = py.import("weakref")?.getattr("ref")?.call1((generator,))?;
    now().keep(address, weak.unbind());
    Ok(())
}

/// Whether the code of the module that loads now asks for a seed, directly or
/// through a helper that it calls, and no import that it makes.
fn module_asks(py: Python<'_>) -> PyResult<bool> {
    let Some(file) = now().loading.clone() else {
        return Ok(false);
    };
    let mut frame = py.import("sys")?.getattr("_getframe")?.call0()?;
    while !frame.is_none() {
        let name: String = frame.getattr("f_code")?.getattr("co_filename")?.extract()?;
        if name == file {
            return Ok(true);
        }
        if name.starts_with("<frozen importlib") {
            return Ok(false);
        }
        frame = frame.getattr("f_back")?;
    }
    Ok(false)
}

/// Before a fork. purba's own child keeps the shared generator of this process.
fn before_fork(py: Python<'_>) -> PyResult<()> {
    if !process::own() {
        now().forks += 1;
        return Ok(());
    }
    let own = python(py)?;
    let state = own.state.call1(py, (&own.shared,))?;
    let gauss = own.shared.getattr(py, "gauss_next")?;
    *HELD.lock().unwrap_or_else(PoisonError::into_inner) = Some((state, gauss));
    Ok(())
}

/// In the child of a fork. A child of the tester's code draws from a key of its
/// own.
fn in_child(py: Python<'_>) -> PyResult<()> {
    let own = python(py)?;
    if process::own() {
        let held = HELD.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some((state, gauss)) = held {
            own.put_state.call1(py, (&own.shared, state))?;
            own.shared.setattr(py, "gauss_next", gauss)?;
        }
        return Ok(());
    }
    let key = {
        let mut now = now();
        now.key = key(now.key, &[&now.forks.to_le_bytes()]);
        now.forks = 0;
        now.key
    };
    own.source.call_method1(py, "seed", (of(key, 0),))?;
    own.reseed(py, &own.shared, key.into())
}

/// The first finder of `sys.meta_path`. It finds `numpy.random` through the
/// others, so that purba replaces its functions once its body ran.
#[pyclass(frozen)]
struct NumpyFinder;

#[pymethods]
impl NumpyFinder {
    #[pyo3(signature = (name, path=None, target=None))]
    fn find_spec<'py>(
        slf: &Bound<'py, Self>,
        name: &str,
        path: Option<&Bound<'py, PyAny>>,
        target: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Option<Bound<'py, PyAny>>> {
        if name != NUMPY {
            return Ok(None);
        }
        let py = slf.py();
        for finder in py.import("sys")?.getattr("meta_path")?.try_iter()? {
            let finder = finder?;
            if finder.is(slf) {
                continue;
            }
            let spec = finder.call_method1("find_spec", (name, path, target))?;
            if spec.is_none() {
                continue;
            }
            let loader = spec.getattr("loader")?;
            let own = loader.getattr("exec_module")?.unbind();
            let exec = closure(py, move |args, _| {
                own.call1(args.py(), args)?;
                // Without its functions, numpy still loads, and purba does not seed it.
                drop(replace_in_numpy(&args.get_item(0)?));
                Ok(())
            })?;
            loader.setattr("exec_module", exec)?;
            return Ok(Some(spec));
        }
        Ok(None)
    }
}

/// Replaces the functions of `numpy`, the module `numpy.random`, by which its
/// generators take a seed, and seeds the shared one.
fn replace_in_numpy(numpy: &Bound<'_, PyAny>) -> PyResult<()> {
    let py = numpy.py();
    let seed = numpy.getattr("seed")?;
    let set_state = numpy.getattr("set_state")?;
    let randbits = closure(py, |args, _| {
        let py = args.py();
        Ok(draw(py, python(py)?, args.get_item(0)?.extract()?)?.unbind())
    })?;
    numpy
        .getattr("bit_generator")?
        .setattr("randbits", randbits)?;
    numpy.setattr("seed", noted(&seed)?)?;
    numpy.setattr("set_state", noted(&set_state)?)?;
    let _ = NUMPY_SEED.set(py, seed.unbind());
    seed_numpy(py, now().key);
    Ok(())
}

/// `function` of numpy, which gives the shared generator a seed or a state, and
/// then notes whether it stays.
fn noted<'py>(function: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyCFunction>> {
    let own = function.clone().unbind();
    closure(function.py(), move |args, named| {
        let py = args.py();
        let given = own.call(py, args, named)?;
        let gave = args.iter().any(|value| !value.is_none())
            || named.is_some_and(|named| named.values().iter().any(|value| !value.is_none()));
        let stays = gave && module_asks(py)?;
        now().numpy_stays = stays;
        Ok(given)
    })
}

#[cfg(test)]
mod tests {
    use super::key;

    /// Python computed the number, with a hash that gives the test vectors of
    /// <https://www.rfc-editor.org/info/rfc9923/>.
    #[test]
    fn a_seed_gives_the_same_key_in_each_release_of_purba() {
        assert_eq!(
            key(81, &[b"tests/test_a.py"]),
            0x48bc_b4cd_a1c9_575d,
            "the key of a module under the seed 81"
        );
    }
}
