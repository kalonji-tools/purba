**Rater 2: four versions of dogpile.cache's `test_dbm_backend.py`, scored on 7 criteria and 2 seeds**

K and M are the same case form with the same runner. The only difference is that K's runner refuses any `case(…)` nested under a statement or bound twice (`TOP_ONLY`, an 87-line source reader). M is the same form plus "stocks". Q is oxitest with `parametrize`.

Q keeps the most of the original: one shared `test_fname`, and the check `_eq(…, NO_VALUE)`. K and M move the file into each case's own temp dir, so the cases no longer share it, and they turn the check into `isinstance(…, NoValue)`.

On the seeds, only K's run reported both faults. The original and Q stayed silent on both: exit 0, everything passed. M caught the reused name but dropped a case under a false `if` without a word.

All numbers below come from runs in `_review/`.

## 1. Scores (dogpile file only)

| | ORIGINAL_pytest | PORT_K | PORT_M | PORT_Q |
|---|---|---|---|---|
| 1 Readability | **4**: 114 non-blank lines. The tests live only in `_GenericBackendTestSuite` (L78-90); the 4 classes (L116-148) hold only config. You must know `python_classes="*Test"` (pyproject L7). | **3**: 132 non-blank, the longest. Two test bodies are copied (L151-168). `not (condition_installed and proxy_installed and no_lock_installed)` appears twice. Every body sits inside `with teardown_method(backend):`. | **4**: 102 non-blank. Each test is 4 lines (L72-84). A case reads `proxy_delete = case(test_backend_delete, backend=use(DBMBackendProxyTest))`. You must know `Samples`/`Fingerprints` to follow L44-65. | **4**: 103 non-blank. The `CASES` dict (L88-101) has one comment per original class. `fx.dbm_file` and the teardown are hidden inside `_backend` (L104-118). |
| 2 Clarity | **3**: The inputs sit in class attributes. `"wrap": [ProxyBackend]` looks active, but `_backend()` never reads it. A failure prints `b'some value' != <dogpile.cache.api.NoValue object>`; 4 failures took 114 lines. | **4**: The failure block shows `expected an instance of NoValue`, `reading b'some value' (bytes)`, the full `inputs config_args={…}`, and a seed line. Against that, `isinstance` paraphrases the original check, and `⚠ … reads the private name _backend` prints under every case. | **4**: Same failure block, but `inputs backend=use(DBMBackendConditionTest)` hides the arguments. Also uses `isinstance`. | **4**: Keeps `NO_VALUE`. L93 says "_backend() never reads "wrap"". A failure shows the case fields and `- left: b'some value' / + right: <…NoValue object>`. Against that, it points at L40 (inside `_eq`), the test line is only in the trace, and a passing run prints dots only. |
| 3 Ease of use | **4**: The new case is 4 lines, but running it on delete only needs `test_backend_delete = _GenericBackendTestSuite.test_backend_delete`. A new test is 6 lines and gives 4 items. Misspelling `config_arg`: no checker error, then `ERROR at setup … KeyError: 'filename'`. | **3**: The case is 2 lines. A misspelling gives `did you mean 'config_args'?`, and pyright and ty flag it too. The new test is 14 lines (the 4-line `skip_if` copied, the `with`, 3 case lines). Covering `DBMBackendTest` would need yet another copied body. | **4**: The case is 3 lines (stock subclass plus case). A misspelling gives `did you mean 'backend'?` plus both checkers. The new test is 6 lines plus 4 cases; 33 passed. pyright said `"DBMBackendTest" is possibly unbound` for my case in its own `if has_fcntl:`. | **4**: The case is one keyword: `@oxi.parametrize(**CASES, no_dogpile_lock=BackendCase(…))`. A misspelling: both checkers flag it, and the run gives `TypeError … unexpected keyword argument 'config_arg'`, but it collected 0 items for the whole run (exit 3). The new test is 7 lines, gives 4 items, and both checkers are clean. |
| 4 Tester complexity | **4**: Class pattern, inheritance, `setup_class`/`teardown_method`, `pytest.skip`. | **2**: FORM.md is 223 lines. This file runs into the one-path rule (the teardown `if` was refused), "act ends at first check", `with` as the undo, the files rule, literal-only expected values, cases only at the top of the module, and `skip_if` per test only. | **2**: The same rules minus top-only, plus stocks: `sample`/`discard`/`fingerprint(value, /)` and `use(Class)`. | **3**: `oxi.fixture(lifetime=…)` with yield, frozen-dataclass cases, `fx.<name>`, `oxi.skip`, `current_test().on_teardown`, and strict rules. I checked two strict refusals myself: `module-level-def gen_some_key` and `must be a frozen dataclass`. |
| 5 Implementation complexity | **4**: The port works around nothing. pytest itself is 39,933 lines in the venv. | **3**: `run.py` is 3,032 non-blank lines and `cases.py` 240. The port works around 5 things (NOTES items 2-7). | **3**: 2,948 + 238 non-blank lines. The port works around the temp dir and `isinstance`, and adds a fingerprint that opens the dbm file. | **2**: A Rust runner plus a bridge, with 52 public names. The port works around FrozenProxy (I checked: removing `str()` gives 8 errors, `not FrozenProxy`), inherited Test* classes collecting 0 items (I checked: exit 0), `Fixture[str]` failing both checkers, frozen dataclasses, and private helper names. |
| 6 Minimum test | **5**: 6 lines, 2 imports. | **3**: 8 lines, 4 imports, plus the files rule. | **3**: same as K. | **4**: 6 lines, 2 imports, plus the message rule. |
| 7 Fidelity | — (reference) | **3**: The same 8 checks. The file moved to each case's temp dir, so it is no longer shared. `isinstance` is equivalent, because `NoValue` is a one-member Enum. The `DBMBackendTest` body is copied: in my failure probe I edited one copy, and `DBMBackendTest_delete` still passed. | **3**: The same 8 checks, no shared file, `isinstance`. `installed()` (L32-41) builds with the filename only, not each class's arguments. It adds a guard that a read does not change the file. | **5**: The same `_eq`/`NO_VALUE` checks, and all items share `test_fname` through the module fixture. Small deltas: the setup check runs per item, not per class. Its cleanup really runs; the original's `teardown()` never runs under pytest 9 (my base run left `test_51122160.db.db` behind). |
| 8a duplicate name | **1**: silent. | **5**: names the line pair and the fix. | **4**: names the lost line and the fix, but the copy passes under the old name. | **1**: silent. |
| 8b case under `if` | **2**: only the item list shrinks. | **5**: same refusal and fix on both runs. | **2**: the case silently disappears. | **1**: only the count changes. |

