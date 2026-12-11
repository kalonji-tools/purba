# Rater 1

The rater's final report, as written. Its letters: K = any, M = oxitest, Q = one ([`KEY.txt`](KEY.txt)).

I ran all four versions, the edits, the minimal tests and the three seeds in copies under `_review/`.

K and Q share one runner: `run.py` is identical in both, and `cases.py` differs in one constant, `PIPELINE = "any"` against `"one"`. Their loguru files are byte-identical, so the two differ only in the openfisca layout and in whether a test may reach across modules. Q is the only version that refuses all three seeds with a line that names the fix. M is the only version where both type checkers are clean (0 and 0), but it silently drops seeds a and c: it exits 0 and the new case never runs. The original is the shortest and the most familiar. It hides the openfisca dependency in a node-id string, and run alone it passes on a stale file.

## 1. Scores

| Crit. | ORIGINAL | K | M | Q |
|---|---|---|---|---|
| 1 Readability | **4**: loguru file is 67 non-blank lines, 6 cases in one table (`:9-14`). `writer` and the autouse reset come unseen from conftest. | **3**: 120 non-blank lines. `writer=use(writer)` is repeated 16× and `@before(reset_logger)` 8×. | **3**: 142 non-blank lines and 4 frozen dataclasses. The `TYPE_CHECKING/else` stand-in sits at `:15-23`. Ignore comments push a line to 164 chars (`__fixtures__.py:22`). The parquet write is in `__fixtures__.py`, not in the test. | **3**: loguru as K. Both openfisca tests are in one 70-line file with `# ── test_write_parquet.py ──` banners. |
| 2 Clarity | **3**: case ids are generated (`test_format[e-<lambda>-e]`). The dependency exists only as `order(after="test_write_parquet.py::…")`. The failure diff is good: `assert 'Message: a\n' == 'Message: A\n'`. | **4**: cases have names (`format_level_twice`). A failure prints `expected / reading / why / inputs` ("they differ from character 9"). The stage is explicit: `use(one_file_per_entity)`. Workaround noise (`is True`, `.item()`, `warns(...)`) reads like intent. | **4**: assert messages state the intent ("markup inside a field's format spec is the field's output…"). A failure shows the params, left/right with a caret, and the message. A passing run prints only dots, even with `-vv`. The summary says `21 passed · 1 warning` when 22 passed. | **4**: as K, and the dependency is local to one file. |
| 3 Ease of use | **4**: the case is 1 line. The person test is 6 lines, but I had to copy the node-id string. Checkers are unchanged at 11 pyright errors / 9 ty diagnostics (baseline). | **4**: the case is 1 line, with `writer=use(writer)` repeated. The new file works (27 cases for 25 written). ty adds `Cannot resolve imported module test_write_parquet` (12 diagnostics). Runner errors help, e.g. `did you mean 'expected'?`. | **4**: the case is 1 line. The new file is 10 lines via `fx.openfisca.parquet_collection`. My loguru test first aborted with `bare-assert line 195` (exit 3, no hint how to fix). Checkers 0/0. | **3**: a second openfisca file is refused: `[stage-of-another-module] … move test_person_has_five_rows into tests/openfisca/test_write_parquet.py`. Done there instead: 25 passed. Checkers unchanged at 13/10. |
| 4 Tester complexity | **4**: parametrize, fixture/conftest/autouse, `raises(match)`, and the plugin mark `order(after=<node id>)`. | **2**: FORM.md is 219 lines. Imports `case/use/before/raises/warns`, plus rules: the act/check split, one path, check shapes, `==` by type, an unexpected warning fails, `raises` needs `match`, stages. The port hit 4 rule-forced edits (NOTES:5-8). | **3**: parametrize with frozen dataclasses, `fixture(lifetime, autouse)`, `__fixtures__.py`, `fx.<pkg>.<name>`, assert messages (strict). Undocumented traps I verified: FrozenProxy, `Fixture[T]` failing the checkers, the `get_type_hints` NameError. | **2**: K's rules plus one: a pipeline sits in one module. |
| 5 Implementation | **4**: no runner in the folder. The port uses 4 pytest names and pytest-order, and works around nothing. | **3**: `run.py` is 3342 lines and `cases.py` 318, both in the folder (a fork per case, assert rewriting, replay). The port works around 4 rules, and the stage re-runs for each module that imports it. | **2**: a Rust runner with a Python bridge, an SBOM of 293 components, 45 names in `__all__`. The port works around 5 problems: the FormatFunction stand-in (without it: `NameError`, verified), `Iterator` in place of `Yields`, 4 per-checker ignores, FrozenProxy wrapped in a dataclass, `Fixture[T]` replaced by `fx`. | **3**: same runner as K; one constant differs. |
| 6 Min test | **5**: 8 + 5 lines, needs only `parametrize` (parquet pair relies on file order) | **4**: 9 + 12 lines; needs `case`, `use` and a product | **3**: 13 + 5 or 11 lines; needs dataclass, `parametrize`, a message (fixture form: `str()` needed) | **4**: same as K, in one file |
| 7 Fidelity | reference | **4**: the same checks on all 22. Stricter: `match=` added on `test_invalid_format`. Added check: `warns(FutureWarning)`, which fails once pandas stops warning. The write runs twice (23 cases). | **4**: loguru checks are identical, plus messages; `invalid_format` has no `match`, as in the original. openfisca: the write moved into a package fixture, so test 1 only checks the read-back. Test 2 now runs alone, which is stronger. | **4**: the same checks as K, with `int()` in place of `.item()`. The two original files are merged into one. |
| 8a | **2**: collection error, and all 22 tests are blocked | **3**: refused; the hint misdirects | **1**: silent, exit 0, the case never ran | **5**: names the rule and the fix |
| 8b | n/a: ran and passed (23 passed) | n/a: ran and passed (25 cases) | n/a: ran and passed (22 items) | **5**: names the rule and the fix |
| 8c | **3**: a warning with file:line and a docs link, exit 0 | **4**: names the case, the fixture and a fix with an example | **1**: silent; the case is dropped | **5**: says "a fixture", and gives the fix |

