RATER 2 REPORT. I scored three versions: the ORIGINAL (pytest), PORT_R (oxitest 4.0.0, strict="abort") and PORT_T (purba, with the rules sheets).

The original pytest version is still the best version overall, and PORT_T comes a close second. PORT_T is the clear best on the four tag criteria (8–11). Each fault there prints a line that names the fix, and only the affected tests stop. PORT_R is the most faithful port and the only one the type checkers pass cleanly. But its tag selection fails silently: `-E 'mark(smoke)'` printed "no tests ran" and exited 0 in three separate ways. I ran every check below in copies under `_review/`.

**1. Scores (5 = best; for criteria 4 and 5, 5 = simplest)**

| Criterion | ORIGINAL | PORT_R | PORT_T |
|---|---|---|---|
| 1 Readability | 4 | 3 | 3 |
| 2 Clarity | 3 | 4 | 4 |
| 3 Ease of use | 4 | 4 | 3 |
| 4 Complexity, tester | 3 | 2 | 3 |
| 5 Complexity, implementation | 2 | 2 | 3 |
| 6 Minimum test | 5 | 4 | 4 |
| 7 Fidelity | (reference) | 5 | 4 |
| 8 Tag import gone | 3 | 2 | 5 |
| 9 Tag from a name | 5 | 1 | 3 |
| 10 Same tag twice | 4 | 4 | 3 |
| 11 Misspelled query | 2 | 1 | K: 4 / M: 5 |

**2. Each version**

- **ORIGINAL (pytest)**
  - Strongest: it is short. The format test is 87 lines, and a new case is one tuple line (`("g", "{message}!", "g!\n")`), which passed on the first run.
  - Weakest: `writer` comes from conftest with nothing in the test file to show it. A failure shows `- b + a`, which does not say which side is which.
  - A misspelled `-m smkoe` printed only "21 deselected / 0 selected" (exit 5) and did not name the typo.
  - Neither checker catches a short case tuple: ty stays at 9 diagnostics and pyright at 11.
- **PORT_R (oxitest)**
  - Strongest: named, typed cases (`function_constant=FormatCase(...)`) and an intent message on every assert. ty passes, and both checkers caught a missing case field before the run (`missing-argument … expected`, line 65).
  - Weakest: tag selection fails silently. These three runs each printed "collected 0 items / no tests ran" with exit 0:
    - `-E 'mark(smkoe)'` (misspelled);
    - `@getattr(oxi.mark, SMOKE)`;
    - `from oxitest import mark` with `@mark.smoke`.
  - Friction: my new test without an assert message stopped the whole suite (`bare-assert line 79`, exit 3).
  - The `TYPE_CHECKING`/`else` stand-in (lines 15–23) and the two-checker ignore comment on line 137 are noise.
- **PORT_T (purba)**
  - Strongest: precise messages that stop only the tests they name. For example: `[computed-expected] line 82 computes message + "!\n", and an expected value is a literal`, and `the try at line 124 expects TypeError, and the statement did not raise it`. A failure shows `expected` and `reading` separately.
  - Weakest: repetition. The format file is 244 lines. It calls `reset_logger()` 20 times, has the `error = None` try/except block 9 times and repeats the markup regex 5 times. A new case is a new 7-line function.
  - Both checkers report `Module purba has no member tag`. pyright went from 34 to 36 errors on my 2 new tests (`writer.read` on FunctionType).
  - 3 out of 3 pytest-style probes were blocked: a fixture parameter, an assert before the end, and `assert x`.

**3. Criteria 8–11, one line each**

- **Criterion 8 (tag import gone)**
  - ORIGINAL, 3: `NameError: name 'pytest' is not defined` was enough to fix it. `name 'mark' is not defined` does not name its module. No test ran ("Interrupted", exit 2).
  - PORT_R, 2: `NameError: name 'oxi' is not defined`, and no test ran ("collected 0 items", exit 3). My fix from that line, `import oxi`, gave `ModuleNotFoundError`, so the line was not enough.
  - PORT_T, 5: `[foreign-decorator] the decorator tag is not purba's; the file does not import it from purba` was enough for both import forms. The other 20 tests ran and passed (exit 4).
