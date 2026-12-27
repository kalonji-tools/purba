# Prototype of #1846: the name of a test module, its folder on `sys.path`, and the import roots

Throwaway. This branch is deleted when its map closes.

## What it builds

Commit `47a65b2c` adds one switch to assertion's load, in `crates/assertion/src/load.rs`.

| `PURBA_PROTO_IMPORT` | the name of `tests/test_a.py` | what goes first on `sys.path` |
|---|---|---|
| `main` (default) | `test_a` | nothing |
| `folder` | `test_a` | `tests/` |
| `package` | `test_a` in a plain folder; `tests.test_a` when `tests/__init__.py` exists | the first folder up that holds no `__init__.py` |
| `root` | `tests.test_a` | the root |

`PURBA_PROTO_IMPORT_ROOTS` names folders below the root, split by `:`.
They go on `sys.path` after the folder of the mode.
The switch and the dial share one function, so one commit holds both.

For a package name, the load imports the parent package with `importlib.import_module` in the process that loads the module, then sets `__package__` on the module.
It sets no `__spec__`.

`main` with no import roots keeps `main`'s code path, and runs no Python.

## How to run it

- `main/probe.sh` → `main/probe.out`, `main/probe2.sh` → `main/probe2.out`: `main` at `e7075189`, from the issue body.
- `run.sh` → `results.txt` and `out/<scenario>.<mode>.<python>.out`: each scenario under each mode, on CPython 3.12.14 and 3.14.4, with a wheel of `47a65b2c`.
- `cost.sh` → `cost.out`: 30 runs of one trivial test in a package, under each mode, twice.

The outputs show the CPython installs as `<python3.12.14>` and `<python3.14.4>`, the scenario folder as `<work>`, and the folder of the virtual environments as `<venvs>`.

## Scenarios

| | scenario |
|---|---|
| S1 | `tests/helper.py` beside a test in a plain folder; the test runs `import helper` |
| S2 | the code under test at the root, not installed |
| S3 | `tests/` is a package; the test runs `from . import helper` |
| S4 | a `src/` layout, not installed |
| S5 | two plain folders each hold `helper.py`; each test runs a bare `import helper` |
| S6 | two test modules of one file name in two plain folders |
| S6p | the same in two packages; each test checks that its name is `tests.<folder>.test_twin` |
| S7 | a test module starts a `multiprocessing.Process` whose target it defines, under `spawn` and under `forkserver`; the child writes a file, and the test reads it |
| S7p | as S7, in a package |
| S8 | `tests/calendar.py` beside a test that calls `http.cookiejar`, which imports `calendar` |
| S9 | the first folder is a package named `email/`; as S7, plus a test that imports `email.parser` |
| S10 | as S7, with a decoy `test_m.py` on `PYTHONPATH` that writes `decoy` |
| S11 | a test imports `helper2` in its body, and holds a descriptor it opened before its later expectation |
| S12 | a load that raises, and an `atexit` function of that load that imports the module again |
| S14 | a stock that `tests/stocks.py` defines, and two test modules use |
| S15 | a test module runs `from test_a import shared`, where `test_a` is another test module |
| S2+roots- | S2 with `PURBA_PROTO_IMPORT_ROOTS=.` |
| S4+roots-src | S4 with `PURBA_PROTO_IMPORT_ROOTS=src` |
| S4+roots-nosuch | S4 with `PURBA_PROTO_IMPORT_ROOTS=nosuch`, a folder that does not exist |

## Results

CPython 3.12.14 and 3.14.4 give the same summary in each run (`results.txt`).
✓ is each case passed, ✗ is none passed, and ½ is some passed.

| scenario | `main` | `folder` | `package` | `root` |
|---|---|---|---|---|
| S1 | ✗ blocked | ✓ | ✓ | ✗ blocked |
| S2 | ✗ blocked | ✗ blocked | ✗ blocked | ✓ |
| S3 | ✗ blocked | ✗ blocked | ✓ | ✓ |
| S4 | ✗ blocked | ✗ blocked | ✗ blocked | ✗ blocked |
| S5 | ✗ blocked | ✓ | ✓ | ✗ blocked |
| S6 | ✓ | ✓ | ✓ | ✓ |
| S6p | ✗ failed | ✗ failed | ✓ | ✓ |
| S7 | ✗ raised | ✓ | ✓ | ✓ |
| S7p | ✗ raised | ✓ | ✓ | ✓ |
| S8 | ✓ | ✗ raised | ✗ raised | ✓ |
| S9 | ½ 1 passed, 2 raised | ✓ | ½ 2 passed, 1 raised | ½ 2 passed, 1 raised |
| S10 | ✗ failed | ✓ | ✓ | ✓ |
| S11 | ✗ raised | ✓ | ✓ | ✗ raised |
| S12 | ✗ blocked | ✗ blocked | ✗ blocked | ✗ blocked |
| S14 | ✗ blocked | ✓ | ✓ | ✗ blocked |
| S15 | ½ 1 passed, 1 blocked | ✓ | ✓ | ½ 1 passed, 1 blocked |
| S2+roots- | ✓ | ✓ | ✓ | ✓ |
| S4+roots-src | ✓ | ✓ | ✓ | ✓ |
| S4+roots-nosuch | | | ✗ blocked | |

What the rows show:

- **S8 and S9: a file or a package beside the tests hides a standard module.** Under `folder` and `package`, `tests/calendar.py` breaks `http.cookiejar` (`out/S8.package.312.out`). Under `package` and `root`, the package `email/` hides the standard `email`, and `import email.parser` raises `ModuleNotFoundError` (`out/S9.package.312.out`). Its children under `spawn` and `forkserver` pass, because they import the same `email/`.
- **S10: under `main`, a child imports another file of the same name, and exits 0.** The test reads `decoy` (`out/S10.main.312.out`). Under each other mode, the module's folder comes first, and the child imports the test's own file.
- **S12: the import at exit.** Under `main` and `root` it gives `ModuleNotFoundError: No module named 'test_fail'`. Under `folder` and `package` the file runs again and raises again (`out/S12.folder.312.out`), as [the record of a failed load, L49](https://github.com/kalonji-tools/purba/blob/e7075189/docs/decisions/a-module-whose-load-fails-leaves-sys-modules-as-it-found-it.md?plain=1#L49) states.
- **S4+roots-nosuch.** Each module is blocked: `project error: FileNotFoundError: the import root <work>/S4/nosuch does not exist`.
- **The line of an import that fails is the same under each mode.** It names the module that is missing, and neither the folders that `sys.path` held nor a change to make (`out/S1.main.312.out`, `out/S1.root.312.out`).

## `test:wheel` under `package`

`PURBA_PROTO_IMPORT=package mise run test:wheel` passes 557 of 557 tests at `47a65b2c` (`testwheel-package.out`).
The canary shows that the variable reaches each purba that bats starts: under `PURBA_PROTO_IMPORT=bogus`, 22 tests of `tests/case.bats` fail with `PURBA_PROTO_IMPORT=bogus is none of main, folder, package, root` (`canary.out`).
`test:wheel` did not run under `folder` or `root`.

## Cost

A run of one trivial test in a package takes 37 to 39 ms under each mode, in two passes of 30 runs each (`cost.out`).
The modes differ by at most 2 ms, which is within the spread of the two passes of one mode.

## Not run

- A replay. S11 passes under `folder` and `package`, but no line shows that a replay read its later expectation. With that expectation made to fail, the line names the case and no replay (`replaycheck.out`).
- A test module whose name `sys.modules` already holds, such as `tests/typing.py`.
- Selection's `case-of-another-module`.
- macOS, and CPython 3.13.