## 2. Per version

- **ORIGINAL**
  - Strong: the most compact code (67 lines), the most familiar names, no workarounds.
  - Weak: `order(after=…)` does not pull in the writer. With `household.parquet` moved aside, seed b run alone gives `FileNotFoundError`; with the stale file in place it passes.
  - Weak: seed a stops the whole run (exit 2, 0 tests run).
- **K**
  - Strong: the clearest report on screen (every check is shown with its reading; failures show expected, reading, why and inputs). Good refusal hints (`did you mean 'expected'?`).
  - Weak: the most verbose cases (16× `writer=use(writer)`). The stage runs again in each module that imports it: 23 cases for 22 written.
  - Weak: ty cannot resolve the cross-module import. The seed-a text "a test is a function named `test…`" is said of `test_format`, which is named `test_…`.
- **M**
  - Strong: type checkers clean. Assert messages state the intent. Good failure diff with a caret. The read test runs alone.
  - Weak: seeds a and c are silently ignored, with exit 0.
  - Weak: `no tests ran` also exits 0.
  - Weak: undocumented traps cost workarounds: FrozenProxy (`TypeError: cannot construct a FileSource from two.parquet`) and `Fixture[str]` (ty `invalid-type-form` ×2).
  - Weak: a passing run shows only dots.
- **Q**
  - Strong: the best refusal lines (a tag, the rule and the fix, for all 3 seeds). The pipeline is local to one file.
  - Weak: same verbosity as K. Cannot put a test that starts from a stage in a second file, which the task asked for. Merges two original files into one.

## 3. Minimum working tests

All passed. Pyright and ty report 0 on each. Counts are non-blank lines.