## 2. Per version

**ORIGINAL_pytest**
- Strong: a new test in the suite (6 lines) gives 4 items for free, and the minimum test is the shortest.
- Weak: the run says nothing on either seed. The `wrap` key is dead config. The module `teardown()` never runs under pytest 9 and leaves `.db.db` and `.rw.lock` behind.

**PORT_K (case form, cases only at the top)**
- Strong: the best seed reports, and the runner suggests the right input name on a misspelling.
- Weak: the longest file, copied test bodies that drift apart, a duplicated joined `skip_if`, a teardown written as a `with`, and the private-name warning under all 8 cases.

**PORT_M (case form with stocks)**
- Strong: the shortest and clearest test bodies (4 lines), and one line per case.
- Weak: a failure shows `use(DBMBackendConditionTest)` rather than the arguments, the stock concepts must be learned, and a case under a false `if` disappears silently.

**PORT_Q (oxitest)**
- Strong: the most faithful port (shared file, `NO_VALUE`, cleanup), clean on both type checkers, and adding a case or a test is cheap.
- Weak: silent on both seeds, a passing run prints dots only, framework workarounds (FrozenProxy, inherited classes), and one collection error stops every file.

## 3. Minimum working test (saved in `_review/min/<V>/tests/test_min.py`)

| Version | Non-blank lines | Imports | Names to know | First try |
|---|---|---|---|---|
| ORIGINAL_pytest | 6 | `sys`, `DBMBackend` | `test_` prefix, `assert` | passed; left db files in the folder |
| PORT_K | 8 | `os`, `sys`, `tempfile`, `DBMBackend` | `test_` prefix, one-comparison `assert`, the file must go under `tempfile.gettempdir()` | failed: `the case made or changed test_51122160.db.db, which is kept` |
| PORT_M | 8 | same as K | same as K | same failure as K |
| PORT_Q | 6 | `sys`, `DBMBackend` | `test_` prefix, `assert` with a message | `bare-assert line 9 … aborting (exit 3)`; also left db files |

