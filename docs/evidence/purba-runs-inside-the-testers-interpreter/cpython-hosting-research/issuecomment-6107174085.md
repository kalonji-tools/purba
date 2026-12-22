## Findings

The three arrangements differ most in one fact: which interpreter runs the tester's code. As an extension module, purba runs inside the tester's own CPython, so the tester's virtual environment and compiled packages load with no extra step. A Rust host that loads the tester's `libpython` can reach that same interpreter. But it must find a shared `libpython` of the exact minor version, and CPython's path rules then decide which environment it joins. A Rust host that ships its own CPython runs a different interpreter. Compiled packages in the tester's environment load only when its version and threading variant match the bundled one. All three arrangements can read and select tests as text before any test module is imported. Only the two host arrangements can do it before an interpreter exists. So CPython stays outside purba in the first two arrangements, and comes inside purba only in the third.

**Tiers:** [A] read or run this session, with the file and tag shown. [B] relayed, not re-verified. [C] could not be established.

### Sources and liveness

Each tree was cloned at the release tag shown. Dates come from the GitHub API on 2026-10-11.

| Source | Read at | Default branch, last commit | Latest release |
|---|---|---|---|
| [CPython](https://github.com/python/cpython/tree/v3.15.0) | `v3.15.0` | `main` 2026-10-10 | `v3.15.0` tag, commit dated 2026-10-09 (no GitHub release object) |
| [PEP 513](https://github.com/python/peps/blob/545c670f1e986162eb7161d63c944108e504bd09/peps/pep-0513.rst?plain=1#L217-L244) | `python/peps` at `545c670` | n/a | n/a |
| [PyO3](https://github.com/PyO3/pyo3/tree/v0.29.3) | `v0.29.3` | `main` 2026-10-09 | `v0.29.3` 2026-09-30 |
| [maturin](https://github.com/PyO3/maturin/tree/v1.15.0) | `v1.15.0` | `main` 2026-10-08 | `v1.15.0` 2026-08-24 |
| [python-build-standalone](https://github.com/astral-sh/python-build-standalone/tree/20261009) | `20261009` | `main` 2026-10-09 | `20261009` 2026-10-09 |
| [uv](https://github.com/astral-sh/uv/tree/0.13.0) | `0.13.0` | `main` 2026-10-10 | `0.13.0` 2026-10-09 |
| [pyapp](https://github.com/ofek/pyapp/tree/v0.29.0) | `v0.29.0` | `master` 2026-08-10 | `v0.29.0` 2025-10-15 |
| [PyOxidizer](https://github.com/indygreg/PyOxidizer/tree/42513bf0417cf61bf879be7360d55ae3d3bf2637) | `pyoxidizer/0.24.0` | `main` 2024-11-03 | `pyoxidizer/0.24.0` 2022-12-30 |
| [karva](https://github.com/MatthewMckee4/karva/tree/0.0.1-alpha.12) | `0.0.1-alpha.12` | `main` 2026-10-08 | `0.0.1-alpha.12` 2026-08-18, a pre-release. No full release exists. |
| [rtest](https://github.com/hughhan1/rtest/tree/v0.0.46) | `v0.0.46` | `main` 2026-07-23 | `v0.0.46` 2026-02-20 |
| [cargo-nextest](https://github.com/nextest-rs/nextest/tree/cargo-nextest-0.9.148) | `cargo-nextest-0.9.148` | `main` 2026-10-11 | `cargo-nextest-0.9.148` 2026-10-08 |
| [purba](https://github.com/kalonji-tools/purba/tree/991e27f4e35f6008e1f3d391e47a4eedb1344545) | `main` at `991e27f` | n/a | none |

### 1. Does the test run on the tester's interpreter and packages?

| | Extension module | Rust host, tester's `libpython` | Rust host, own CPython |
|---|---|---|---|
| Interpreter that runs the test | The tester's | The tester's build, inside purba's process | purba's bundled build |
| Tester's virtual environment | Yes, already active | Only if the configured executable sits in the environment | Only if purba adds its paths |
| Compiled packages such as `numpy` | Yes | Yes, if `libpython`'s symbols are global | Only on an exact version and variant match |
| `sys.executable` | The tester's `python` | Whatever purba configures | The bundled `python` |

**Extension module.**
- A console script runs under the environment's own interpreter. maturin's guide shows `argv[0]` as `/home/ferris/.venv/bin/python` for an entry point. [A] [maturin `guide/src/bindings.md` L114-L125](https://github.com/PyO3/maturin/blob/v1.15.0/guide/src/bindings.md?plain=1#L114-L125)

**Rust host that loads the tester's `libpython`.**
- CPython finds a virtual environment only through the executable's location. `getpath.py` reads `pyvenv.cfg` next to the executable, or one level above it. [A] [`Modules/getpath.py` L340-L380](https://github.com/python/cpython/blob/v3.15.0/Modules/getpath.py#L340-L380)
- `getpath.py` never reads `VIRTUAL_ENV`. A search of the file finds zero matches. [A] same file
- With no `argv`, `program_name` falls back to `python3`, and `getpath.py` resolves it on `PATH`. [A] [`Doc/c-api/init_config.rst` L1744-L1760](https://github.com/python/cpython/blob/v3.15.0/Doc/c-api/init_config.rst?plain=1#L1744-L1760), [`Modules/getpath.py` L281-L289](https://github.com/python/cpython/blob/v3.15.0/Modules/getpath.py#L281-L289)
- PyO3 starts the interpreter with `Py_InitializeEx(0)` and sets no `argv`. [A] [`src/interpreter_lifecycle.rs` L17](https://github.com/PyO3/pyo3/blob/v0.29.3/src/interpreter_lifecycle.rs#L17)
- So with PyO3's defaults, the first `python3` on `PATH` decides the environment. This chain was read, not run. [A for each step; the combined behaviour is not run]
- manylinux extensions must not link `libpython`. They take its symbols from the host process. [A] [PEP 513 L217-L244](https://github.com/python/peps/blob/545c670f1e986162eb7161d63c944108e504bd09/peps/pep-0513.rst?plain=1#L217-L244)
- A host that loads CPython with `dlopen()` but without `RTLD_GLOBAL` cannot load those extensions. [A] PEP 513, same lines
- PyOxidizer 0.24.0 fixed this failure in its own binaries. Extension imports had failed with `undefined symbol` errors. [A] [`pyoxidizer_history.rst` L29-L55](https://github.com/indygreg/PyOxidizer/blob/42513bf0417cf61bf879be7360d55ae3d3bf2637/pyoxidizer/docs/pyoxidizer_history.rst?plain=1#L29-L55)
- `multiprocessing` starts children with `sys.executable`. Its docs say embedders will probably need `set_executable()`. [A] [`Doc/library/multiprocessing.rst` L1222-L1230](https://github.com/python/cpython/blob/v3.15.0/Doc/library/multiprocessing.rst?plain=1#L1222-L1230)

**Rust host that ships its own CPython.**
- The import system accepts only the running interpreter's suffixes. CPython 3.12.14 accepts `.cpython-312-x86_64-linux-gnu.so`, `.abi3.so` and `.so`. [A] run here: `importlib.machinery.EXTENSION_SUFFIXES`
- A free-threaded CPython 3.14.7 accepts `.cpython-314t-x86_64-linux-gnu.so`, `.abi3.so` and `.so`. [A] run here
- So a `cp312` `numpy` in the tester's environment does not load into a bundled 3.13 or 3.14t. [A, from the suffix lists; not run against `numpy`]
- python-build-standalone links `libedit`, not `readline`, on Linux. Some behaviour differs from a distribution's build. [A] [`docs/quirks.md` L127-L140](https://github.com/astral-sh/python-build-standalone/blob/20261009/docs/quirks.md?plain=1#L127-L140)
- Its `sysconfig` keeps build-time paths. The 3.12.15 archive records `prefix` as `/install`. [A] [`docs/quirks.md` L142-L190](https://github.com/astral-sh/python-build-standalone/blob/20261009/docs/quirks.md?plain=1#L142-L190), and read here from `_sysconfigdata__linux_x86_64-linux-gnu.py` in the archive

### 2. What must purba find at start-up, and what fails?

| | Extension module | Rust host, tester's `libpython` | Rust host, own CPython |
|---|---|---|---|
| Must find | Nothing. The interpreter loads purba. | A shared `libpython` of the exact `X.Y`, then the stdlib and the environment | Its own bundled tree |
| First failure | The installer finds no matching wheel | The OS loader cannot find `libpython` [A]; this happens before `main` [B] | A compiled package fails at import, during the run |
| Failure path | An install error | Process does not start, or a fatal error inside `Py_Initialize` | An import error inside a test |

**Extension module.**
- pip 26.2.1 on free-threaded CPython 3.14.7 lists only `abi3t` tags, from `cp32-abi3t` to `cp314-abi3t`. It lists no `abi3` tag. [A] run here: `pip debug --verbose`
- So a `cp312-abi3` wheel finds no match on a free-threaded interpreter. purba's record says the same. [A] [`docs/decisions/purba-supports-a-python-with-two-years-left.md`](https://github.com/kalonji-tools/purba/blob/991e27f4e35f6008e1f3d391e47a4eedb1344545/docs/decisions/purba-supports-a-python-with-two-years-left.md)
- On 3.14t the refusal comes from the installer. The import system still lists `.abi3.so`. [A] run here
- CPython does not necessarily check an extension's ABI at load time. [A] [`Doc/c-api/stable.rst` L107-L117](https://github.com/python/cpython/blob/v3.15.0/Doc/c-api/stable.rst?plain=1#L107-L117)

**Rust host that loads the tester's `libpython`.**
- On Unix, PyO3 links `python{LDVERSION}`, for example `python3.12`, even with `abi3` on. Only Cygwin links `python3` on that path. [A] [`pyo3-build-config/src/impl_.rs` L562-L577](https://github.com/PyO3/pyo3/blob/v0.29.3/pyo3-build-config/src/impl_.rs#L562-L577), [L2446-L2475](https://github.com/PyO3/pyo3/blob/v0.29.3/pyo3-build-config/src/impl_.rs#L2446-L2475)
- CPython says a stable-ABI build on Windows should link `python3.dll`. [A] [`Doc/c-api/stable.rst` L95-L99](https://github.com/python/cpython/blob/v3.15.0/Doc/c-api/stable.rst?plain=1#L95-L99)
- In python-build-standalone, `libpython3.so` is a 20 KB shim. It needs `$ORIGIN/../lib/libpython3.12.so.1.0`, so it binds one version per install. [A] `readelf -d` on the 3.12.15 archive
- The OS must find `libpython` when the program starts. PyO3 names `LD_LIBRARY_PATH`, `DYLD_LIBRARY_PATH` or `PATH`, or an `rpath` set at link time. [A] [`guide/src/building-and-distribution.md` L336-L346](https://github.com/PyO3/pyo3/blob/v0.29.3/guide/src/building-and-distribution.md?plain=1#L336-L346), [`pyo3-build-config/src/lib.rs` L81-L99](https://github.com/PyO3/pyo3/blob/v0.29.3/pyo3-build-config/src/lib.rs#L81-L99)
- PyO3 says an `rpath` "may not be appropriate for binaries packaged for distribution". [A] same `lib.rs` lines
- PyO3's guide says a virtualenv "sets up appropriate environment variables to locate the correct Python shared library". [A] guide L344
- CPython's `activate` script exports `PATH`, `VIRTUAL_ENV`, `VIRTUAL_ENV_PROMPT` and `PS1`, and unsets `PYTHONHOME`. It sets no `LD_LIBRARY_PATH`. So on Linux the guide's sentence does not hold. [A] [`Lib/venv/scripts/common/activate`](https://github.com/python/cpython/blob/v3.15.0/Lib/venv/scripts/common/activate)
- CPython builds no shared `libpython` by default. [A] [`Doc/using/configure.rst` L1038-L1040](https://github.com/python/cpython/blob/v3.15.0/Doc/using/configure.rst?plain=1#L1038-L1040)
- PEP 513 says `apt install pythonX.Y` on Debian and Ubuntu does not install `libpythonX.Y.so.1`. [A that the PEP says so; B for today's Debian]
- `Py_Initialize` has no return value. A failed initialization is a fatal error. [A] [`Doc/c-api/interp-lifecycle.rst` L355-L380](https://github.com/python/cpython/blob/v3.15.0/Doc/c-api/interp-lifecycle.rst?plain=1#L355-L380)
- `PyConfig` and the 3.14 `PyInitConfig` API return a status instead. Neither is in the stable ABI. The stable ABI lists `Py_Initialize`, `Py_InitializeEx`, `Py_SetProgramName` and `Py_SetPythonHome`. [A] [`Doc/data/stable_abi.dat`](https://github.com/python/cpython/blob/v3.15.0/Doc/data/stable_abi.dat), [`Doc/c-api/init_config.rst` L10-L25](https://github.com/python/cpython/blob/v3.15.0/Doc/c-api/init_config.rst?plain=1#L10-L25)
- `Py_SetProgramName` and `Py_SetPythonHome` have been deprecated since 3.11. [A] [`Doc/whatsnew/3.11.rst` L2582-L2596](https://github.com/python/cpython/blob/v3.15.0/Doc/whatsnew/3.11.rst?plain=1#L2582-L2596)
- In PyO3's `pyo3-ffi`, `PyConfig` sits in the `cpython` module, which is compiled out under `Py_LIMITED_API`. [A] [`pyo3-ffi/src/lib.rs` L604-L606](https://github.com/PyO3/pyo3/blob/v0.29.3/pyo3-ffi/src/lib.rs#L604-L606)

**Rust host that ships its own CPython.**
- python-build-standalone says its builds can be installed into any path. [A] [`README.md` L13](https://github.com/astral-sh/python-build-standalone/blob/20261009/README.md?plain=1#L13)
- Linux builds need glibc 2.17 or newer. CPython 3.14 and newer need Windows 10. [A] [`docs/running.md` L289-L338](https://github.com/astral-sh/python-build-standalone/blob/20261009/docs/running.md?plain=1#L289-L338)
- Fully static musl builds cannot load extension `.so` files. [A] same file, L321-L327
- In the 3.12.15 archive, `bin/python3.12` does not need `libpython3.12.so`. The shared library ships beside it for embedders. [A] `readelf -d` on the archive

### 3. What does it cost the distribution?

| | Extension module | Rust host, tester's `libpython` | Rust host, own CPython |
|---|---|---|---|
| Wheels per platform (GIL builds) | One `abi3` wheel | One per Python version | One per bundled interpreter version |
| Free-threaded | Separate `cp313t`, `cp314t`; `abi3t` from 3.15 | Separate binary per `X.Yt` | Separate interpreter archive per `X.Yt` |
| Size seen | 5.4–6.5 MB per wheel (karva) | not measured | 22.0–37.7 MB per interpreter archive, compressed |

**Extension module.**
- karva 0.0.1a12 publishes 12 `cp310-abi3` wheels, one per platform, from 5.4 to 6.5 MB. [A] [PyPI files](https://pypi.org/project/karva/0.0.1a12/#files)
- rtest 0.0.46 builds without `abi3` and publishes 28 wheels, from 1.6 to 1.8 MB. [A] [PyPI files](https://pypi.org/project/rtest/0.0.46/#files), [`Cargo.toml` L18](https://github.com/hughhan1/rtest/blob/v0.0.46/Cargo.toml#L18)
- An `abi3` build of 3.14 or older cannot serve free-threaded CPython. PyO3 0.29 adds `abi3t-py315`, and maturin 1.14 or newer tags `abi3t` wheels. [A] [`guide/src/building-and-distribution.md` L252-L298](https://github.com/PyO3/pyo3/blob/v0.29.3/guide/src/building-and-distribution.md?plain=1#L252-L298)
- One maturin build makes at most one stable-ABI family. Free-threaded 3.14 gets a version-specific `cp314-cp314t` wheel. [A] [`guide/src/bindings.md` L15-L48](https://github.com/PyO3/maturin/blob/v1.15.0/guide/src/bindings.md?plain=1#L15-L48)
- CPython 3.15 adds `abi3t` through PEP 803. Moving to it usually needs non-trivial source changes. [A] [`Doc/whatsnew/3.15.rst` L546-L586](https://github.com/python/cpython/blob/v3.15.0/Doc/whatsnew/3.15.rst?plain=1#L546-L586)

**Rust host that loads the tester's `libpython`.**
- maturin's `bin` bindings put the binary in the wheel as a script. [A] [`guide/src/bindings.md` L103-L112](https://github.com/PyO3/maturin/blob/v1.15.0/guide/src/bindings.md?plain=1#L103-L112)
- A `bin` with no PyO3 gets one `py3-none-<platform>` wheel. [A] [`src/build_orchestrator.rs` L330-L333](https://github.com/PyO3/maturin/blob/v1.15.0/src/build_orchestrator.rs#L330-L333)
- A `bin` that uses PyO3 gets one wheel per interpreter, tagged `cpXY-cpXY`. That path never takes the stable-ABI branch. [A] [`src/build_orchestrator.rs` L143-L154](https://github.com/PyO3/maturin/blob/v1.15.0/src/build_orchestrator.rs#L143-L154), [L786-L791](https://github.com/PyO3/maturin/blob/v1.15.0/src/build_orchestrator.rs#L786-L791), [`src/python_interpreter/mod.rs` L204-L250](https://github.com/PyO3/maturin/blob/v1.15.0/src/python_interpreter/mod.rs#L204-L250)
- A free-threaded build links a different library, `python3.Xt`. [A] `impl_.rs` L2462-L2470
- PyO3's guide offers link-time embedding only, dynamic or static. This session found no runtime-loading mode in it. [A] guide L326-L392

**Rust host that ships its own CPython.**
- In release `20261009`, a stripped install-only archive of CPython 3.12 to 3.15 is 22.0–24.5 MB on Windows x64, 25.0–27.7 MB on macOS arm64, and 34.3–37.7 MB on Linux x64. [A] [release assets](https://github.com/astral-sh/python-build-standalone/releases/tag/20261009)
- The Linux x64 3.12.15 stripped archive unpacks to about 104 MiB, Tcl/Tk included. [A] measured here with `du`
- GIL and free-threaded builds ship as separate archives from 3.13 on. [A] [`docs/distributions.md` L674-L704](https://github.com/astral-sh/python-build-standalone/blob/20261009/docs/distributions.md?plain=1#L674-L704)
- PyOxidizer links the interpreter statically. A static host must export `libpython`'s symbols with flags such as `-Wl,--export-dynamic`, or compiled extensions fail. [A] [PyO3 guide L351-L386](https://github.com/PyO3/pyo3/blob/v0.29.3/guide/src/building-and-distribution.md?plain=1#L351-L386)

### 4. Can purba select tests before the interpreter starts, and what does a worker cost?

| | Extension module | Rust host, tester's `libpython` | Rust host, own CPython |
|---|---|---|---|
| Read and select before any test module is imported | Yes | Yes | Yes |
| Read and select before an interpreter exists | No | Yes, but the OS loads `libpython` before `main` with link-time linking | Yes |
| A worker process is | the tester's `python` plus purba's extension | purba's binary plus `Py_Initialize` | purba's binary plus `Py_Initialize` |

- In arrangement one, the interpreter is already running when purba's code first runs. [A, by construction of an extension module]
- karva collects tests "syntax-only" with `ruff_python_parser`, inside an extension module. [A] [`crates/karva_collector/src/lib.rs` L1-L6](https://github.com/MatthewMckee4/karva/blob/0.0.1-alpha.12/crates/karva_collector/src/lib.rs#L1-L6)
- rtest's README says it "never needs to import test modules to discover tests". [A that it says so; its speed figures are B] [`README.md` L13-L15](https://github.com/hughhan1/rtest/blob/v0.0.46/README.md?plain=1#L13-L15)
- karva's wheel holds only `karva/_karva.abi3.so`, 14.7 MB unpacked. Both `karva` and `karva-worker` are console scripts. [A] read from the `manylinux_2_17_x86_64` wheel, and [`pyproject.toml` L33-L35](https://github.com/MatthewMckee4/karva/blob/0.0.1-alpha.12/pyproject.toml#L33-L35)
- So each karva worker is a new Python process that imports the extension. karva finds `karva-worker` on `PATH`, in `.venv`, or in `VIRTUAL_ENV`. [A] [`crates/karva_runner/src/binary.rs` L7-L16](https://github.com/MatthewMckee4/karva/blob/0.0.1-alpha.12/crates/karva_runner/src/binary.rs#L7-L16)
- rtest's native runner starts each worker as `python -m rtest.worker`. [A] [`src/native_runner.rs` L198-L213](https://github.com/hughhan1/rtest/blob/v0.0.46/src/native_runner.rs#L198-L213)
- With link-time embedding, a missing `libpython` stops the process before any purba code runs, even for collection alone. [A that the OS must find it, PyO3 guide L341; B that this happens before `main`]
- CPython 3.12.14 starts in 20.3 ms on average with `-I -c pass`, and in 17.3 ms with `-I -S -c pass`. Each is 50 runs on one Linux x86_64 machine. [A] run here; the numbers belong to this machine
- cargo-nextest runs each test in its own process. Its docs say process creation is fast on Linux, slow on Windows, and can be slow on macOS. [A] [`site/src/docs/design/why-process-per-test.md` L50-L54](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.148/site/src/docs/design/why-process-per-test.md?plain=1#L50-L54)

### 5. Which tools ship each arrangement today?

| Tool | Arrangement | How | Alive? |
|---|---|---|---|
| karva | Extension module | `abi3-py310` wheel; controller and workers are console scripts | Commits in October 2026; pre-releases only |
| rtest | Extension module | Version-specific wheels; workers are `python -m rtest.worker` | Last commit July 2026; last release February 2026 |
| PyO3 | Library for all three | Extension, dynamic embedding, and static embedding without first-class support | Release 2026-09-30 |
| maturin | Builds the first two | `pyo3` bindings for the first; `bin` bindings for the second | Release 2026-08-24 |
| PyOxidizer | Own CPython, embedded | Static `libpython` inside one executable; CPython 3.8–3.10 only | No release since 2022-12-30; last commit 2024-11-03 |
| pyapp | Own CPython, as a subprocess | Unpacks a python-build-standalone build and runs its `python` | Release 2025-10-15; last commit 2026-08-10 |
| uv | Not a host | Installs python-build-standalone builds and runs interpreters as subprocesses | Release 2026-10-09 |
| python-build-standalone | The interpreter arrangement three would bundle | Release archives per version, platform and variant | Release 2026-10-09 |

- karva builds with `pyo3/extension-module` and `abi3-py310`. [A] [`pyproject.toml` L52-L56](https://github.com/MatthewMckee4/karva/blob/0.0.1-alpha.12/pyproject.toml#L52-L56), [`Cargo.toml` L67](https://github.com/MatthewMckee4/karva/blob/0.0.1-alpha.12/Cargo.toml#L67)
- karva's tree also has a `karva-worker` Rust binary target. Its wheel ships the console script instead. [A] [`crates/karva_worker/Cargo.toml`](https://github.com/MatthewMckee4/karva/blob/0.0.1-alpha.12/crates/karva_worker/Cargo.toml), and the wheel listing above
- PyO3 has no first-class support for static embedding. [A] guide L351-L386
- PyOxidizer 0.24.0 accepts `python_version` values `3.8`, `3.9` and `3.10`. All are below purba's floor. [A] [`pyoxidizer_config_type_python_distribution.rst` L122-L141](https://github.com/indygreg/PyOxidizer/blob/42513bf0417cf61bf879be7360d55ae3d3bf2637/pyoxidizer/docs/pyoxidizer_config_type_python_distribution.rst?plain=1#L122-L141)
- pyapp runs the distribution's `python` with `Command::new`. Its `Cargo.lock` holds no `pyo3` crate. [A] [`src/distribution.rs` L64-L70](https://github.com/ofek/pyapp/blob/v0.29.0/src/distribution.rs#L64-L70)
- uv queries each interpreter by running it. Its tree holds no `pyo3` dependency. [A] [`crates/uv-python-interpreter/src/interpreter.rs` L1259-L1262](https://github.com/astral-sh/uv/blob/0.13.0/crates/uv-python-interpreter/src/interpreter.rs#L1259-L1262)
- uv's managed CPython builds come from python-build-standalone. mise uses them too. [A] [`docs/concepts/python-versions.md` L445-L465](https://github.com/astral-sh/uv/blob/0.13.0/docs/concepts/python-versions.md?plain=1#L445-L465)

### What could not be established

- Whether any Python test runner ships arrangement two or three. Neither test runner read here, karva or rtest, does. [C]
- The exact message the OS loader prints when `libpython` is missing. [C, not run]
- What `Py_Initialize` costs inside a Rust host, compared with starting `python`. [C, not measured]
- How long importing a purba-sized extension takes. [C, not measured]
- Whether Debian and Ubuntu still omit `libpythonX.Y.so` from the `pythonX.Y` package. [B, from PEP 513]
- Whether distribution builds of CPython ship `libpython3.so` on Linux. [C]
- Whether a Windows virtual environment's `PATH` lets the loader find `pythonXY.dll`. [C]

Assisted-by: Claude:claude-opus-5-5