| Version | loguru (lines; imports; names) | openfisca |
|---|---|---|
| ORIGINAL | 8; `pytest`, `logger`; `parametrize` | 5, one file; `pandas` only. Relies on file order: `test_read` alone gives `FileNotFoundError`. |
| K | 9; `case`, `logger`; `case` | 12, one file (two are allowed); `tempfile`, `case`, `use`. The stage must check something, or it is refused with "no check ran" and the read is blocked. It must write to tempfile, because the run folder is watched. |
| M | 13; `dataclass`, `oxi`, `logger`; `parametrize`, frozen dataclass, assert message (the port's strict mode refuses dict cases: `dict-parametrize`) | 5 by file order (5/5 passes with `-n 4 --schedule random`; alone it fails), or 11 with a fixture (`oxi.fixture`, `Fixtures`, `fx.two_rows`, and `str()` because of FrozenProxy). One file. |
| Q | 9; same as K | 12; one file required |

## 4. Seeds (whole run / file alone)

**Seed a: a case of `test_format` in a new file**
- ORIGINAL: `duplicate parametrization of 'message'`. Exit 2 / 2. Says what clashed, not why and not the fix; the whole run is interrupted.
- K: `format_question at line 5 is a case of test_format, which is no test of this file: a test is a function named test…`. Exit 1 / 1. Gives the place; the hint misleads.
- M: 22 items, no `question` item; alone: `collected 0 items … no tests ran`. Exit 0 / 0. Tells nothing.
- Q: `[case-of-another-module] … a case sits in the module of its test, so move it beside test_format`. Exit 1 / 1. Gives what, where and the fix.

**Seed b: a test that starts from the writer's stage, in a new file**
- ORIGINAL: `test_household_has_four_rows PASSED`. Exit 0 / 0. n/a; alone it passed only on the stale file.
- K: `✓ … len(household) == 4`, with the stage re-run. Exit 0 / 0. n/a.
- M: `22 passed · 1 warning`; alone `1 passed`. Exit 0 / 0. n/a.
- Q: `[stage-of-another-module] it takes one_file_per_entity … move test_household_has_four_rows into tests/openfisca/test_write_parquet.py`. Exit 1 / 1. Gives the fix.

**Seed c: a case whose first argument is a fixture**
- ORIGINAL: `PytestRemovedIn9Warning: Marks applied to fixtures have no effect`. Exit 0 / 0. Says the mark is dead, but not how to add the case.
- K: `writer_case at line 158 is a case of writer, which is no test of this file …; to set an input of the fixture writer … case(test_…, x=use(writer, key=…))`. Exit 1 / 1. Gives the fix.
- M: `21 passed · 1 warning`. Exit 0 / 0. Silent. A probe test that uses the fixture ran once, so the case is dropped.
- Q: `writer_case is a case of writer, a fixture: a case is of a test …` and the same fix. Exit 1 / 1. Clearest of the four.

Seeds a and c have no direct form in ORIGINAL or M. I ran the nearest thing: a parametrize mark put on the imported test, and on a fixture defined in the file.

## 5. Rough edges (not scored)

- K/Q print the runner's own `run.py:2792: DeprecationWarning: … multi-threaded, use of fork()` in every openfisca run.
- K counts the stage once more for each module that imports it (23 for 22).
- M: the `-vv` given in RUN.md still shows only dots.
- M: a misnamed test parameter fails with `TypeError` at oxitest's `_runners.py:201`, not at the test's line.
- M: loguru's stderr lines leak onto the screen during the minimal test.
- M: the screen says 24 passed while `--json` says 25.
- M NOTES gives the place of `reset_logger` as `tests/__fixtures__.py`; it is in `tests/loguru/__fixtures__.py`.
- All versions leave parquet, h5 and json files in site-packages. ORIGINAL and M's file-order pair depend on that state when run alone.

I did not check M's claim that a teardown exception is only a notice, nor K/Q's claim that the fork warning no longer fails a case (I saw it printed, never failing). I did not read oxitest's source: its editable install points outside my folder, so its API figures come from introspection and the SBOM.
