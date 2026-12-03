REVIEW — rater1 (all work under `.../blind/rater1/_review/`)

The original pytest version is still the easiest to read and change. PORT_T (oxitest) is the clearer and more faithful port, and it is the only version that type-checks clean (ty: "All checks passed!", pyright: 0 errors). Its output is weak, though: even at `-vv` it shows only dots and never names a test. PORT_R (purba) is easy to follow test by test, but it is long and repetitive. It also cannot express a known failure together with a skip: both criterion 8 and criterion 9 end in "project error … a test takes one switch", exit 4. Overall: ORIGINAL 4.00 > PORT_T 3.70 > PORT_R 3.20.

1. Scores (5 = best; for the two complexity rows, 5 = simplest)

| Criterion | ORIGINAL_pytest | PORT_R (purba) | PORT_T (oxitest) |
|---|---|---|---|
| 1 Readability | 5 | 3 | 4 |
| 2 Clarity | 3 | 4 | 5 |
| 3 Ease of use | 4 | 3 | 4 |
| 4 Complexity for the tester | 3 | 3 | 2 |
| 5 Complexity of the implementation | 2 | 3 | 2 |
| 6 Minimum working test | 5 | 5 | 4 |
| 7 Fidelity | reference | 4 | 5 |
| 8 Known failure + skip that holds | 4 | 2 | 3 |
| 9 Known failure + skip that does not hold | 4 | 2 | 2 |

Evidence for each row:
- **1 Readability:**
  - ORIGINAL: 87 lines; the six format cases are a 6-row table (L6-16).
  - PORT_R: 245 lines across 20 functions. Each repeats `reset_logger()` and `make_writer()`, and the 8 error tests each repeat a 7-line `error = None / try / except … as caught` block (L117-205).
  - PORT_T: 186 lines with named cases, but a `TYPE_CHECKING` shim for `FormatFunction` (L15-23) and three one-field dataclasses add noise.
- **2 Clarity:**
  - ORIGINAL: the case ids are `e-<lambda>-e` and the tuples have no names, so the intent of a case like `("e", lambda _: "{message}", "e")` is left implicit.
  - PORT_R: names such as `test_format_level_twice` carry the intent, and a failure prints `expected 'Message: A\n' / reading 'Message: a\n'`, but with no file:line.
  - PORT_T: every assert states its intent ("a format function that omits {exception} must not get the traceback appended"). A failure prints the case name `message_field - test_format`, the values, a diff and that message.
- **3 Ease of use** (my edits: add case "g", plus a new `test_extra_field`):
  - ORIGINAL: 1 line plus a 4-line test; passed on the first run. Neither checker found anything new; the 9 errors from conftest stay as noise.
  - PORT_R: the case had to be a whole new 7-line function copied from a neighbour, and the new test was another 7 lines; passed on the first run. pyright went from 39 to 41 errors: each new test adds `Cannot access attribute "read" for class "FunctionType"`, which is noise.
  - PORT_T: 1 line plus a 5-line test. The first run was refused: `test_extra_field  bare-assert  line 187 … aborting (exit 3)`. That line was enough: I added an assert message and the suite passed.
    - Both checkers caught a misspelled dataclass field (`mesage`).
    - Neither caught a test parameter that does not match a case field. That fails at run time with `TypeError: test_mismatch() got an unexpected keyword argument 'message'`, and the location points into `oxitest/_bridge/_runners.py:160`.
  - PORT_R's own errors are good: `[assert-before-expectation] line 18: an assert ran in the act; …`.
- **4 Complexity for the tester:**
  - ORIGINAL: fixture names that the runner matches to parameters, autouse, conftest, `parametrize` written as a string of names plus tuples, `raises(match=regex)`.
  - PORT_R: few names (`purba.skip_if`, the `# purba: known_failure[...]` comment), but a grammar of expectations to learn: expectations come last, a literal on one side, four allowed forms, second-path, one switch per test, and exit codes 0-4. The rules files are 133 lines.
  - PORT_T: frozen-dataclass cases whose keywords must match the parameters, fixtures injected by type, the special file `__fixtures__.py`, `lifetime=`/`autouse`, `TempDir`, `mark.skip(when=, reason=)`, a message required on every assert under strict mode, and the `TYPE_CHECKING` trick.
- **5 Complexity of the implementation:** no runner code is in the folder, so I judged from what the API demands.
  - ORIGINAL: pytest is a large framework (plugins, fixtures, assertion rewriting), but the port needed no workarounds.
  - PORT_R: no fixtures or parametrize, but the runner must analyse test source and trace which helper lines ran ("second-path").
  - PORT_T: a Rust runner with an AST-rewriting loader (`_bridge/_loader.py`), worker scheduling, and `get_type_hints()` at collection, which forced the runtime shim in the test file.
