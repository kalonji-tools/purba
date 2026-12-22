## What the prototype showed

The extension module ran the test on the interpreter the tester started, every time, because that interpreter is the one that loads purba. The Rust host ran it on the right interpreter only when a launcher found `libpython` and the tester's virtual environment came first on `PATH`. In every other case, the host ran the test on a different environment, and the failure looked like the test's own import error. In one case, it reported an interpreter that did not run the test. Both arrangements selected the test before importing any test module. Only the host selected it before an interpreter existed.

**The prototype:** [`PROTOTYPE-482-cpython-host/`](https://github.com/kalonji-tools/purba/tree/proto/482-cpython-host/PROTOTYPE-482-cpython-host) on the throwaway branch `proto/482-cpython-host`. Run it from the repository root with `mise exec -- PROTOTYPE-482-cpython-host/run.sh`. One test imports numpy 2.5.4. Each scenario runs under `env -i`, which keeps only `HOME`, `PATH` and `LD_LIBRARY_PATH`. The interpreters are CPython 3.12.14, 3.14.7 free-threaded (`3.14t`) and 3.11.16, as mise installs them.

**The bundled CPython was not run.** [The research](https://github.com/kalonji-tools/purba/issues/481#issuecomment-6107174085) already showed that it loads a compiled package only when the version and the threading variant match.

### Extension module: the tester's CPython starts first

| | scenario | result |
|---|---|---|
| E1 | `abi3-py312` wheel, 3.12 venv | pass; the interpreter, executable and prefix are the venv's |
| E2 | the same wheel, 3.14t venv | pip refuses: "not a supported wheel on this platform" |
| E3 | a wheel built against 3.14t (`cp314-cp314t`), 3.14t venv | pass; maturin warns that abi3 does not support 3.14t and builds a version-specific wheel |
| E4 | the `abi3-py312` wheel, 3.11 venv | pip refuses at install |

### Rust host: purba starts first, then loads the tester's `libpython`

| | scenario | result |
|---|---|---|
| — | build against 3.12, then against 3.14t | two binaries: one needs `libpython3.12.so.1.0`, the other `libpython3.14t.so.1.0` |
| H1 | no launcher, 3.12 venv on `PATH` | the loader stops before `main`, exit 127: `libpython3.12.so.1.0: cannot open shared object file` |
| H2 | a launcher sets `LD_LIBRARY_PATH`, 3.12 venv first on `PATH` | pass; joins the venv |
| H3 | a launcher, no python on `PATH` | runs on the base install, with no venv; `No module named 'numpy'`; CPython warns `Could not find platform dependent libraries` |
| H4 | the 3.12 host, the 3.14t venv first on `PATH` | a 3.12 interpreter reports the 3.14t venv's `python3` as `sys.executable` and the venv as `sys.prefix`; `No module named 'numpy'` |
| H5 | the 3.14t host, the 3.14t venv first on `PATH` | pass |
| H6 | a launcher, the base 3.12 first on `PATH`, no venv | runs on the base install; `No module named 'numpy'` |

### What it means for the boundary

- **With the extension module, the interpreter is the tester's choice.** purba adds no way to pick the wrong one. Free-threaded Python still needs its own wheel, which [purba supports a Python with two years left](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-supports-a-python-with-two-years-left.md) already names as a gap.
- **With the host, choosing the interpreter becomes purba's work.** It needs a launcher, one binary for each version and threading variant, and `PATH` to be right. H3, H4 and H6 pass that wrong choice on to the tester as a test failure. H4 also reports an executable that did not run the test.
- **Both meet the fast-feedback scenario.** It counts test modules imported, and neither arrangement imports a test module before selection. The host saves only the start of the interpreter.

### Not the arrangement: this machine

On NixOS, numpy first failed in the host with `libstdc++.so.6: cannot open shared object file`, but not in python. The python binary uses the system loader, which searches nix-ld's library directory. The Rust host was linked by the Nix toolchain against Nix's own loader, which does not. `run.sh` adds that directory to the launcher's path and says why. On a distribution with `/usr/lib`, both find `libstdc++`.

The verdict is not recorded yet. It waits on the person who decides.

Assisted-by: Claude:claude-opus-5-5
