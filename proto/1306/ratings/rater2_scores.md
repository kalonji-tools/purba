The original pytest file comes out best overall. The oxitest port (S) is the most faithful and the clearest. The three purba builds (Q, R and T) run the same test code and the same rules, and they print the same output except for one line: the project-error line about the file whose name holds a space. All three builds skip that file, so a failure I seeded in it never ran in any purba run until I renamed the file. The builds differ only in how well that one line tells you what to do. All runs and probes are under `<eval>/blind/rater2/_review/`.

**1. Scores (5 = best; for both complexity rows, 5 = simplest)**

| Criterion | ORIGINAL | S (oxitest) | Q (purba) | R (purba) | T (purba) |
|---|---|---|---|---|---|
| 1 Readability | 4 | 3 | 4 | 4 | 4 |
| 2 Clarity | 4 | 5 | 3 | 3 | 3 |
| 3 Ease of use | 5 | 3 | 3 | 3 | 3 |
| 4 Complexity for the tester | 3 | 2 | 4 | 4 | 4 |
| 5 Complexity of the implementation | 2 | 1 | 3 | 3 | 3 |
| 6 Minimum working test | 5 | 4 | 4 | 4 | 4 |
| 7 Fidelity | (reference) | 5 | 4 | 4 | 4 |
| 8 File name with a space | 5 | 4 | 3 | 2 | 3 |

**2. Per version**

- **ORIGINAL (pytest)**
  - Strongest: it is the shortest (67 non-blank lines) and the easiest to change. A new case is one line in the table, and it passed on the first run.
  - A misspelled fixture prints `fixture 'writr' not found` and lists the fixtures that exist.
  - Weakest: `writer` and the autouse reset are invisible magic from `conftest.py`, and some ids say nothing (`test_invalid_format[format2]`).
  - pyright finds 9 errors, all of them in `conftest.py`.
- **S (oxitest)**
  - Strongest: it is the clearest. Cases have names (`function_constant`), and every assert has a message that states its intent. A failure prints left and right, a caret under the first difference, the message and the parameter values. ty and pyright are both clean, and pyright caught a wrong case-field type I seeded (`expected=3`).
  - Weakest: the tester has the most to learn and to work around:
    - The `TYPE_CHECKING`/`else` stand-in at `test_add_option_format.py:15-23` is needed only because oxitest reads type hints at collection. Without it, collection fails with a long internal traceback (verified).
    - When a case field and a test parameter have different names, no checker catches it. It fails at run time with `TypeError ... unexpected keyword argument 'message'`, and the location shown is `oxitest/_bridge/_runners.py:160`, not the test.
    - One bare assert stops the whole run: `bare-assert line 78 ... aborting (exit 3)`.
- **Q, R and T (purba, identical code and rules)**
  - Strongest: tests are plain functions with nothing imported from the runner. The runner's own errors name the rule, give the line and give the fix, for example `[computed-expected] line 32 computes expected, and an expected value is a literal`.
  - Weakest, ease of use: with no parametrize, the file is 222 lines and 20 near-duplicate functions. A new case costs a 5-line function, and a table loop is refused (`[assert-before-expectation]`).
  - Weakest, type checkers: pyright gives 28 errors on one file, and every new test adds one more `Cannot access attribute "read" for class "FunctionType"`.
  - Weakest, clarity: if loguru stops raising, the result is not a failure. It shows as `project error: [second-path] line 15 reaches line 10 of raised, which did not run` and the case is counted as blocked (verified).

**3. Criterion 8, one line per version**

- **ORIGINAL 5**: the copy ran as `tests/test_add_option_format copy.py::...`, and both seeded failures ran in every run. `pytest --lf` (line 43 of `--help`) reran both before and after the rename. The only friction: pasting the id without quotes gives `ERROR: file or directory not found`.
- **S 4**: both seeded failures ran and `--lf` reran both in every state. But the passing output never names the copy (`-vv` prints only dots). `--lf` appears only in `oxitest run --help`, not in the `oxitest --help` that `RUN.md` names.
- **Q 3**: `project error: no query can name this file, because its path holds " "; rename it`. This tells you what to do. But the copy's seeded failure never ran, and `rerun 1 failed: purba @.purba/failed.q` left it out. After the rename both failures ran (`40 cases: 38 passed, 2 failed`) and the rerun ran both. After renaming back, the failure was hidden again.
- **R 2**: `[unnamed-path] no query can name this file, because its path holds " "`. It does not say to rename the file, and its run behaviour is the same as Q's.
- **T 3**: `[unnamed-path] the path holds " ", which an id cannot hold; rename the file`. This gives the cause in terms of the id you see on screen, the fix, and a tag you can search for. Its run behaviour is the same as Q's.

**4. Overall ranking**

Weights: Readability 15%, Clarity 15%, Ease of use 20%, Tester complexity 10%, Implementation complexity 5%, Minimum test 5%, Fidelity 15%, Criterion 8 15%. The original's fidelity counts as 5 because it is the reference.

1. ORIGINAL 4.35
2. S 3.60
3. T 3.45 (ties Q; T ranks above Q on the criterion-8 wording)
4. Q 3.45
5. R 3.30

**5. Minimum working test** (each saved in `_review/min/<version>/tests/test_min.py`; all pass)

| Version | Non-blank lines | Imports | What the tester must know |
|---|---|---|---|
| ORIGINAL | 5 | 1 | `logger`; the `writer` fixture, injected by parameter name; the `test_` prefix; `.read()` |
| S | 6 | 1 | `logger`; the `test_` prefix; the assert must carry a message (strict). I built the writer inline because `Writer` is not a fixture. |
| Q, R, T | 6 | 1 | `logger`; the `test` prefix; the assert comes last and its expected value is a literal. I built the writer inline because purba has no fixtures. |

**6. Bugs and rough edges (not scored)**

- **purba does not capture stderr.** loguru's default handler line (`2026-11-29 20:40:40.781 +01:00 | DEBUG | test_min:test_min:7 - a`) appears in the report.
- **purba counts are confusing.** `5 cases: 5 blocked; 5 project errors` counts each refusal twice. With the copy present, a 40-test suite reports `20 cases`.
- **A wrong purba error.** `purba '@.purba/failed.q & !tests'` says `... names no test; the query reaches 0 of 1 test files`, but the id does name a test and there are two test files.
- **purba's parse error for a quoted path with a space** is `column 30: expected &, | or the end of the query`. It does not mention the space.
- **The purba NOTES.md is stale, and identical in Q, R and T.** It says `RERUN.md` claims `@<file>` "does not combine" with other terms. The shipped `RERUN.md:22` says it does combine, and it worked. Its points 3 and 4 are already covered by `RERUN.md:24` and `TESTS.md:13`.
- **oxitest `-vv` (the command in RUN.md) prints only dots.** A failure in a parametrized case is headed `message_field - test_format`, with no file path in the heading.
- **The time taken for criterion 3 per version:**
  - pytest: 2 edits, passed on the first run.
  - oxitest: 2 edits and 1 fix after the strict abort.
  - purba: 2 new 5-line functions, which passed on the first run.

I did not verify S's claim that an exception in fixture teardown is only a printed notice. I did not read any framework source, because it lies outside my folder, so the implementation scores are judged from each runner's API and observed behaviour.