- **6 Minimum working test:** see section 5.
- **7 Fidelity:**
  - PORT_R: same inputs and 22 cases. `pytest.raises` became try/except plus `isinstance` or `str(error) ==`, which is equivalent. It checks LESS in one place: `test_add_option_format.py` resets the logger before each test but never after (L6-11).
  - PORT_T: unchanged except the dropped unused `clear`. It ADDS assert messages. I confirmed the autouse reset works: a probe asserting `logger._core.handlers == {}` passed, and failed once I turned `_reset` into a no-op.
- **8 and 9:** see section 3.

2. Strongest and weakest point per version

- **ORIGINAL_pytest**
  - Strongest: the shortest form. One table row per case, and a fixture gives `writer` in 5 lines.
  - Weakest: conftest's function-attribute `writer` gives 9 ty and 9 pyright errors (`conftest.py:24-28`). The tuple cases carry no names or intent.
- **PORT_R (purba)**
  - Strongest: every test is straight-line, named and self-contained. Its refusal messages name the rule and the line.
  - Weakest: boilerplate. The `writer` helper is copied into two files, giving 24 ty and 39 pyright diagnostics. It cannot mark a known failure on a test that also has a skip.
- **PORT_T (oxitest)**
  - Strongest: named cases, intent messages on asserts, clean type checks, and good failure blocks.
  - Weakest: the normal run output never names a test or a skip reason, even at `-vv`. Under strict mode a bare assert aborts the whole suite.

3. Criteria 8 and 9 again
- C8 ORIGINAL 4: `SKIPPED [1] …: Template Strings not supported`, exit 0; the test did not run, and the xfail is silently ignored.
- C8 PORT_R 2: `project error: skip_if stands beside a known failure on the test; a test takes one switch`, exit 4; the test did not run.
  - The line was enough to see the fix (remove one switch). But keeping the skip means dropping the requested mark.
  - Dropping the skip instead gives `raised: NameError: name 'Template' is not defined`.
- C8 PORT_T 3: `.....................s`, `21 passed · 1 skipped`, exit 0; the test did not run. Neither the test nor the reason is named on screen.
- C9 ORIGINAL 4: `XPASS tests/test_filesink_watch.py::test_file_deleted_before_write_without_delay - loguru #1300`, exit 0. The test ran; non-strict, so the run stays green.
- C9 PORT_R 2: the same project error, exit 4, and a test that would pass did not run.
  - The line was enough to see the fix, but the fix loses the mark.
  - Dropping the skip instead gives a clear `failed: a known failure passed, so remove its mark`.
- C9 PORT_T 2: the test ran and the run failed (exit 1), but the screen shows only `....................Xs` and `1 xpassed · 20 passed · 1 skipped`.
  - No line names the test or the fault, so it cannot be fixed from the output.
  - `--lf` re-ran all 22 items. Only `--json` showed `status: failed` for the filesink test, with no message.

4. Overall ranking
Weights: Readability 15, Clarity 15, Ease of use 15, Fidelity 15 (the original counts as 5), Complexity for the tester 10, C8 10, C9 10, Complexity of the implementation 5, Minimum working test 5.
- ORIGINAL 4.00
- PORT_T 3.70
- PORT_R 3.20

Of the two ports, PORT_T ranks above PORT_R.

5. Minimum working test (saved as `_review/min_{O,R,T}/tests/test_min.py`)
All three files have the same body: `out = []`, `logger.add(out.append, format="{message}")`, `logger.debug("a")`, `assert out == ["a\n"]`.
- ORIGINAL: 6 non-blank lines, 1 import, names `logger` and the `test_` prefix. PASSED, exit 0. Inside the suite, the `writer` fixture makes it 5 lines, but you must know that fixture name.
- PORT_R: 6 non-blank lines, 1 import, the same names. Passed, exit 0.
- PORT_T: 6 non-blank lines, 1 import, the same names, plus the rule that every assert needs a message. Without a message it gets `bare-assert line 8 … aborting (exit 3)`; with one it passes, exit 0.

6. Bugs and rough edges (not scored)
- purba does not capture output: loguru's default stderr handler printed `… DEBUG | test_min:test_min:7 - a` in the middle of the run.
- purba's failure block has no file:line.
- oxitest `--lf` re-ran all 22 items rather than only the failed test. `-vv` adds only `scheduling:` lines.
- oxitest exits 1 on an XPASS without naming the test.
- PORT_T `NOTES.md` cites `run-output.txt`, which does not exist. `__fixtures__.py:26-27` says "see NOTES.md" about `Yields`, but NOTES.md never mentions it.
- Both NOTES files quote a 2-test run, not the full 22-case run.

I did not time the edits, and I did not run the checkers on the criterion 8 and 9 copies. To learn the oxitest xfail form, I called `oxitest --help` and `inspect` on `oxitest.mark`.
