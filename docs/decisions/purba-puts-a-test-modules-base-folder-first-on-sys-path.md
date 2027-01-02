# purba puts a test module's base folder first on sys.path

## Context and Problem Statement

On `main`, assertion's load names a test module after its file, and puts no folder on `sys.path`, in [`load.rs` L284-L292 at `e7075189`](https://github.com/kalonji-tools/purba/blob/e7075189/crates/assertion/src/load.rs#L284-L292) and [`issuecomment-8109544821.md` L159](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-research/issuecomment-8109544821.md).
No title on `main` says what purba puts on `sys.path`.
That is a judgement.
S1 to S15 and their variants, such as S6p, name the scenarios of the prototype, in [`README.md` L33-L55 at `cc2adeea`](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-prototype/README.md). The prototype has no S13.
`main`, `folder`, `package` and `root` name its candidates, in [`README.md` L9-L14 at `cc2adeea`](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-prototype/README.md).

| fact | source |
|---|---|
| on `main`, a helper beside a test, code at the root that is not installed, `from . import helper` in a package and a `src/` layout each fail to import | [`probe.out` L10-L63 at `cc2adeea`](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-prototype/probe.out), [`probe.sh` at `cc2adeea`](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-prototype/probe.sh) |
| each runner that lets a test import a module beside it puts a folder on `sys.path`; pytest's default mode names a module by its path below the first folder up that holds no `__init__.py` or whose name is not an identifier, and puts that folder first; nose2 does so too, but also counts `__init__.pyc` and `__init__.pyo`, and wants a name that starts with an ASCII letter or `_` | [`issuecomment-8109544821.md` L3](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-research/issuecomment-8109544821.md); pytest's [`pythonpath.rst` L145-L150 at 9.2.0](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/explanation/pythonpath.rst?plain=1#L145-L150), [`pathlib.py` L621-L636](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/pathlib.py#L621-L636) and [L873-L887](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/pathlib.py#L873-L887); nose2's [`util.py` L16 at 0.16.0](https://github.com/nose-devs/nose2/blob/0.16.0/nose2/util.py#L16), [L44-L68](https://github.com/nose-devs/nose2/blob/0.16.0/nose2/util.py#L44-L68), [L185-L199](https://github.com/nose-devs/nose2/blob/0.16.0/nose2/util.py#L185-L199), [L202-L205](https://github.com/nose-devs/nose2/blob/0.16.0/nose2/util.py#L202-L205) and [`discovery.py` L192-L193](https://github.com/nose-devs/nose2/blob/0.16.0/nose2/plugins/loader/discovery.py#L192-L193) |
| a `spawn` or `forkserver` child gets a copy of `sys.path`, and imports the module of a function that it unpickles by the module's name | [`issuecomment-8109544821.md` L95-L96](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-research/issuecomment-8109544821.md) |
| pytest asks for unique names of test files in a folder with no `__init__.py`, and calls `__init__.py` a workaround | [pytest 9.2.0 `goodpractices.rst` L304-L307](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/explanation/goodpractices.rst?plain=1#L304-L307) |
| the result of each scenario under each candidate, the same on CPython 3.12.14 and 3.14.4 | [`README.md` L59-L82 at `cc2adeea`](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-prototype/README.md) |
| under `folder` and `package`, `tests/calendar.py` breaks `http.cookiejar`; under `main`, a child imports a decoy on `PYTHONPATH` and exits 0 | [`README.md` L48, L86-L87 at `cc2adeea`](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-prototype/README.md) |
| `test:wheel` passes 557 of 557 tests under `package`, and a run of one test in a package takes 37 to 39 ms under each candidate | [`README.md` L94, L100 at `cc2adeea`](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-prototype/README.md) |

## Considered Options

- **The file's name, and nothing on `sys.path`, as `main` does.** S1, S3, S5, S6p, S7, S10, S11 and S14 fail.
- **The file's name, and its own folder first.** S3 and S6p fail.
- **The dotted name from the root, and the root first.** S1, S5, S11 and S14 fail.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** assertion, execution

**purba puts a test module's [base folder](../../CONTEXT.md#base-folder) first on `sys.path`.**
S1, S3, S5, S6p, S7, S10, S11 and S14 each pass under it.
No other candidate passes them all.

- **purba names a test module in a folder with no `__init__.py` after its file, and puts its folder first on `sys.path`.** A test module in a folder with `__init__.py` gets its dotted name from the [base folder](../../CONTEXT.md#base-folder) down, and the base folder goes first. So `tests/test_a.py` loads as `test_a` in a plain folder, and as `tests.test_a` in a package. pytest's default mode names a module so, and purba takes its rule.
- **A test module in a package has the `__spec__` and the `__package__` that an import gives.** Its package runs first, and holds the module once both ran, as [Python's import does](https://docs.python.org/3.14/reference/import.html#submodules).

**Downside:**

- **A file in the base folder can hide a standard module or an installed one,** as [`issuecomment-8109544821.md` L3](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-research/issuecomment-8109544821.md) says. Under `folder` and `package`, `tests/calendar.py` breaks `http.cookiejar`, in [`README.md` L73, L86 at `cc2adeea`](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-prototype/README.md). [purba refuses a file that hides another module](purba-refuses-a-file-that-hides-another-module.md#decision-outcome) refuses such a file.
- **purba runs the `__init__.py` of a package once for the test modules that share it in [a holder](a-holder-loads-the-libraries-at-the-top-of-a-module.md#decision-outcome).** It runs that file again for each other test module of the package, because each module loads in a process of its own. When `__init__.py` raises, no test module of the package loads.
- **An `__init__.py` that imports a name from a test module stops the load of that module,** because the module's body runs later. `from . import test_a` works, and `from .test_a import test_one` fails.
- **When each folder from a test module up to the root is a package, the base folder sits above the root.** The module's name then holds the root's name.

## Confirmation

`mise run test:wheel` checks in `tests/imports.bats` that a test imports a module beside it, and a module of its package.
It checks there the name, the spec and the package of a test module in a package.
It checks there a replay, a `spawn` child, and an `__init__.py` that raises.
`mise run test:rust` checks the base folder and the name of seven modules in `crates/assertion/tests/folders.rs`.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) gives it to assertion.

[How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637) decided this record.
[Do the candidates for the name of a test module, its folder on `sys.path` and the import roots hold?](https://github.com/kalonji-tools/purba/issues/1846) measured it.

[A loaded module joins sys.modules before its body runs](a-loaded-module-joins-sys-modules-under-its-files-name.md#decision-outcome) holds when a loaded module joins `sys.modules`.
[purba puts the folders of pythonpath after the base folder](purba-puts-the-folders-of-pythonpath-after-the-base-folder.md#decision-outcome) adds folders after it.
[A test names a module beside it only by its import line](a-test-names-a-module-beside-it-only-by-its-import-line.md#decision-outcome) says where a test names a module that the base folder holds.

## Evidence

- **[import-answers](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-answers/).** The agent's table of the answers on [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-12-27.
- **[import-decision](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-decision/).** The agent's spec on [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-12-27. It reads `main` at `e7075189`.
- **[import-research](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-research/).** The agent's answer to [How do test runners put a test module and the modules beside it on `sys.path`, what name do they give a module in a package, and what has each rule cost them?](https://github.com/kalonji-tools/purba/issues/1844), as it read on 2026-12-27.
- **[import-prototype](../evidence/purba-puts-a-test-modules-base-folder-first-on-sys-path/import-prototype/).** Files of the branch `proto/1846-import-names` at `cc2adeea`: its `proto/1846/README.md`, and its `proto/1846/main/probe.sh` and `proto/1846/main/probe.out` as `probe.sh` and `probe.out`. `README.md` L27 names the commit that `probe.sh` ran on.
