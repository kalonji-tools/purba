# Rater 3

The rater's final report, as written. Its letters: K = one, Q = any, M = oxitest ([`KEY.txt`](KEY.txt)).

All four versions pass as shipped. I reran each one: pytest gives 22 passed, exit 0. K gives 22 cases. Q gives 23 cases for 22 written tests. M gives "21 passed · 1 warning". K and Q use the same runner (`run.py`, 3,342 lines, and `cases.py`; `diff` shows no change) and the same loguru file. They differ in one flag (`PIPELINE = "one"` in K, `"any"` in Q) and in how the openfisca files are laid out. Of all the error lines from the seeds, K's were the most useful. M gave no line at all for two of the three seeds: it dropped the seeded case and exited 0. All my edits, probes and minimum tests are under the rater's `_review/`.

## 1. Scores

| Crit | ORIGINAL (pytest) | K | Q | M (oxitest) |
|---|---|---|---|---|
| 1 Readability | **5**: 67+22 non-blank lines. Each case is one tuple (`test_add_option_format.py:9-14`). | **3**: 120 lines. 16 case lines each repeat `writer=use(writer)`. `@before(reset_logger)` appears 8 times. The openfisca tests are merged into one file, split by section comments (:16, :57). | **3**: same loguru file as K. openfisca keeps 2 files and links them with `from test_write_parquet import one_file_per_entity` (:13). | **3**: 142+26 lines and 4 frozen dataclasses. A `TYPE_CHECKING` stand-in (:15-23) and a two-checker ignore comment (:137). The write sits in `__fixtures__.py`, so `test_write_parquet.py` (14 lines) writes nothing. |
| 2 Clarity | **4**: the cases have no names, and some ids are opaque (`test_invalid_format[format2]`). The failure diff is good: `assert 'Message: a\n' == 'Message: X\n'`. | **4**: named cases with keyword inputs. A failure shows `expected 'Message: X\n' (str)` / `reading` / `why they differ from character 9` / `inputs`. Two lines exist only for the form's rules, not for intent: `warns(FutureWarning…)` (:67) and `df.equals(df2) is True` (:50). | **4**: same as K. The report also prints the stage again under each file that imports it. | **4**: every assert states its intent, e.g. :102 "a format function that omits {exception} must not get the traceback appended". A failure shows the inputs, left/right and the message. A pass shows only dots, even with `-vv`. |
| 3 Ease of use | **4**: the new case is 1 line. A new openfisca file needs `mark.order(after="<node-id string>")`. The checkers report 11/9 before and after my additions, so nothing new. A typo breaks the whole file at collection: "number of names (3) must be equal to the number of values (2)". | **3**: the new case is 1 line, plus `writer=use(writer)`. The new openfisca file was **refused**. It passed only after I moved the test into `test_write_parquet.py`. Nothing new from the checkers. A typo refuses only that case, with "did you mean 'message'?", and pyright and ty both report `No parameter named "mesage"`. | **4**: the new file works through an import. ty adds one `import-not-found` for each importing file (12 diagnostics). Same hints as K. | **4**: the new case is 1 line. The new file reads `fx.openfisca.parquet_collection`. pyright reports 0 errors and ty prints "All checks passed!". A typo stops the whole file from collecting (`TypeError: FormatCase.__init__() got an unexpected keyword argument 'mesage'`); the checkers flag it. The strict-mode lines are bare (`dict-parametrize`, `bare-assert line 10`) and abort the whole run with exit 3. |
| 4 Complexity for the tester | **4**: parametrize, conftest fixtures, autouse, raises, `mark.order` with a node-id string, and a `TestCase` class. | **2**: 5 names plus 219 lines of rules in `FORM.md`. The port needed `is True`, `list(...)`, `int(...)`, an added `match=` and `warns`. | **2**: same as K, without the one-module rule, plus importing a stage. | **3**: dataclass cases, `fixture(lifetime, autouse)`, `__fixtures__.py`, `fx.<pkg>.<name>` and required assert messages. Traps on top: `Fixture[T]` fails ty, shared values arrive as proxies, and a type that exists only in stubs crashes collection. |
| 5 Complexity of the implementation | **4**: no runner code in the folder. The cross-file order needs the pytest-order plugin. The port needs no workarounds. | **2**: `run.py` has 2,984 non-blank lines and `cases.py` 239. It rewrites the AST, forks a process for each case and stage, and tracks paths. It prints its own fork() `DeprecationWarning` into the report (OUTPUT.txt:32). | **2**: same code. The flag `"any"` makes the stage run again in each importing file. | **2**: an external editable install with 52 public names on `import oxitest`. The port works around 5 defects (NOTES 1-2, `Fixture[T]`, FrozenProxy, no ordering mark). A teardown error still exits 0 (probed). |
| 6 Minimum working test | **5**: 8 + 5 lines. | **3**: 9 + 12 lines. The write and the read must sit in one file. The writing stage needs a real check, and it must write outside the run folder. | **3**: 9 + 12 lines. Two files are also allowed. | **4**: 13 + 5 lines. |
| 7 Fidelity | the reference | **4**: all 20 loguru cases, same values. It adds `match=` (:112), which is stricter. It merges the two openfisca files into one. It adds a FutureWarning check that will fail once pandas stops warning. It uses `int(sum())`. | **4**: same loguru file. openfisca keeps both files and adds `warns` (:23). The writing test runs twice in each run. | **4**: all 20 cases, same checks; `raises` has no `match=`, as in the original. The write moved into a fixture, so `test_write_parquet` now only reads back. A teardown error exits 0, which is looser than pytest. |
| 8a | **2** | **5** | **2** | **1** (silent drop) |
| 8b | n/a (runs, passes) | **5** | n/a (runs, passes) | n/a (runs, passes) |
| 8c | **3** | **5** | **4** | **1** (silent drop) |

