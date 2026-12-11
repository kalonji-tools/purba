# Rater 2

The rater's final report, as written. Its letters: K = one, M = any, Q = oxitest ([`KEY.txt`](KEY.txt)).

All four versions pass as shipped, and I re-ran each one. pytest gives 22 passed. K gives 22 cases. M gives 23 cases for 22 written. Q shows "21 passed · 1 warning" over 22 items. K and M share one runner: run.py is identical in both, and only `PIPELINE = "one"` vs `"any"` in cases.py differs. Their loguru files are also byte-identical. K refuses a case of another module's test and a stage of another module, and each refusal line names the fix. M allows a stage of another module, but it runs that stage again in each file that imports it. Its line for a case of another module's test is weak, and its FORM.md does not document that refusal. Q (oxitest) is the only version that both type checkers pass clean. But it silently ignores two seeds, and its documented fixture typing breaks the checkers.

## 1. Scores

| Crit | ORIGINAL (pytest) | K | M | Q |
|---|---|---|---|---|
| 1 Readability | **4**: loguru file has 67 non-blank lines, with a compact parametrize table at :6-15. `writer` and the autouse reset are invisible (they live in conftest). | **3**: 120 lines. 16 cases are module assignments after each test, `writer=use(writer)` appears 20×, `@before(reset_logger)` 8×. | **3**: same loguru file. openfisca keeps two files, and the stage is visible at `from test_write_parquet import one_file_per_entity` :13. | **3**: 142+26 lines. TYPE_CHECKING stand-in at :15-23, 4 case dataclasses, a double-ignore line at :137. The openfisca write is hidden in `__fixtures__.py:31`. |
| 2 Clarity | **3**: case ids such as `format2` and `e-<lambda>-e`, no messages. The diff on failure is good. | **4**: named cases. A failure shows `expected 'Message: A\n'`, `reading`, `why … differ from character 9`, and `inputs`. | **4**: same as K. The dependency shows by import. | **4**: named cases and intent messages ("a format function that omits {exception} must not get the traceback appended"). But test_write_parquet.py only reads back; the write is elsewhere. |
| 3 Ease of use | **4**: a new case is one tuple. A new file needs `order(after="test_write_parquet.py::TestWriteParquet::…")`. Checkers stay at 11/9. A typo gives "number of names (3) must be equal to the number of values (2)" and interrupts collection (exit 2). | **3**: a new case is one line. The second openfisca file was refused (`[stage-of-another-module] … move … into tests/openfisca/test_write_parquet.py`), so I moved it there. A typo gives "did you mean 'message'?". Checkers stay at 13/10. | **4**: all tasks worked. Typo help is as in K. ty adds `import-not-found` for each importing file (11→12). It reports 27 cases for 25 written. | **3**: a new case is one line. My new test aborted the whole run (exit 3, `bare-assert line 194`) until I added a message. The openfisca file worked through `fx.openfisca.parquet_collection`. Checkers 0/0. A typo gives a raw `TypeError: FormatCase.__init__() got an unexpected keyword argument 'mesage'`, then "collected 0 items" and exit 3. |
| 4 Tester complexity | **4**: parametrize, fixtures injected by name, autouse conftest, raises, the order plugin. | **2**: FORM.md is 219 lines. Names: case, use, before, raises, warns. Rules: one-comparison asserts; `==` by type forces `int()` (:83); an unexpected warning fails, which forces `warns` (:67); a stage must check and return; a pipeline sits in one module. | **2**: K's rules minus the one-module rule, plus importing a stage. | **2**: a frozen dataclass per parametrized test, 4 fixture lifetimes, `__fixtures__.py`, `fx.<pkg>.<name>` vs `Fixture[T]`, FrozenProxy, strict mode (messages, at least 2 cases), the TYPE_CHECKING trap. |
| 5 Impl complexity | **4**: pytest plus the pytest-order plugin; no other workaround. | **2**: run.py (2,984 non-blank lines) and cases.py (239) sit in the folder. They do AST rewriting, a fork tree, path tracking and stocks. | **2**: the same runner plus a cross-module loader (`far`), which re-runs stages. | **2**: 52 public names. The port works around 5 defects: a stub-only alias, `Yields`, `Fixture[T]`, FrozenProxy, ty ignore syntax. |
| 6 Min test | **5**: 8+8 lines | **4**: 9+12 lines | **4**: 9+10+6 lines | **3**: 13+14 lines; it fails both checkers |
| 7 Fidelity | reference | **4** | **4** | **4** |
| 8a | n/a | **5** | **2** | n/a |
| 8b | n/a | **5** | n/a | n/a |
| 8c | **3** | **4** | **3** | n/a |

