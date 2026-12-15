# Rater 1

Key: sketch = Q, where = M, way out = W, both = K, oxitest = T.

All six versions were run at baseline (all exit 0) and then on each applicable seed, each seed alone, in copies under `/tmp/claude-1554-68/eval/blind/rater1/_review/runs/<VERSION>_s<N>/`. Each copy holds the runner's output and exit code in `_seed_output.txt`. The script that made the copies is `_review/seed.py`.

Every seed produced a fault in every version, so no cell is "no fault". The four `case` ports (K, M, Q, W) differ only in the wording of the runner's messages. Their test files, `cases.py` and `FORM.md` are byte-identical, and their `run.py` files differ only near lines 1074–1089 and 3343:
- K adds a line number and a fix hint.
- M adds a line number only.
- W adds a fix hint only.
- Q adds neither.

That is why their scores split on seeds 1–4 and 7 and agree on seeds 5 and 6. pytest and oxitest stop at the first collection error, so the whole run is lost. The `case` ports refuse only the bad case and run the other 31.

Rubric used:
- **5:** the output names the fault, the case or test, a line, and the fix (or the fix is the only reading).
- **4:** a line or the fix is missing and must be looked up or inferred.
- **3:** both are missing.
- **2:** only the module is named and the fault is unclear.
- **1:** nothing, or a misleading report.

## 1. Table

| version | s1 | s2 | s3 | s4 | s5 | s6 | s7 |
|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 3 | not scored | 3 | 4 | not scored | not scored | not scored |
| PORT_K | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| PORT_M | 5 | 5 | 4 | 4 | 5 | 5 | 5 |
| PORT_Q | 4 | 4 | 3 | 3 | 5 | 5 | 4 |
| PORT_T (oxitest) | 4 | not scored | 4 | 4 | not scored | not scored | not scored |
| PORT_W | 4 | 4 | 4 | 4 | 5 | 5 | 4 |

## 2. Evidence

### ORIGINAL_pytest (exit 2 on every scored seed; "Interrupted: 1 error during collection", so no test ran)
- **s1 = 3.** There is no counterpart: in `parametrize("path", …)` the value *is* the case. The nearest change replaces `"/1/delete"` with `pytest.param()`. Output: `test_blog.py::test_login_required: in "parametrize" the number of names (1): ['path'] must be equal to the number of values (0): ()`. It names the test and the empty row. It gives no line and does not name the case.
  - Simply deleting the value (run `s11`) gives `31 passed`, exit 0: the case disappears silently.
- **s3 = 3.** There is no per-case key. The nearest change misspells the argname string, `parametrize("pth", …)`, which affects both cases. Output: `In tests/flaskr/test_blog.py::test_exists_required: function uses no argument 'pth'`. It names the test and the bad name. It gives no line and does not list the real argument.
- **s4 = 4.** The extra 4th tuple value gives `number of names (3): ('message', 'format', 'expected') must be equal to the number of values (4): ('b', 'Nope', 'Nope\n', 'DEBUG')`. The test and the row are shown, and the extra value is evident. There is no line.

### PORT_K (exit 1; 31 passed, 1 refused)
- **s1 = 5.** `login_required_delete (line 95) gives no path, an input of test_login_required with no default: give path=… in login_required_delete`
- **s2 = 5.** `format_level_twice (line 45) unpacks its inputs with **: name each input, as case(test_format, message=…, format=…, expected=…, writer=…)`
- **s3 = 5.** Two lines:
  - `(line 125) gives no path …: give path=…`
  - `(line 125) gives pth, which is no input of test_exists_required: did you mean path?`
- **s4 = 5.** `format_no_field (line 43) gives level, which is no input of test_format: test_format takes message, format, expected, writer`
- **s5 = 5.** `[computed-expected] format_message gives expected the value "Message: {}\n".format("a") (line 41), and an expected value is a literal`
- **s6 = 5.** Under the header `test_format (…test_add_option_format.py:34)`: `! refused: test_format has cases, so each case names each input: drop the default of writer, \`= use(writer)\``, then 6 `⊘ … blocked: test_format keeps a default beside its cases`.
- **s7 = 5.** Under `── tests/loguru/test_more.py`: `[case-of-another-module] format_question (line 4) is a case of test_format, a test of the module test_add_option_format: … so move it beside test_format`

### PORT_M (same text as K, minus the hints)
- **s1 = 5.** `login_required_delete (line 95) gives no path, an input of test_login_required with no default`. The fix is the only reading.
- **s2 = 5.** Identical to K, with `(line 45)`.
- **s3 = 4.** `(line 125) gives no path …` plus `(line 125) gives pth, which is no input of test_exists_required`. The tester must pair the two lines to see the typo.
- **s4 = 4.** `format_no_field (line 43) gives level, which is no input of test_format`. There is no input list, so you must open the signature to rule out a typo.
- **s5 = 5, s6 = 5.** Identical to K.
- **s7 = 5.** Identical to K, with `(line 4)`.

