All four versions pass 28 items as shipped. PORT_K and PORT_Q use the same case form. Their FORM.md files differ by one rule, and their loguru files are identical. Their runners differ by one 87-line function, which only K has: it refuses a `case(…)` that sits under an `if` or whose name the module binds again. PORT_M is oxitest 4.0.0 with `strict = "abort"`. The seeds split the versions sharply. pytest and oxitest ran both seeds green with exit 0 and said nothing. K named each seeded case and what to change. Q named seed (a) but said nothing on seed (b). Criteria 1–7 are scored on the dogpile file only.

## 1. Scores (5 = best; on 4 and 5, 5 = simplest)

| | ORIGINAL (pytest) | PORT_K | PORT_M (oxitest) | PORT_Q |
|---|---|---|---|---|
| 1 Readability | **4**: test bodies are 4–5 lines (:79–90). But the cases are classes (:116–148), tied to the tests by inheritance and by `python_classes="*Test"` in pyproject. Dead region branch at :47–50. | **3**: 172 lines. Every body sits inside `with teardown_method(backend):` (:119, 136, 153, 163). Two copied tests (:151–168). The same joined `skip_if` appears twice (:113–116, :130–133). | **4**: 135 lines. `CASES` dict (:88–101) has one comment per original class. Tests are 5 lines (:121–135). | **4**: tests are 3–4 lines with no setup (:71–84). A newcomer must decode `Backend(Samples[DBMBackend], Fingerprints[DBMBackend])` (:44–65). |
| 2 Clarity | **3**: the arguments sit in class attributes. `"wrap": [ProxyBackend]` (:135) looks active, but `_backend()` (:69–75) never reads it. A failure prints `DBMBackendConditionTest::test_backend_delete` and `AssertionError: b'some value' != <…NoValue object>`, with no arguments. | **4**: a failure prints `expected an instance of NoValue / reading b'some value' (bytes) / inputs config_args={…}`, plus the case line and the assert line. `isinstance(…, NoValue)` (:141) needs the comment at :140 to state its intent. | **4**: same check as the original, `_eq(…, NO_VALUE)` (:135). The comment at :93 says wrap is never read. A failure prints `config_args = {…}` and `- left: b'some value' + right: <NoValue>`. The header points at the helper (:40), and MutexLock prints as `_oxitest_collect_66751a9463d7.MutexLock`. | **4**: the body shows only the act and the check. A failure prints `inputs backend=use(DBMBackendConditionTest)`: the class name, not the arguments. |
| 3 Ease of use | **3**: a case is a new 5-line class, which also adds a set_get item. It needed `filename`: KeyError at setup_class, with a traceback into dogpile `file.py:142`. The new test is one method and runs on all 5 classes (35 items). A typo (`config_arg`) falls back to the default silently and gives the same KeyError, with no hint. pyright: 1 error (private import, :13). ty: clean. | **3**: a case is 1 line. It needed `filename`: `the act raised KeyError: 'filename'`, naming both lines. The new test needs the `with` wrapper and 3 case lines; the fcntl config would need a copied body. A typo gives `did you mean 'config_args'?`, and pyright also flags it. pyright: 1 error (:18). ty: clean. | **4**: a delete-only case is one keyword, `@oxi.parametrize(**CASES, no_dogpile_lock=…)`. The exact arguments `{"dogpile_lockfile": False}` passed first time. A bare assert in the new test aborted the whole run: `bare-assert line 147 … aborting (exit 3)`; `--tips` added nothing. A typo gave `collected 0 items` for the whole run and `TypeError: BackendCase.__init__() got an unexpected keyword argument 'config_arg'`. pyright and ty: 0. | **4**: a case is a 2-line Stock subclass plus 1 case line (a stock's inputs cannot be set). It needed `filename`: `building an input raised KeyError: 'filename'` at :56. The new test is 4 lines plus 3 case lines, with no wrapper. A typo gives `did you mean 'backend'?`, and pyright flags it. pyright and ty: 0. |
| 4 Complexity for the tester | **4**: xunit `setup_class`/`teardown_method`, inherited test methods, the `python_classes` config, `pytest.skip`. | **2**: FORM.md is 223 lines. The file needs `case`, `skip_if`, top-only/bound-once, and the one-path rule (it forced dropping `if self._region_inst`). It also needs a `with` as setup/undo, a watched `@contextmanager`, the literal-expected rule (hence `isinstance`), the run-folder file rule (hence the temp dir), and the private-name ⚠. | **3**: `oxi.parametrize` plus a frozen dataclass, `oxi.fixture(lifetime=)`, `fx: Fixtures`, FrozenProxy needing `str()` (:109–111), `oxi.skip`, `current_test().on_teardown`. Strict mode adds assert messages and a `_` prefix on module helpers. | **2**: the same form (221 lines) minus top-only, plus Stocks: `Samples`/`Fingerprints`, `sample`/`discard`/`fingerprint`, `use(Stock)`, and one subclass per config. |
| 5 Complexity of the implementation | **4**: a published framework (39,933 lines of `_pytest` + `pytest` in the venv). The port needs only xunit hooks and one config line, and works around nothing. | **1**: the runner is in the folder: run.py has 3,396 lines (3,032 non-blank), cases.py has 321. It forks each case, rewrites checks through the AST, tracks paths and watches files. The port works around the filename (:67), NO_VALUE and copied bodies. | **3**: a Rust binary plus a Python bridge, not in the folder; the public API has 52 names. The port works around three things. (1) Inherited `Test*` classes are not collected: I ran the original file under oxitest and got `no tests ran`, exit 0. (2) FrozenProxy needs `str()`. (3) The `_` prefix rule. | **1**: run.py has 3,305 lines and cases.py has 317: the same machinery without TOP_ONLY. The port must also write a dbm fingerprint (:63–65). |
| 6 Minimum test | **5**: 6 lines, 2 imports. | **3**: 8 lines, 4 imports. It must use the temp dir. | **4**: 6 lines, 2 imports. It needs an assert message. | **3**: 8 lines, 4 imports. It must use the temp dir. |
| 7 Fidelity | reference | **3**: 8 cases. The shared file is lost (one temp dir per case). `isinstance` replaces `== NO_VALUE` (equivalent: NoValue has one member, verified). The fcntl class became copied tests. Three classes' skip conditions are joined by `and`. setup_class keeps each class's arguments. | **4**: keeps one shared file across the 8 items, and adds the cleanup that pytest 9 never runs. Same `_eq(…, NO_VALUE)`. The fcntl class becomes a runtime skip (reported skipped, not absent). setup_class runs per item, not per class. | **3**: the shared file is lost, and the check is `isinstance`. `installed()` builds with the filename only, not each class's arguments (checks less). A fingerprint is read around each check (checks more). Keeps the `if has_fcntl:` structure. |
| 8a | **1**: green and silent. | **5**: names both lines and the fix. | **1**: green and silent. | **4**: names line 120 and the fix, but the copy runs under the old name. |
| 8b | **2**: the items vanish, with no reason given. | **5**: names the line and the fix, on both runs. | **1**: the count drops; no names are printed. | **2**: the case is absent, with no reason given. |

## 2. Per version

**ORIGINAL**
- Strong: the shortest bodies and the shortest minimum test. One method added to the suite ran on every class (35 items).
- Weak: arguments are hidden in classes, and the `wrap` key is dead code. Both seeds stayed green with exit 0.
- Weak: pytest 9 never calls the module `teardown()`, so a run leaves `test_51122160.db.db` and `.rw.lock` in the working folder (seen in my runs).

**PORT_K**
- Strong: the best messages of the four: a refusal for each seed, "did you mean", and the inputs printed on failure.
- Weak: copied fcntl bodies. In my failure probe I removed `delete` from the main body, and the copies kept passing.
- Weak: `with teardown_method` wraps every body. The ⚠ `reads the private name _backend` line prints under every case.
- Weak: it refuses a case under `if` even when the condition holds.

**PORT_M**
- Strong: highest fidelity: it keeps the shared file, keeps the same check and cleans up. A new case takes exactly the asked arguments. Type checkers are clean.
- Weak: the RUN.md command `-vv` prints only dots, so no item names appear. Both seeds stayed silent with exit 0.
- Weak: strict mode aborts the whole run for one bare assert. A collection error in one module gives `collected 0 items` for the whole run.

**PORT_Q**
- Strong: the plainest test bodies (3–4 lines). Type checkers are clean on the dogpile file. Messages are as good as K's.
- Weak: the Stock and fingerprint machinery. The failure inputs show the class name only.
- Weak: it is silent when a case under `if` is not built (seed b). In seed (a) the surviving copy keeps the name `condition_delete` but runs the proxy arguments.

## 3. Minimum working test (all pass; saved in `_review/min_<V>/tests/dogpile/test_min.py`)

| Version | Non-blank lines | Imports | Names a tester must know |
|---|---|---|---|
| ORIGINAL | 6 | `sys`, `DBMBackend` | `test_`, `assert` (1 passed) |
| PORT_M | 6 | same | `test_`, `assert …, "msg"`; a bare assert gave exit 3 |
| PORT_K | 8 | `os`, `sys`, `tempfile`, `DBMBackend` | `test_`, one-comparison `assert`, the file must go under `tempfile.gettempdir()` |
| PORT_Q | 8 | same as K | same as K |

In K and Q, the cwd version failed: `✗ test_set_get › tree … the case made or changed test_51122160.db.db, which is kept`. So in K and Q the test cannot use the shared file at all.

## 4. Seeds (whole version run each time)

**Seed (a): the duplicate name with the proxy arguments**
- **ORIGINAL**
  - Printed `collected 28 items`, `DBMBackendConditionTest::test_backend_delete PASSED`, `28 passed`. Exit 0.
  - This tells nothing: the "Condition" label now runs the proxy arguments. pyright alone flags `reportRedeclaration`.
- **K**
  - Printed `! DBMBackendConditionTest_delete is bound at lines 144 and 145, so the name holds no one case: give each case a name of its own`, then `29 cases: 27 passed · 0 failed · 2 refused`. Exit 1.
  - This tells exactly which case did not run and what to change. Neither copy runs.
- **M**
  - Printed `collected 28 items from 10 functions`, dots, `28 passed`. Exit 0.
  - Silent: the dict literal drops the first row. pyright and ty are clean.
- **Q**
  - Printed `! a case of test_backend_delete at line 120 has no name, so the run cannot show it: bind each case to a name of its own`, then `✓ condition_delete` and `29 cases: 28 passed · 1 refused`. Exit 1.
  - This names the lost case and the fix. The copy runs under the old name with the proxy arguments.

**Seed (b): a case under `if RUN_EXTRA:`**
- **ORIGINAL**
  - True: `28 passed`. False: `collected 26 items`, `26 passed`. Exit 0 both times.
  - The NoLock lines vanish from the `-v` list, with no reason given.
- **K**
  - Both runs printed `! DBMBackendNoLockTest_delete at line 149 sits under the if at line 148 … give it a test of its own under @skip_if`, then `28 cases: 27 passed · 1 refused`. Exit 1 both times.
  - Clear about the fix. The two runs print the same output.
- **M**
  - True: `28 passed`. False: `collected 26 items`, dots, `26 passed`. Exit 0 both times.
  - Nothing tells which items ran.
- **Q**
  - True: `28 cases: 28 passed`. False: `27 cases: 27 passed`. Exit 0 both times.
  - `no_lock_delete` is simply absent.

## 5. Bugs and rough edges (not scored)

- **oxitest:**
  - Exits 0 with `no tests ran` on the original file.
  - The `-vv` that RUN.md gives never prints item names.
  - The class path is mangled (`_oxitest_collect_<hash>`).
  - Strict mode's `--tips` shows nothing for a bare assert.
  - The fixture cache line is noise.
  - The installed oxitest is an editable install whose source lies outside the venv. I judged it by its CLI, its output and its runtime API only.
- **K and Q:**
  - The count line omits `skipped`, although FORM.md shows it (confirmed).
  - `cases.py` exports `before`, which FORM.md omits.
- **Q:**
  - `installed()` runs twice at import.
  - NOTES claims that two cases of one test under one `if` both get the first call. I did not verify this.
- **ORIGINAL:** the setup_class KeyError traceback ends inside dogpile, not in the test.
- **All three non-M versions:** they need `filename` in the arguments, so "backend arguments `{"dogpile_lockfile": False}`" cannot be written as given.

Not checked: the loguru files beyond the baseline runs, Q's NOTES item 3, and the `NO_VALUE` hint loop that both K and Q's notes report.
