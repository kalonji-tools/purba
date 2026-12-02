# Rater 1

KEY: PORT_R = purba, PORT_T = oxitest. The report below is the rater's final answer, word for word.

The original pytest version and PORT_T (oxitest) score almost the same: 3.95 against 3.90. PORT_R (purba) is clearly last at 3.35. PORT_T is the most faithful port, gets a clean result from both type checkers, and handled all three skip edits as a Python developer would expect. PORT_R's tests are explicit and its error lines are the most precise of the three. But it is the longest form, and its strict rules refused two of the three skip edits.

I ran every suite, both checkers and every edit. All my files are under `<eval>/blind/rater1/_review/`, in `c3/`, `c6/`, `c8/`, `c9/`, `c10/` and `probe/`.

**1. Scores (5 = best; for both complexity rows, 5 = simplest)**

| Criterion | ORIGINAL | PORT_R | PORT_T |
|---|---|---|---|
| 1 Readability | 4 | 3 | 4 |
| 2 Clarity | 4 | 4 | 4 |
| 3 Ease of use | 4 | 3 | 4 |
| 4 Complexity for the tester | 3 | 3 | 2 |
| 5 Complexity of the implementation | 2 | 4 | 2 |
| 6 Minimum working test | 5 | 4 | 4 |
| 7 Fidelity | (reference) | 4 | 5 |
| 8 A reason from a name | 5 | 2 | 5 |
| 9 The skip twice | 5 | 2 | 5 |
| 10 A condition that is no bool | 2 | 4 | 5 |

**2. Each version**

ORIGINAL (pytest):
- Strongest: it is the most compact. `test_add_option_format.py` has 87 lines, and a new `test_format` case was one line, `("g", "{message}!", "g!\n")`.
- Weakest: a string condition on `skipif` is run as Python code. With `CI=true` the run printed `Error evaluating 'skipif' condition / true / NameError: name 'true' is not defined` (exit 1).
  - With `CI=0` the test ran with no warning, although CI was set.
- The conftest `writer` stores state as attributes on a function, so the checkers flag it: ty reports 9 diagnostics and pyright 9 errors plus 2 warnings.
- Generated test ids are hard to read, for example `test_format[e-<lambda>-e]`.

PORT_R (purba):
- Strongest: the runner's own lines are precise and say how to fix the fault.
  - `[computed-expected] line 15 computes want, and an expected value is a literal`
  - `skip_if stands twice on the test; join the conditions with or, under one reason`
  - A failure prints `expected ['b\n'] / reading ['a\n']`.
- Weakest: without parametrize or `raises`, the file grows to 245 lines. There are six near-copies of the `test_format` body and eight `error = None; try/except` blocks (for example L119-149).
- pyright finds 39 errors, plus 2 more for each test added (`writer.read` on a function type).
- `test_add_option_format.py` resets the logger only before each test, not after it.

PORT_T (oxitest):
- Strongest: the cases are named frozen dataclasses (`unclosed_tag=MarkupCase(fmt="<red>")`), and each assert carries a message that states the test's intent. Both ty and pyright report 0 issues.
  - ty pointed at the exact fault in a broken case: `missing-argument ... expected` at L65.
- Weakest: there are the most concepts to learn (see criterion 4). Strict mode stopped my new test until its assert had a message: `bare-assert line 187`, exit 3.
- The output at `-vv` names no test and no skip reason. It prints only `.....................s`; the reason appears only in `--json`.
- The port needs a workaround for oxitest at `test_add_option_format.py:15-23`.

**3. Criteria 8, 9 and 10**

Criterion 8, a reason from a name:
- ORIGINAL, 5: `reason=REASON` worked and the test ran (PASSED). When I forced the skip, it printed `SKIPPED [1] ...:10: Windows can't delete file in use`.
- PORT_R, 2: purba refused it. It printed `project error: the reason of skip_if is no string literal with text`, and the test did not run (exit 4). The line was enough to fix it, but the fix puts the literal back, so the reason cannot come from `REASON` at all. `REASON` is left as dead code.
- PORT_T, 5: `reason=REASON` worked and the test ran. The forced skip reported `"message": "Windows can't delete file in use"` in the JSON.