### PORT_Q (no line and no hint)
- **s1 = 4.** `login_required_delete gives no path, an input of test_login_required with no default`. There is no line, so you find the case by searching for its name.
- **s2 = 4.** `format_level_twice unpacks its inputs with **: name each input, as case(…)`. There is no line.
- **s3 = 3.** `exists_required_update gives no path …` and `exists_required_update gives pth, which is no input of test_exists_required`. There is neither a line nor a hint.
- **s4 = 3.** `format_no_field gives level, which is no input of test_format`. There is neither a line nor an input list.
- **s5 = 5.** Identical to K. It still prints `(line 41)`, because this message comes from another code path.
- **s6 = 5.** Identical to K.
- **s7 = 4.** `[case-of-another-module] format_question is a case of test_format, … move it beside test_format`. There is no line.

### PORT_W (hints, no line)
- **s1 = 4.** `login_required_delete gives no path, …: give path=… in login_required_delete`
- **s2 = 4.** As Q.
- **s3 = 4.** `exists_required_update gives pth, which is no input of test_exists_required: did you mean path?`
- **s4 = 4.** `… gives level, which is no input of test_format: test_format takes message, format, expected, writer`
- **s5 = 5, s6 = 5.** Identical to K.
- **s7 = 4.** As Q.

### PORT_T (oxitest; exit 3, `collected 0 items`, `1 collection error`; the loguru file does not run either)
- **s1 = 4.** `Route(path=…)` becomes `Route()`. The traceback shows `test_blog.py", line 38` with the source line `delete=Route(),` and `TypeError: Route.__init__() missing 1 required positional argument: 'path'`. It gives the line and the case key. It does not name the test, and `Route` is shared by 3 tests.
- **s3 = 4.** Line 71, `update=Route(pth="/2/update")`, `got an unexpected keyword argument 'pth'`. It gives the line and the case. There is no hint, and Route's fields are not shown.
- **s4 = 4.** Line 51, `no_fields=FormatCase(…, level="DEBUG")`, `got an unexpected keyword argument 'level'`. The test is not named.

## 3. Strong and weak points

**ORIGINAL_pytest.**
- Strong: the error names `file::test`, and it prints the offending row's values (s4).
- Weak:
  - Positional parametrize has no per-case input names, so seeds 1 and 3 have no true counterpart.
  - One collection error stops the whole session: `collected 20 items / 1 error` → `Interrupted`.
  - There are no line numbers and no did-you-mean.
  - A dropped value silently drops the case (s11: `31 passed`, exit 0).

**PORT_K.**
- Strong: every message names the case, the line and the fix. It has a did-you-mean (s3) and an input list (s4). The fault is confined to that one case (31 others pass).
- Weak: s3 prints two lines for one typo. The s6 refusal has no line of its own; it relies on the test header `:34`.

**PORT_M.**
- Strong: it gives the case and line everywhere.
- Weak: there are no fix hints, so in s3 and s4 the tester must pair lines or open the signature.

**PORT_Q.**
- Strong: it gives the case and test names, and the same blast radius as K.
- Weak:
  - There is no line in s1–s4 and s7, and no hints.
  - It is inconsistent: s5 does print `(line 41)`.
  - On s3 and s4 it is the weakest of the four `case` ports.

**PORT_W.**
- Strong: it gives the fix hints: `did you mean path?` and `test_format takes …`.
- Weak: there is no line in s1–s4 and s7.

**PORT_T.**
- Strong: Python's own traceback gives the exact file:line and a caret-marked source line, so the case keyword is visible.
- Weak:
  - One bad case aborts the whole run (`collected 0 items`), across both files.
  - The test is not named.
  - The first frame is runner internals: `oxitest/_bridge/_loader.py, line 184 … exec(code, module.__dict__)`.
  - The "positional argument" wording is wrong for a keyword case.
  - There is no did-you-mean.

## 4. No sum, no ranking, no weighting.

## 5. Bugs and rough edges (not scored)
- **K/M/Q/W, seed 6.** The count line reads `26 passed · 0 refused · 6 blocked · 1 project error`, yet `FORM.md` says the runner *refuses* such a test. The refusal is counted as a project error.
- **K/M/Q/W, seed 7.** The count line says `32 cases: 32 passed … 1 project error`. The stray case is not counted as a case. The exit code is still 1.
- **K/M, seed 3.** One typo yields two refusal lines, a missing `path` and an unknown `pth`.
- **Q/W.** The line number is dropped only on some message paths, so s5 keeps `(line 41)`.
- **PORT_T.** Its baseline stderr carries `scheduling: …` lines. Exit 3 is used for a collection error.
- **ORIGINAL_pytest.** The nearest counterparts for s1 and s3 are artificial. For s3, misspelling the argname hits both cases, not one.

I did not run the type checkers: `uvx` would install a tool, and they are not the runner's output. `FORM.md` claims "a type checker flags a case that leaves an input out". I did not check that. Beyond the runner output, I checked the port notes' claims only as far as confirming that each baseline passes.
