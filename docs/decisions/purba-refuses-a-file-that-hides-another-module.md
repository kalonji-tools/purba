# purba refuses a file that hides another module

## Context and Problem Statement

Two records put folders on `sys.path`: [purba puts a test module's base folder first on sys.path](purba-puts-a-test-modules-base-folder-first-on-sys-path.md#decision-outcome) and [purba puts the folders of pythonpath after the base folder](purba-puts-the-folders-of-pythonpath-after-the-base-folder.md#decision-outcome).
`folder` and `package` name two candidates of the prototype, in [`README.md` L9-L14 at `cc2adeea`](../evidence/purba-refuses-a-file-that-hides-another-module/import-prototype/README.md).

| fact | source |
|---|---|
| under `folder` and `package`, `tests/calendar.py` breaks `http.cookiejar` | [`README.md` L73, L86 at `cc2adeea`](../evidence/purba-refuses-a-file-that-hides-another-module/import-prototype/README.md) |
| on criterion 8, what the line tells, the words B of the line of `tests/calendar.py` scored 5.00 beside 4.00, for each rater; only the words B give an action | [`means.txt` L7 at `11f3dfec`](../evidence/purba-refuses-a-file-that-hides-another-module/import-words-rating/means.txt), [`issuecomment-8117396563.md` L6, L17, L28](../evidence/purba-refuses-a-file-that-hides-another-module/import-words-rating/issuecomment-8117396563.md) |
| under pytest, `calendar` first loads under `importlib.metadata`, through `email.message`, `email.utils` and `email._parseaddr` | [`probe.out` L1-L35 at `f97c3fc4`](../evidence/purba-refuses-a-file-that-hides-another-module/import-line-fixes-rating/probe.out), [`probe.sh` at `f97c3fc4`](../evidence/purba-refuses-a-file-that-hides-another-module/import-line-fixes-rating/probe.sh) |
| uv's CPython 3.12.15, 3.13.13 and 3.14.4 hold no package `test`, and Nix's CPython 3.13.18 holds one; none of them lists `test` as a standard module | [`pythons.txt` L1-L4](../evidence/purba-refuses-a-file-that-hides-another-module/hiding-file-probe/pythons.txt), [`sys.stdlib_module_names`](https://docs.python.org/3.14/library/sys.html#sys.stdlib_module_names) |
| `math` is built in on the same three, and a file on Nix's | [`pythons.txt` L1-L4](../evidence/purba-refuses-a-file-that-hides-another-module/hiding-file-probe/pythons.txt) |
| purba refuses a project whose code is on `pythonpath` when a copy of that code is installed; with an editable install, that code hides nothing | [`installs.txt` L1-L10, L16-L27](../evidence/purba-refuses-a-file-that-hides-another-module/hiding-file-probe/installs.txt) |
| with an editable install by hatchling of a flat project, `tests/conftest.py` hides the `conftest.py` of the root | [`installs.txt` L11-L15](../evidence/purba-refuses-a-file-that-hides-another-module/hiding-file-probe/installs.txt) |
| beside 100 other files, a run of one test takes 38.0 ms on `main` and 39.6 ms with the check; beside 1000, 41.4 ms and 59.1 ms | [`cost.txt` L3-L6](../evidence/purba-refuses-a-file-that-hides-another-module/hiding-file-probe/cost.txt) |

## Considered Options

- **Allow a file that hides a module, as pytest does.** With the test's folder first on `sys.path`, `tests/calendar.py` breaks `http.cookiejar`.
- **Refuse a file that hides a standard module, and no other.** An installed module stays hidden.
- **The words A of the first rating, which give no action.** They scored lower than the words B on the line of `tests/calendar.py`, for each rater.
- **Refuse the name `test` too, where a build of Python holds a package `test`.** purba then passes a project on one build of Python, and refuses it on another.
- **Say `rename <file>` for an installed module too.** That is wrong where the installed module is a copy of the project's own code.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** assertion, execution

**purba refuses a file that hides another module.**
With the test's folder first on `sys.path`, `tests/calendar.py` breaks `http.cookiejar`.

- **purba refuses a test module when a file or a package hides a standard module or an installed one.** The file or the package is in the base folder, or in a folder of `pythonpath`. A module hides another when Python's finder, with purba's folders first, picks a file other than the one it picks without them. The refusal is a [project error](../../CONTEXT.md#project-error), under `hides-a-module`.

  So a module in an editable install of the same folder hides nothing. A folder with no `__init__.py` hides no package, since Python's finder prefers a module or a package in a later folder, as [PEP 420, L172-L180 at `e003f7d7`](https://github.com/python/peps/blob/e003f7d714e00bf9432f4caffe9b7f8e3a69282d/peps/pep-0420.rst?plain=1#L172-L180) says. A built-in or a frozen module, such as `time` or `os`, stays the one that Python picks, so a file of that name hides nothing. An import of `__main__` gives the program that runs, so a `__main__.py` hides nothing.

  `hides-a-module` has no tier, as a project error that no strict check gives, in [a suppression is an outcome and not a switch, L51 at `e7075189`](https://github.com/kalonji-tools/purba/blob/e7075189/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L51). `process-left-alive` sits in the [practice tier](../../CONTEXT.md#practice-tier), where a suppression with a reason turns it into a warning, in [the record of a child left alive, L57 at `e7075189`](https://github.com/kalonji-tools/purba/blob/e7075189/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md?plain=1#L57). A hidden module changes what the test imports, so no suppression fits. That is a judgement.
- **purba refuses a test module also when no test imports the file.** A file in a base folder stops each test module of that base folder. A file in a folder of `pythonpath` stops each test module of the run. One line names each such file, in the order of the module names. For a package, it names the folder of the package.
- **A folder with no `__init__.py` counts as an installed module only when it holds a `.py` or a `.so` file.** purba looks at any depth, and through links. Python takes each folder in an entry of `sys.path` as a package, also one of data alone. So with `PYTHONPATH=.`, `tests/data.py` passes when the root holds a folder `data/` of CSV files.
- **purba spares the name `test`.** Only some builds of Python hold a package `test`, and Python's list of standard modules leaves it out. So a test file `test.py` and a package `test/` pass on each build.
- **The line takes the words below.** It takes the words B of the first rating, which scored higher than the words A on the line of `tests/calendar.py`.

  ```text
  <file> hides the standard module <name>: rename <file>
  ```

  The line of an installed module is `<file> hides the installed module <name>`, with no action.

**Downside:**

- **pytest 9.2.0 and oxitest 4.0.0 pass a `tests/calendar.py` beside a test that uses `http.cookiejar`,** as [`issuecomment-8117396563.md` L17, L35](../evidence/purba-refuses-a-file-that-hides-another-module/import-words-rating/issuecomment-8117396563.md) say. purba refuses it. pytest passes because its import of `importlib.metadata` loads the standard `calendar` first.
- **purba does not spare the test's own package.** When a dependency installs a top-level `tests`, purba refuses the tester's `tests/`.
- **purba refuses a project whose installed module is a copy of its own code,** where the code is on `pythonpath` or in the base folder. An editable install makes no copy, so that code passes.
- **A module on `PYTHONPATH`, or in a root that an editable install puts on Python's path, counts as installed.** So purba refuses `tests/conftest.py` when such a root holds a `conftest.py` too.
- **Beside a `test.py`, a test that imports Python's own `test.support` gets Python's error alone,** as [`support.txt` L1](../evidence/purba-refuses-a-file-that-hides-another-module/hiding-file-probe/support.txt) shows.
- **The build of Python decides which modules are built in.** So purba passes `tests/math.py` on one build, and refuses it on another. That is right for each build: one picks its built-in `math`, and the other picks `tests/math.py`.
- **A package beside a test can hide a package of `pythonpath`.** purba refuses it only when a standard or an installed module has that name too. With `tests/shop/__init__.py` and `src/shop/cart.py`, a test that imports `shop.cart` gets only `No module named 'shop.cart'`.
- **purba lists the folders again for each test module.** The time of the check grows with the number of files in those folders. Where Python's path holds a folder with the name of such a file and with no `__init__.py`, purba reads that folder too.
- **The line of an installed module that a file hides, `hides the installed module <name>`, had no blind rating.** The first rating scored the line of a standard module alone, on seed 2 in [`issuecomment-8117396563.md` L17](../evidence/purba-refuses-a-file-that-hides-another-module/import-words-rating/issuecomment-8117396563.md).

## Confirmation

`mise run test:wheel` runs `tests/imports.bats`, which checks the lines of a standard and of an installed module, and which files hide nothing.
[Which action does the line of an installed module that a file hides name?](https://github.com/kalonji-tools/purba/issues/2019) decides which action that line names.
[A package beside a test can hide a package of `pythonpath`, and purba says only that a module is missing](https://github.com/kalonji-tools/purba/issues/2020) decides that case.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) gives the refusal to assertion.

[How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637) decided this record.
[Do the candidates for the name of a test module, its folder on `sys.path` and the import roots hold?](https://github.com/kalonji-tools/purba/issues/1846), [How do raters who know nothing of the design score the key of the import roots, and the lines that tell a tester why the import of a test module failed or was refused?](https://github.com/kalonji-tools/purba/issues/1849) and [How do raters who know nothing of the design score the lines of a failed import and of a missing folder of `pythonpath`, with the fixes that the first rating asked for?](https://github.com/kalonji-tools/purba/issues/1851) measured it.

## Evidence

- **[hiding-file-probe](../evidence/purba-refuses-a-file-that-hides-another-module/hiding-file-probe/).** Four scripts and what each printed, on Linux, on 2026-12-31. `installs.sh` ran on a wheel of `c47e2b56`, and `cost.sh` ran on that wheel and on one of `4f00dbe8baec261e697e35a903ea5ebff9bed89c`. Both ran with CPython 3.12.15. `pythons.sh` ran on uv's CPython 3.12.15, 3.13.13 and 3.14.4, and on Nix's CPython 3.13.18. `support.sh` ran on a wheel of `8c70c253`, with Nix's CPython 3.13.18.
- **[import-answers](../evidence/purba-refuses-a-file-that-hides-another-module/import-answers/).** The agent's table of the answers on [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-12-27.
- **[import-decision](../evidence/purba-refuses-a-file-that-hides-another-module/import-decision/).** The agent's spec on [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-12-27. It reads `main` at `e7075189`.
- **[import-prototype](../evidence/purba-refuses-a-file-that-hides-another-module/import-prototype/).** A file of the branch `proto/1846-import-names` at `cc2adeea`: its `proto/1846/README.md`.
- **[import-words-rating](../evidence/purba-refuses-a-file-that-hides-another-module/import-words-rating/).** The agent's findings on [How do raters who know nothing of the design score the key of the import roots, and the lines that tell a tester why the import of a test module failed or was refused?](https://github.com/kalonji-tools/purba/issues/1849), as they read on 2026-12-27. It holds `proto/1849/ratings/means.txt` of the branch `proto/1849-import-words` at `11f3dfec`.
- **[import-line-fixes-rating](../evidence/purba-refuses-a-file-that-hides-another-module/import-line-fixes-rating/).** Files of the branch `proto/1851-line-fixes` at `f97c3fc4`: its `proto/1851/probes/probe.sh` and `proto/1851/probes/probe.out` as `probe.sh` and `probe.out`.