Criterion 9, the skip twice:
- ORIGINAL, 5: both marks were accepted and the test ran. Forcing the second skip printed `needs Python 3.8`.
- PORT_R, 2: purba refused it with `skip_if stands twice on the test; join the conditions with or, under one reason`, and the test did not run.
  - The line was enough: the fix `os.name == "nt" or sys.version_info < (3, 8)` gives exit 0.
  - But the two reasons merge into one.
- PORT_T, 5: the stacked marks were accepted and the test ran. The second one fired with its own reason.

Criterion 10, a condition that is no bool. With the version check gone, the test raises `NameError` wherever it runs on 3.12; that is expected.
- ORIGINAL, 2:
  - CI unset: the test ran and FAILED with `NameError` (exit 1).
  - `CI=true`: the setup ERROR shown in section 2 (exit 1).
  - The line hints at the fault but does not name it: a reader must already know pytest runs string conditions as code. `bool(...)` fixes it.
- PORT_R, 4:
  - CI unset: `project error: TypeError: the condition of skip_if is a NoneType, not a bool`, and the whole file was blocked (exit 4).
  - `CI=true`: the same error, with `is a str`.
  - The line was enough. After `bool(...)`, CI unset gave `raised: NameError` (exit 4), and `CI=true` gave `skipped: not on CI` (exit 0).
- PORT_T, 5: it uses ordinary Python truthiness and needed no fix. CI unset: the test ran and errored with `NameError` (exit 1). `CI=true`: `21 passed · 1 skipped` (exit 0).

**4. Ranking and weighting**

Weights: readability 15%, clarity 15%, ease of use 15%, complexity for the tester 15%, fidelity 15%, implementation complexity 5%, minimum test 5%, and criteria 8, 9 and 10 at 5% each. The original takes 5 for fidelity, since it is the reference.

1. ORIGINAL, 3.95
2. PORT_T, 3.90
3. PORT_R, 3.35

Between the two ports only, PORT_T leads clearly. It wins fidelity, all three skip edits, and checker cleanliness.

**5. Minimum working test** (files at `_review/c6/{O,R,T}/tests/test_min.py`; all pass)

| | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| ORIGINAL | 5 | 1 (`from loguru import logger`) | the `test_` prefix; the `writer` fixture from conftest and its `.read()`; `reset_logger` runs on its own |
| PORT_R | 6 | 1 | the `test_` prefix; the expectation must be last, with a literal on one side. I used a list's `append` as the sink. |
| PORT_T | 6 | 1 | the `test_` prefix; strict mode needs an assert message; `__fixtures__.py` resets the logger on its own |

**Criterion 3 in detail**
- ORIGINAL: the case was 1 line and the new test 4 lines. It passed on the first run. The checkers showed nothing new, but the 9 old errors remain.
- PORT_R: the case was a new 7-line function and the new test 7 lines. It passed on the first run. pyright added 2 errors (41 in total). The runner's lines were good (`the parameter writer has no default ...`).
- PORT_T: the case was 1 line and the new test 5 lines. It took 2 runs, because of the strict abort. Both checkers stayed clean.

**6. Bugs and rough edges (not scored)**
- PORT_T: strict mode checks a missing skip reason only when the skip is active. `skip(when=False)` with no reason passed; `skip(when=True)` aborted with `missing-mark-reason`. I confirmed this note of the porter.
- PORT_T: I confirmed the autouse fixture in `__fixtures__.py` really runs: when I removed it, my probe test failed.
- PORT_T: I did not test the porter's claim that oxitest calls `get_type_hints()` at collection, which is the reason for the workaround at L15-23.
- PORT_R: one non-bool condition blocks every test in its file.
- PORT_R: the min test does not reset the logger, so loguru's default stderr line is printed into purba's output.
- PORT_R: purba writes a `.purba/` folder where it runs.
- Both NOTES.md files are stale. PORT_R quotes `2 cases`, but OUTPUT.txt has 22. PORT_T cites a `run-output.txt` that does not exist and says `1 passed`.
- pytest: `skipif("true")` raises `NameError`, and a set `CI=0` runs the test with no warning.

I did not check the porters' claims about oxitest's documentation (the docs are not in the folder), nor purba's private-name warning. The code of neither runner is in the folder, so I scored criterion 5 from what each API demands and what each port had to work around.
