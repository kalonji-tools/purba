# Rater 3

PORT_R = purba, PORT_T = oxitest; wording K = `PURBA_WORDS=1`, wording M = `PURBA_WORDS=2` ([`KEY.txt`](KEY.txt)). The rater's report, word for word:

Overall, ORIGINAL_pytest ranks first. Only PORT_R refused a test defined twice. It also caught the redundant file-wide suppression. But it writes 2.8× the original's lines, and a raise that never happens shows up as an `UnboundLocalError`, not a failure. PORT_T is the clearest when a test fails: it has named cases and an assert message on every assert. But its runner said nothing about the duplicated test, and nothing about the file-wide mark. For PORT_R, wording M gave the right fix on both criteria 8 and 9. Wording K gave a false reason both times, and in criterion 8 following it caused a new error. All runs and copies are under `<eval>/blind/rater3/_review/`.

**1. Scores (5 = best; for both complexity rows, 5 = simplest)**

| Criterion | ORIGINAL | PORT_R | PORT_T |
|---|---|---|---|
| 1 Readability | 4 | 3 | 4 |
| 2 Clarity | 3 | 3 | 5 |
| 3 Ease of use | 5 | 3 | 4 |
| 4 Complexity for the tester | 4 | 3 | 2 |
| 5 Complexity of the implementation | 2 | 3 | 2 |
| 6 Minimum working test | 5 | 5 | 4 |
| 7 Fidelity | ref | 3 | 4 |
| 8 Test defined twice | 1 | K 3 · M 4 | 1 |
| 9 File-wide form | 4 | K 2 · M 4 | 1 |

**2. Each version**

ORIGINAL_pytest
- Strongest: it is the most compact (67 non-blank lines). Adding case "g" took one tuple line, and a failure shows a diff (`- g?` / `+ g!`).
- Weakest: `writer` and `reset_logger` come from `conftest.py` by name, so a test file does not show them. Neither ty nor pyright checks a fixture parameter. Duplicating a test is silent (criterion 8).

PORT_R
- Strongest: the runner checks the form. It blocked the duplicated test. A failure prints `expected 'g?\n'` and `reading 'g!\n'` under the assert.
- Weakest: it is long and repeats itself: 188 non-blank lines, and 40 of them are a `reset_logger()` or `make_writer()` call. The `try/except` + `isinstance` pattern turns a missing raise into `raised: UnboundLocalError`, exit 4, where the original shows "DID NOT RAISE". Pyright reports 37 errors on it, against 11 on the original.
- Its rules are 131 non-blank lines across four sheets. NOTES item 2 is true: 21 cases.

PORT_T
- Strongest: clarity. Cases have names (`function_constant`). Every assert has a message, and a failure prints `└ format '{message}!' should render 'g' as 'g?\n'`. ty is clean, and pyright reports only the 2 `_ymd` errors that the original has too.
- Weakest: the user must learn the most. Each parametrize needs a frozen dataclass. A stub-only type needs a `TYPE_CHECKING`/`else` shim (`test_add_option_format.py:15-23`). Strict mode adds its own rules. The runner said nothing in criteria 8 and 9.
- NOTES line 3 says ty and pyright are clean. Pyright is not clean: 2 errors, both in `test_internals.py`.

**3. Criteria 8 and 9, one line each**

Criterion 8: a test defined twice
- ORIGINAL, 1: it printed "21 passed", exit 0, with no warning. A probe showed the second copy ran (its `RuntimeError` came from line 35). Only pyright's `reportRedeclaration` noticed.
- PORT_T, 1: it printed "21 passed", exit 0. A probe showed the second copy ran (error at line 39).
- PORT_R wording K, 3: exit 4, and neither copy ran.
  - The first line was enough to fix it: `[name-bound-again] line 34 binds test_YMD_could_be_day again`. I renamed the copy, and 22 passed.
  - But it also says `the tag "smoke" stands twice on the test`, which is wrong: each copy carries the tag once.
  - The second line is false: `line 33 suppresses assert-before-expectation for no test`. I deleted line 33 as it says, and that gave a new error: `[assert-before-expectation] line 37`.
