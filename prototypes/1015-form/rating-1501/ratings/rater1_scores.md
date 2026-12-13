All four versions run green as shipped: 28 items, exit 0 each. All four catch a mutant that deletes the wrong key (`backend.delete("other_key")`). The versions differ most in what the run says about a case it did not run:
- **PORT_K** refuses and names the fix in both seeds.
- **PORT_Q** refuses the duplicate name but drops the case under the `if` without a word.
- **pytest** and **PORT_M** are silent in both seeds.

PORT_K and PORT_Q keep a runner of about 3.3k lines in their own folder. PORT_M keeps the original's check (`== NO_VALUE`) and its shared file most closely, but works around three oxitest defects in this one file. Scores 1–7 are on dogpile.cache's file alone. I ran everything in copies under `_review/`.

**1. Scores (5 = best; on criteria 4 and 5, 5 = simplest)**

| Criterion | ORIGINAL_pytest | PORT_K | PORT_M | PORT_Q |
|---|---|---|---|---|
| 1 Readability | 4: 114 non-blank lines, the known class-suite form. Each input is a class attribute, reached through inheritance and `self._backend()` (L69-75, L116-148). | 3: 132 non-blank lines, the most. 4 test functions, 2 of them copies (L117-122 = L151-156). Each body sits inside `with teardown_method(backend):`. | 4: 103 non-blank lines. The `CASES` dict has one comment per original class (L88-101). Tests are 5 lines. Each test reaches its file through `fx.dbm_file` and `_backend(case, …)`. | 4: 102 non-blank lines. Bodies are 3-4 lines (L72-84). Each class is followed by its two case lines (L108-145). `fingerprint()` (L63-65) is unclear to a newcomer. |
| 2 Clarity | 3: the input is hidden in `config_args`. `"wrap": [ProxyBackend]` (L135) is never applied by `_backend()`. A failure shows `AssertionError: b'some value' != <dogpile.cache.api.NoValue object>` through the `eq_` frame. | 3: case lines show the config (L144-146). The check is `isinstance(…, NoValue)` and the cleanup sits in the body. The failure on screen is the fullest: `expected an instance of NoValue / reading b'some value' (bytes) / inputs config_args={…'lock_factory'…}`. | 4: `_eq(backend.get_serialized(some_key), NO_VALUE)` (L135) is the original expectation. A failure shows `condition - test_backend_delete`, the case fields and `- left: b'some value' + right: <NoValue object>`. The location it gives is `_eq` at L40. | 4: pure bodies, with a typed `backend: DBMBackend`. A failure shows `expected an instance of NoValue … inputs backend=use(DBMBackendConditionTest)`, without the arguments. |
| 3 Ease of use | 3: +10 non-blank lines. A delete-only case needs a class plus `test_backend_delete = _GenericBackendTestSuite.test_backend_delete`. Result: 13 passed. A typo (`config_arg`) gives `KeyError: 'filename'` deep in `dogpile/cache/backends/file.py:142`. No checker flags it. | 3: +28 non-blank lines, because the new test needs a copied fcntl twin. All cases pass. A typo gives `gives 'config_arg', which is no input of test_backend_delete; did you mean 'config_args'?`, and pyright and ty both flag it. | 4: +11 non-blank lines (one keyword row, then `@oxi.parametrize(**CASES)`). Result: 33 passed, pyright and ty 0. Both checkers flag a typo, but the run says `collected 0 items` (loguru too) and exits 3. | 4: +14 non-blank lines. The case needs a new stock subclass; `use(Backend, config_args=…)` is refused with `a stock's state comes from acts, so a case cannot set it`. Result: 33 passed. A typo gives `did you mean 'backend'?` and both checkers flag it. |
| 4 Complexity for the tester | 4: `*Test` classes with `python_classes`, `setup_class`, `teardown_method`, `pytest.skip`, suite inheritance. | 3: only 2 form names (`case`, `skip_if`). The rules forced 4 workarounds: a literal expected value (`isinstance`), the one-path rule (teardown as a `with`), no case under an `if` (copied tests), no file in the run folder. FORM.md is 223 lines. | 3: about 8 names: `parametrize`, a frozen dataclass row, compact `case: BackendCase`, `fixture(lifetime="module")`, `fx: Fixtures`, `current_test().on_teardown`, `oxi.skip`, the `_`-prefix rule. Plus the `str()` workaround. | 2: `case`, `use`, `skip_if`, `Samples`, `Fingerprints`, and `sample`/`discard`/`fingerprint`. A case cannot set a stock's input, so each config needs its own subclass. The same FORM rules apply. |
| 5 Complexity of the implementation | 4: pytest sits outside the folder. The file needs one config line (pyproject.toml:7) and no workarounds. | 1: run.py has 3396 lines and cases.py 321, with 113 top-level defs (AST rewrite, a fork per case, a watch on the run folder, stages, stocks). | 2: a Rust runner outside the folder, 52 public names. This file works around 3 defects: `str()` for FrozenProxy (L109-111; without it, a TypeError), `fx: Fixtures` in place of `Fixture[str]`, and classes turned into rows. I confirmed that inherited `Test*` classes give `collected 0 items … no tests ran`. | 1: run.py has 3305 lines and cases.py 317. It is K's engine without K's 91-line refusal of a case that is not at the top level. |
| 6 Minimum working test | 5: 6 lines, 2 imports. | 4: 8 lines, 4 imports. The file must go to the temp dir. | 4: 6 lines. The assert needs a message. | 4: 8 lines, 4 imports (same as K). |
| 7 Fidelity | the reference | 3: the shared file is lost (L67). The skip conditions of 3 classes are joined (L113-115). `isinstance` replaces `== NO_VALUE`. | 4: the same expectation (L135). The shared file stays in the run folder (L71-76), with the cleanup pytest 9 skips. Setup runs per item; fcntl is a runtime skip. | 3: the shared file is lost (L56). `installed()` ignores each class's arguments (L38). It adds a fingerprint of all rows. It keeps the `if has_fcntl:` class. |
| 8a Duplicate case name | 1: silent (see section 4). | 5: refuses both copies and names lines 144 and 145. | 1: silent, the report is dots only. | 4: refuses the first copy with a fix; the second copy runs. |
| 8b Case under `if RUN_EXTRA:` | 2: the case's name is missing from the item list when False; nothing more. | 5: names the line and the fix, in both runs. | 1: only the count changes. | 2: the case line is missing from the report when False; nothing more. |