M on 8a and 8c: I scored 1, not n/a. The seeded case never ran: the item count did not change and no line appeared. That is a silent drop, not a run.

## 2. Per version

**ORIGINAL**
- (+) Shortest of the four (89+65 non-blank lines), uses idioms most Python developers know, and gives a good diff on failure.
- (−) Tests in two files depend on each other only through a node-id string. On a clean data folder, seed (b) run alone fails with `FileNotFoundError`. On a folder left from an earlier run, it passes on stale files.
- (−) Nothing flags a cross-module mistake well (8a, 8c).

**K**
- (+) Its refusal lines name the rule, the file and the fix, every time (8a, 8b, 8c, typo).
- (+) Its report shows each check with the value it read, also when the check passes.
- (−) It refuses a second openfisca file, so the ease task cannot be done as written.
- (−) The form makes the port add `warns` for pandas' internal FutureWarning, a check the original did not make.
- (−) A 3.3k-line runner and 219 lines of rules.

**Q**
- (+) Keeps the original two-file layout, and a stage can be imported.
- (−) An imported stage runs again and is counted again (23 cases for 22; 27 for 25 after my additions).
- (−) ty cannot resolve the stage import.
- (−) Its line for 8a is wrong: it says "a test is a function named `test…`", but `test_format` is one. That refusal is also missing from Q's `FORM.md`.

**M**
- (+) Clean under both checkers. Assert messages state intent. Its shape is close to pytest.
- (−) Silently ignores a parametrize placed on a fixture or on an imported test, and exits 0. A file with no tests also exits 0 ("no tests ran").
- (−) Five workarounds in the port. Shared values arrive as a proxy, which pyarrow rejects: `TypeError: cannot construct a FileSource from two.parquet`.
- (−) A pass prints only dots.

## 3. Minimum working tests (non-blank lines / imports / names a tester must know)