- PORT_R wording M, 4: exit 4. The second line was correct and enough: `line 33 suppresses assert-before-expectation, which line 5 already suppresses for test_YMD_could_be_day`. A rename gave 22 passed, exit 0. The "stands twice" clause is still wrong.

Criterion 9: a file-wide form
- ORIGINAL, 4: `pytestmark = pytest.mark.smoke` gave 21 passed, exit 0. A probe with the test's own mark removed showed that `-m smoke` still picks the test. The one cost is knowing the name `pytestmark`.
- PORT_T, 1: oxitest has no file-wide mark that I could find in `--help`, `dir(oxitest)` or the docstrings, and it tells you nothing about that.
  - `pytestmark = oxi.mark.smoke` gave 21 passed, exit 0, and it does nothing.
  - With the test's own mark removed, `-E 'mark(smoke)'` printed "no tests ran" and still exited 0.
- PORT_R wording K, 2: `suppress-module[...]` at line 1 gave exit 4, although all 21 tests passed. The line said `line 1 suppresses assert-before-expectation for no test`. It points at the right line, but "for no test" is false: the file has a test. Deleting line 1 gave exit 0.
- PORT_R wording M, 4: same exit 4. The line said `line 1 suppresses assert-before-expectation, which each test of the module suppresses itself`. That was enough: deleting either suppression gave 21 passed, exit 0.

**4. Ranking**

Weights out of 100: Readability 15, Clarity 15, Ease of use 15, Fidelity 15, Complexity for the tester 10, Criterion 8 10, Criterion 9 10, Complexity of the implementation 5, Minimum working test 5. The original has no fidelity score, so I compared all three without that row (out of 85).

| Version | Without fidelity | With fidelity |
|---|---|---|
| ORIGINAL_pytest | 3.59 | — |
| PORT_R wording M | 3.35 | 3.30 |
| PORT_T | 3.12 | 3.25 |
| PORT_R wording K | 3.00 | 3.00 |

1. ORIGINAL_pytest
2. PORT_R with wording M, about level with PORT_T
3. PORT_T
4. PORT_R with wording K

The two ports are within 0.05 of each other once fidelity counts. PORT_T wins on clarity and fidelity, and PORT_R with wording M wins on criteria 8 and 9.

**5. Minimum working test** (files: `_review/min_*/tests/test_min.py`, all pass)

| Version | Non-blank lines | Imports | Names the tester must know | Note |
|---|---|---|---|---|
| ORIGINAL | 6 | 1 | `logger`, the `test_` prefix | 5 lines if it uses the conftest `writer` fixture |
| PORT_R | 6 | 1 | `logger`, `test_` | needs `[tool.purba]` in `pyproject.toml`; an unused registered tag is a project error |
| PORT_T | 6 | 1 | `logger`, `test_`, and that strict mode wants an assert message | the first try aborted the run: `bare-assert line 8`, exit 3 |

**6. Bugs and rough edges (not scored)**
- **Ease-of-use run (criterion 3):**
  - Adding case "g" was one line in the original and in PORT_T. In PORT_R it was a new 7-line function.
  - PORT_T's runner turned a keyword typo into a collection error: `TypeError ... unexpected keyword argument 'expectd'`. ty caught the same typo before the run (`unknown-argument`).
  - My own new test in PORT_T aborted the whole run with exit 3 because its assert had no message (`bare-assert line 79`). That line was enough to fix it.
  - In PORT_R each new test that reads the writer added one pyright error on `.read` (`reportFunctionMemberAccess`).
- purba did not capture the logger's stderr: the debug line went to the terminal in the minimal test.
- oxitest exits 0 when an `-E` filter selects no test.
- In PORT_R, if `logger.add` does not raise, the test reports `UnboundLocalError` (exit 4) instead of a failure.
- PORT_T's `Writer` has no `clear` method (unused). Its NOTES say a teardown exception is only a printed notice; I did not probe that.
- I did not read the purba or oxitest source. The implementation scores come from the rules sheets, `--help`, `dir()` and the ports' workarounds.