Fidelity details: `NoValue` is an enum with one member (`api.py` L19, L40), so `isinstance(…, NoValue)` is equal in effect to `== NO_VALUE`. All three ports keep the original's unused `wrap`.

**2. Per version**

- **ORIGINAL_pytest**
  - Strong: the shortest minimum test, and a familiar form.
  - Weak: `teardown()` never runs on pytest 9; it left `test_51122160.db.db` and `.rw.lock` in the run folder.
  - Weak: a duplicate class silently replaces the first. Only pyright sees it: `Class declaration "DBMBackendConditionTest" is obscured…`.
  - Weak: a typo surfaces as a `KeyError` inside dogpile.
- **PORT_K**
  - Strong: the clearest refusals and failure reports (`did you mean 'config_args'?`, `inputs config_args=…`). Every case is named, even on a pass.
  - Weak: a case may not sit under an `if`, so `DBMBackendTest` needs copied test bodies (4 tests for 2).
  - Weak: noise; `⚠ line 118 reads the private name _backend` prints under each of the 8 cases.
  - Weak: pyright still flags the `_backend_loader` import from `region`.
- **PORT_M**
  - Strong: the most faithful port (`== NO_VALUE`, the shared file, and a cleanup that really runs). Both checkers are clean.
  - Weak: a pass prints only dots, even with `-vv`, so no case names appear.
  - Weak: one bad line in one file stops the whole run (`collected 0 items`, exit 3).
  - Weak: the three workarounds, confirmed above.
- **PORT_Q**
  - Strong: short, pure test bodies; cases sit right next to their class; both checkers are clean.
  - Weak: the stock idea (`Samples`/`Fingerprints`) for a simple dbm file. A case cannot set the stock's input, so each config needs a subclass.
  - Weak: a case under an `if` passes the runner's source checks unseen (bug 3 in section 5).

**3. Minimum working test** (in `_review/c6/<version>/tests/test_min.py`; all pass, and pyright and ty report 0)