**Fidelity detail:**
- **K:** all 20 loguru items keep their values. It adds `match=` to test_invalid_format (:112), which is stricter. The logger resets only before each case. The two openfisca files are merged into one. `int(sum())` replaces the plain sum. A new `warns(FutureWarning)` check fails if pandas stops warning. Test 2 is blocked if the stage fails; the original runs it anyway.
- **M:** loguru as in K. openfisca keeps the two files. `.sum().item()` replaces the plain sum. The same `warns` is added.
- **Q:** the loguru checks are the same, with no extra `match=`. `writer` is now a class. A teardown error is only a warning: my probe gave "20 warnings", exit 0. In openfisca, the write moved into a package fixture, and test 1 only compares the read-back with the fixture's frame. Test 2 checks verbatim (`.all()`, `sum() == 2950`), and it passes alone from a clean state. The original's test 2 alone, from a clean state, gave `FileNotFoundError`.

## 2. Per version

- **ORIGINAL:** strong: shortest files, the familiar parametrize table, and a good diff on failure. Weak: the ordering is a string node id. Run alone, pytest-order prints "WARNING: cannot execute … ignoring the marker" and then passes only on files left in site-packages (cold: `FileNotFoundError`, exit 1). Applying parametrize to a test imported from another module is silently dropped (22 items, exit 0).
- **K:** strong: the most useful failure and refusal lines (case, line, expected, reading, why, inputs, and the fix to make). Weak: the new openfisca layout I was asked for is impossible, so the stage and every test using it share one file. 20 repeats of `use(writer)`. Inherited checker errors (13/10). Its own fork DeprecationWarning is printed in the report.
- **M:** strong: keeps the original two-file layout, and a test in another file can start from the stage. Weak: the stage counts again in each importing file (23 cases for 22 written). ty reports `Cannot resolve imported module test_write_parquet`. The cross-module case line ends "a test is a function named `test…`", although test_format is one, and FORM.md (M) never lists that refusal.
- **Q:** strong: pyright and ty are clean (0/0). Assert messages state intent. The openfisca tests run alone or in any order. Weak: seeds a and c are silently ignored with exit 0. `Fixture[Path]` runs but fails both checkers. A module-lifetime `str` fixture through `fx` arrives as a FrozenProxy that `Path()` and pandas reject. `-vv` shows only dots.

## 3. Minimum working tests (`_review/min_*`)

| Version | loguru (lines; imports; names) | openfisca (lines; files; imports; names) |
|---|---|---|
| ORIGINAL | 8; pytest, loguru; `pytest.mark.parametrize` | 8; one file; tempfile, Path, pandas; none (definition order) |
| K | 9; cases, loguru; `case` | 12; one file (two files are refused); tempfile, Path, pandas, cases; `case`, `use`. The stage must hold a comparison check (`assert path.exists() is True`): "no check ran" is refused, and so is a bare `assert path.exists()`. |
| M | 9; same as K | 10+6; two files; adds `from test_write_min import written`; `case`, `use`. ty flags the import. |
| Q | 13; dataclass, oxitest, loguru; `oxi.parametrize`, a frozen dataclass, an assert message | 14; one file; tempfile, Path, oxitest, pandas, `Fixture`; `oxi.fixture(lifetime=…)`, `Fixture[T]`. The "writing test" can only request the fixture that writes. 2 pyright + 2 ty errors. |