After the fix, all four pass, and pyright and ty are clean on all four.

## 4. Seeds (whole version each time)

**Seed a: copy of the lock-factory delete case, same name, ProxyBackend arguments**
- **Original** (second `class DBMBackendConditionTest` with the proxy config):
  - Printed `DBMBackendConditionTest::test_backend_delete PASSED … 28 passed`, exit 0.
  - The condition case vanished without a trace. Only pyright said `obscured by a declaration of the same name`.
- **K**:
  - Printed `! DBMBackendConditionTest_delete is bound at lines 144 and 145, so the name holds no one case: give each case a name of its own`.
  - Count: `29 cases: 27 passed · 1… 2 refused`, exit 1. The run is exact.
- **M** (the copy had to sit after the proxy class, at L132; at L121 it would raise NameError):
  - Printed `! a case of test_backend_delete at line 120 has no name, so the run cannot show it: bind each case to a name of its own`.
  - Count: `28 passed · 1 refused`, exit 1.
  - It names the lost case and the fix, but `✓ condition_delete` now silently runs the proxy arguments.
- **Q** (duplicate `"condition"` key in `CASES`):
  - Printed dots and `28 passed`, exit 0. Both checkers clean.
  - The row was replaced for both tests, and nothing said so.
  - The per-test variant, `parametrize(**CASES, condition=…)`, instead gives `TypeError … multiple values for keyword argument 'condition'`, exit 3.

**Seed b: no-lock case under `if RUN_EXTRA:`**
- **Original**: True gave 28 passed; False gave `26 passed`, exit 0 both times. The two NoLock items drop out of the `-v` list, with no reason given.
- **K**: True and False printed the same thing: `! DBMBackendNoLockTest_delete at line 149 sits under the \`if\` at line 148 … give it a test of its own under @skip_if` and `28 cases: 27 passed · 1 refused`, exit 1. It is clear, though even the True run does not run the case.
- **M**: True listed `✓ no_lock_delete` and 28 passed. False printed `27 cases: 27 passed` with nothing naming the missing case, exit 0.
- **Q**: True gave 28 passed; False gave `collected 26 items` and `26 passed`, dots only, exit 0. Only the count tells.

## 5. Bugs and rough edges (not scored)

- **K/M:** `== NO_VALUE` is refused with the hint "write a literal, or take it as an input of the case". Taking it as an input is refused too: `gives expected=…, an expected value, which computes NO_VALUE`. I checked this.
- **K/M:** the count line leaves out `skipped`, although FORM.md L223 promises it.
- **K:** the refusal lines print above the test heading, not under it.
- **Q:** an inherited-only `Test*` class collects nothing: `no tests ran`, exit 0.
- **Q:** a module-lifetime fixture value arrives as a FrozenProxy and breaks `os.path`.
- **Q:** one collection error stops the whole run, including the loguru file.
- **Q:** a failure points at the helper line, L40.
- **Original (kept by all ports):** `wrap` is never applied, so the "Proxy" case tests the same thing as the Condition case. Only Q says so in a comment.

Not checked: I did not read oxitest's bridge source, because its `.pth` points outside my folder; I only introspected its public API. I did not check M's NOTES claim 3 (two cases under one `if` both get the first call). The loguru file was run but not scored.