| | loguru, one test with two cases | openfisca, write then read |
|---|---|---|
| ORIGINAL | 8 / `pytest`, `loguru` / `pytest.mark.parametrize` | 5, one file / `pandas` / none; relies on file order (two files would need `mark.order` + node-id) |
| K | 9 / `cases.case`, `loguru` / `case`, a case named by its variable | 12, **one file only** / `tempfile`, `pandas`, `cases.case, use` / `case`, `use`, the stage returns its product, the stage needs a check, write outside the run folder |
| Q | 9 / same as K / same as K | 12 in one file, or 2 files with `from test_w import written` (both pass) / same as K, plus the import |
| M | 13 / `dataclasses`, `oxitest`, `loguru` / `oxi.parametrize`, a frozen dataclass, an assert message (strict) | 5, one file / `pandas` / an assert message; relies on file order (stable in 5 runs with `--schedule random -n 4`) |

## 4. Seeds (exit codes are the same for the whole run and the seeded file alone, unless stated)

- **ORIGINAL a**: "test_more.py::test_format: duplicate parametrization of 'message'", exit 2. Names the mechanism, but not the cause (the function is shared with the other module) or the fix.
- **ORIGINAL b**: 23 passed, exit 0. Alone on a clean folder: `FileNotFoundError … household.parquet`, exit 1.
- **ORIGINAL c**: "PytestRemovedIn9Warning: Marks applied to fixtures have no effect" (:90), exit 0. Accurate, but it is only a warning.
- **K a**: "[case-of-another-module] format_question is a case of test_format, a test of tests/loguru/test_add_option_format.py: … move it beside test_format", exit 1. Complete.
- **K b**: "[stage-of-another-module] it takes one_file_per_entity, a stage of tests/openfisca/test_write_parquet.py … move test_household_parquet_has_four_rows into tests/openfisca/test_write_parquet.py", exit 1. Complete.
- **K c**: "writer_case is a case of writer, a fixture: a case is of a test … `case(test_…, x=use(writer, key=…))`", exit 1. Complete.
- **Q a**: "format_question at line 4 is a case of test_format, which is no test of this file: a test is a function named `test…`", exit 1. The fix it gives does not fit.
- **Q b**: 25 cases passed, exit 0. Alone it runs the stage too and passes.
- **Q c**: "writer_case … is a case of writer, which is no test of this file … to set an input of the fixture writer …", exit 1. Good.
- **M a**: no line. 22 items whole, "no tests ran" alone, exit 0. The case was dropped.
- **M b**: 23 items, "22 passed · 1 warning", exit 0. Alone it passes on a clean folder.
- **M c**: no line. 22 items whole, 20 alone, exit 0. A probe confirmed that `oxi.parametrize` on a fixture is ignored.

## 5. Bugs and rough edges (not scored)

- **K/Q, a failed stage does not block.** The stage failed ("the case made or changed two.parquet"), yet the later stage still ran and passed. `FORM.md:179` says a failed stage blocks each later stage. Probe: `_review/probe/K/tests/p/test_infolder.py`.
- **K/Q runner warning.** It prints its own `run.py:2792: DeprecationWarning … fork()` into the report.
- **M, loguru output leaks.** loguru's default stderr handler wrote into oxitest's report in my minimum test, which has no reset.
- **M, inconsistent advice.** The runtime error advises `Fixture[<type>]`, which ty rejects (`invalid-type-form`).
- **M, notes slip.** NOTES line 21 says the fixture is in `tests/__fixtures__.py`; it is in `tests/loguru/`.
- **All versions, state in site-packages.** The parquet, h5, json and config files written there outlive every run. The K/Q runner watches only its own folder.
- **I deleted test data.** I removed the two parquet files in site-packages to get a clean state; later runs wrote them again.

I did not read oxitest's source: the `oxitest.pth` file points outside my folder. I judged M from its CLI, `dir()`, the type signatures and runs. Each seed and probe was run once per version, so the timings and the order stability rest on few runs.