All pass. ORIGINAL, K and Q min tests are clean under both checkers except Q's `Fixture[T]`.

## 4. Seeds (whole run / file alone)

**ORIGINAL**
- **a:** no way to write it. The nearest thing is a wrapper test calling `original.test_format`: "23 passed" exit 0 / "1 passed" exit 0, so n/a. The literal mark-stacking form was silently dropped (22 passed).
- **b:** written with the order mark: "23 passed" exit 0 / alone exit 0 with "WARNING: cannot execute 'test_household_has_four_rows' relative to others … ignoring the marker." Nothing wrong reported, so n/a.
- **c:** no `case()`. The nearest thing is a parametrize mark on a fixture: "test_add_option_format.py:90: PytestRemovedIn9Warning: Marks applied to fixtures have no effect" plus a docs link, exit 0 / 0. It says what is wrong, but buried in the warning summary with exit 0.

**K**
- **a:** "[case-of-another-module] format_question is a case of test_format, a test of tests/loguru/test_add_option_format.py: … so move it beside test_format", exit 1 / 1. It says what is wrong and the exact fix.
- **b:** "[stage-of-another-module] it takes one_file_per_entity, a stage of tests/openfisca/test_write_parquet.py … move test_household_has_four_rows into tests/openfisca/test_write_parquet.py", exit 1 / 1. Exact.
- **c:** "writer_case is a case of writer, a fixture: a case is of a test … `case(test_…, x=use(writer, key=…))`", exit 1 / 1. The fault is clear; the fix is a template that assumes `writer` has an input, and it has none.

**M**
- **a:** "format_question at line 5 is a case of test_format, which is no test of this file: a test is a function named `test…`", exit 1 / 1. It names the case, but the last clause misleads and it gives no fix.
- **b:** "25 passed" exit 0 / "2 cases: 2 passed" exit 0 (the stage re-ran). n/a.
- **c:** "writer_case at line 158 is a case of writer, which is no test of this file … to set an input of the fixture writer …", exit 1 / 1. Partly clear; "of this file" points the wrong way.

**Q**
- **a:** literal `oxi.parametrize(question=…)(test_format)` gave "21 passed · 1 warning" (22 items, the case dropped), exit 0. Alone: "collected 0 items … no tests ran", exit 0. Silent, so n/a. A wrapper test ran: 23 passed + 1 warning.
- **b:** "22 passed · 1 warning" exit 0 / "1 passed" exit 0. n/a.
- **c:** `@oxi.parametrize` on an inline `@oxi.fixture` gave "21 passed · 1 warning" exit 0 / "20 passed" exit 0. Silent, so n/a.

## 5. Bugs and rough edges (not scored)

- **K/M:** the runner prints its own `run.py:2792: DeprecationWarning: … use of fork()` into the report. K's NOTES cites line 2787.
- **M:** a refusal that its FORM.md does not document (FORM.md:207 dropped it; run.py:3146-3149 still emits it).
- **Q:**
  - The summary counts a warned test outside "passed" (21 of 22).
  - One collection error or strict violation aborts every file.
  - `UnannotatedFixtureParamError` says "Unannotated" for `two_rows: Path`. Its suggested fix, `Fixture[<type>]`, fails both checkers.
  - The NOTES put `reset_logger` in `tests/__fixtures__.py`; it is in `tests/loguru/__fixtures__.py`.
- **All versions:** they write parquet, json and h5 files into site-packages and leave them. To test a cold start I moved `test_parquet_collection` aside once and restored it.

Not checked: I did not read oxitest's source, which lives outside the allowed paths; I used only its `--help` and docstrings. My seed (c) and seed (a) for ORIGINAL and Q are my "nearest thing" choices, and other forms could behave differently. All scratch work, with each runner's saved output (`*.out`), is under the rater's `_review/`.