| Version | Non-blank lines | Imports | What a tester must know |
|---|---|---|---|
| ORIGINAL_pytest | 6 | `sys`, `DBMBackend` | the `test_` prefix. It leaves `.db.db` and `.rw.lock` in the run folder. |
| PORT_K | 8 | `os`, `sys`, `tempfile`, `DBMBackend` | `test_`, and that the file must go in `tempfile.gettempdir()`. |
| PORT_M | 6 | `sys`, `DBMBackend` | `test_`, and that the assert needs a message. It leaves the files in the run folder. |
| PORT_Q | 8 | same as K | same as K |

No version needs an import from its form.
- **PORT_K / PORT_Q:** written to the run folder, the test fails with `✗ test_set_get › tree … the case made or changed test_51122160.db.db, which is kept`.
- **PORT_M:** with a bare assert, the run stops with `STRICT VIOLATIONS … bare-assert line 9 … aborting (exit 3)`.

**4. Seeds** (each run is the whole version)

Seed (a): copy the Condition delete case, keep its name, give it the Proxy arguments.
- **ORIGINAL_pytest:** `collected 28 items`, `DBMBackendConditionTest::test_backend_delete PASSED`, `28 passed`, exit 0. The copied class replaced the first. The item that ran under the Condition name had the Proxy arguments. Nothing said so.
- **PORT_K:** `! DBMBackendConditionTest_delete is bound at lines 144 and 145, so the name holds no one case: give each case a name of its own`. Count: `29 cases: 27 passed · 0 failed · 2 refused`, exit 1. It names both lines and gives the fix.
- **PORT_M** (a duplicate key in `CASES`): `collected 28 items from 10 functions`, 28 dots, `28 passed`, exit 0. The Condition row became Proxy in both tests, and nothing showed it.
  - Variant, a duplicate keyword on `parametrize`: `TypeError: … got multiple values for keyword argument 'condition'` at L129, `collected 0 items`, exit 3.
- **PORT_Q:** `! a case of test_backend_delete at line 120 has no name, so the run cannot show it: bind each case to a name of its own`. Then `✓ condition_delete` (the copy) passed. Count: `29 cases: 28 passed · 1 refused`, exit 1. It tells which case did not run and how to fix it.

Seed (b): a case under `if RUN_EXTRA:`. Each line gives the True run, then the False run.
- **ORIGINAL_pytest** (the NoLock class): True gives `28 passed`, exit 0. False gives `collected 26 items … 26 passed`, exit 0; the NoLock lines are just absent.
- **PORT_K:** both runs print the same: `! DBMBackendNoLockTest_delete at line 149 sits under the `if` at line 148 … give it a test of its own under @skip_if`. Count: `28 cases: 27 passed · 1 refused`, exit 1 in both. It refuses even when the flag is True, but it tells exactly what to change.
- **PORT_M** (the `no_lock` row): True gives `28 passed`, exit 0. False gives `collected 26 items … 26 passed`, exit 0. Only the counts and `fixture cache: 5/6` changed.
- **PORT_Q:** True gives `✓ no_lock_delete`, `28 passed`, exit 0. False gives `27 cases: 27 passed`, exit 0; the line is just absent, with no notice.

**5. Bugs and rough edges (not scored)**

1. **Original:** pytest 9 does not call the module's `teardown()` (the nose-style hook was removed), so the dbm files are left behind. I confirmed this.
2. **PORT_K:**
   - FORM.md L210 refuses every `yield` and every decorator except `@skip`/`@skip_if`, but the runner accepts the port's `@contextmanager` helper.
   - `run.py tests tests/dogpile` runs the dogpile file twice (46 cases).
   - The count line leaves out `skipped`.
3. **PORT_Q:** a case under a module-level `if` passes the runner's source checks unseen. In a probe, `second = case(test_echo, given=2, expected=str(2))` under `if True:` passed (✓). The same line at the top level was refused: `computes str(2)`.
4. **PORT_M / oxitest:**
   - A collection error in one file collects 0 items for the whole run.
   - The internal module name `_oxitest_collect_c99d4678b1b9.MutexLock` leaks into failure output.
   - The FrozenProxy and inherited-class problems in section 1 are confirmed.

What I did not check: oxitest is installed in editable mode from a path outside my folder, so I did not read its source. I judged it only from its CLI help, its docstrings and the runs. The type checkers ran from the uvx cache with `--offline`.