- **Criterion 9 (tag from a name)**
  - ORIGINAL, 5: `@getattr(pytest.mark, SMOKE)` works. `-m smoke` selected 1 test and it passed; the full run passed 21.
  - PORT_R, 1: the smoke run printed "no tests ran", exit 0, and nothing named a fault. The full run passed 21, so the mark exists but the selection misses it.
  - PORT_T, 3: the smoke run printed only "0 cases", exit 2, with no reason. The full run printed `purba cannot read the tag SMOKE; a tag is one string, such as @purba.tag("slow")`, and that line was enough to fix it.
- **Criterion 10 (same tag twice)**
  - ORIGINAL, 4: printed nothing, and the test ran and passed.
  - PORT_R, 4: printed nothing, and the test ran and passed.
  - PORT_T, 3: `the tag "smoke" stands twice on the test`. The line was enough to fix it, but the 4 tests were blocked (exit 4) for a duplicate that does no harm. The line has no line number.
- **Criterion 11 (misspelled query)**
  - ORIGINAL, 2: exit 5, "0 selected", and no hint that the tag was wrong.
  - PORT_R, 1: "no tests ran", exit 0, which is a false green.
  - PORT_T wording K, 4: `tag(smkoe) names no tag of [tool.purba.tags]; the nearest is smoke`, exit 3. Enough to fix it, but the sentence is awkward and "smoke" is not quoted.
  - PORT_T wording M, 5: `[tool.purba.tags] holds no tag "smkoe"; did you mean "smoke"?`, exit 3. Both words are quoted and the line reads as a fix.

**4. Ranking and weighting**

Weights: criteria 1, 2, 3, 4 and 6 are 10% each; criterion 5 is 5%; criteria 8–11 are 7.5% each. Fidelity is left out so the original can be compared; I use it only between the ports. For PORT_T on criterion 11, I used the mean of K and M.

| Version | Weighted score | With wording K | With wording M |
|---|---|---|---|
| ORIGINAL | 3.59 | | |
| PORT_T | 3.54 | 3.50 | 3.59 |
| PORT_R | 2.82 | | |

With fidelity added at 15% for the ports, PORT_T scores 3.61 and PORT_R 3.15.

**Ranking:** 1. ORIGINAL, 2. PORT_T (close; it ties ORIGINAL with wording M), 3. PORT_R.

**Fidelity detail (criterion 7)**
- PORT_R checks the same things in all 21 items. It adds assert messages. It has no `writer.clear`, which no test used. A teardown exception is now only a warning: I probed it, and the run printed "21 warnings" with exit 0.
- PORT_T checks the same 20 loguru cases. Its try/except form still fails when nothing is raised (I probed this). The dateutil test is now 4 tests, so `smoke` selects 4. It is stricter where a bare truth check became `is True`. It drops the reset after each test.

**5. Minimum working test**

| Version | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| ORIGINAL | 5 | 1 | `logger`; the `writer` fixture and its `.read()`, both from conftest |
| PORT_R | 6 | 1 | `logger`; a `list.append` sink. The assert needs a message, or strict mode stops the whole suite |
| PORT_T | 6 | 1 | `logger`; a `list.append` sink. It does not reset loguru, so the default stderr line leaks into the output |

All three tests passed. With a wrong expected value, each one failed with a readable diff.

**6. Bugs and rough edges (not scored)**
- **oxitest selection is inconsistent.** With `from oxitest import mark`, `mark(smoke)` selected 0 tests, `not mark(smoke)` selected 20, and `mark(smoke) or not mark(smoke)` selected 21. So the smoke test is in neither set. The unknown-mark check does see that form: `smokee` is refused.
- oxitest exits 0 on "no tests ran". `-vv` prints only dots, with no test names. When `oxi.raises` fails, the report points first at `oxitest/_bridge/_raises.py:40`.
- PORT_R's NOTES say "ty and pyright are clean". pyright reports 2 errors at `test_internals.py:12` and `:32`.
- purba ships no type information for `tag`, so both checkers flag every tag.
- purba's line "the decorator purba.tag is not purba's" reads as a contradiction.
- `@.purba/failed.q` is missing from QUERY.md, as the PORT_T NOTES say.

I did not read either runner's source, because it is outside my folder. The ease-of-use times are rough, not measured with a clock. For criterion 10, I doubled the tag on all four of PORT_T's split tests.
