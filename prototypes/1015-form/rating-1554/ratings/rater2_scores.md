# Rater 2

Key: sketch = Q, where = T, way out = M, both = W, oxitest = K.

All six versions catch every seed I could map onto them, but they differ in how much the printed lines tell. The four case-form ports (M, Q, T, W) refuse only the bad case. They name the case and its test, and the rest of the suite still runs (31 passed, exit 1). Their runners differ only in two message templates (`run.py` diff: lines 1074–1089 and 3343): M and W add a hint for the fix, and T and W add the case's line. pytest and oxitest stop the whole run on one bad case. oxitest gives the exact file:line of the bad case but never names the test. pytest names the test but gives no line. No version ran any seed with no fault.

Scale: 5 = the lines say what went wrong, which case, test and module, and what to change. 4 = they say what and which, but the tester must work out the change. 3 = they say what went wrong, but the case or the place takes a search or a guess.

**1. Scores**

| version | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 3 | not scored | 3 | 4 | not scored | not scored | not scored |
| PORT_K (oxitest) | 4 | not scored | 4 | 4 | not scored | not scored | not scored |
| PORT_M | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| PORT_Q | 4 | 5 | 4 | 4 | 5 | 5 | 5 |
| PORT_T | 4 | 5 | 4 | 4 | 5 | 5 | 5 |
| PORT_W | 5 | 5 | 5 | 5 | 5 | 5 | 5 |

**2. Evidence per seed**

Each version ran from a fresh copy of its folder, with its own `TMPDIR`. Before any seed, the unchanged copy passed every time (exit 0).

*ORIGINAL_pytest* (counterparts are the nearest I found; exit 2 each time)
- Seed 1, run as `pytest.param()` in place of `"/1/delete"`: printed `test_blog.py::test_login_required: in "parametrize" the number of names (1): ['path'] must be equal to the number of values (0): ()`. It names the test. The case is found only because it is the empty `()`, and there is no line. The fix is implied.
  - Also ran the plain drop of `"/1/delete"`: no fault. It printed `31 passed`, and the case was gone without a word.
- Seed 3, run as `parametrize("pth", …)`, which misspells the name for both cases: printed `In tests/flaskr/test_blog.py::test_exists_required: function uses no argument 'pth'`. It names the test and the bad name. It does not suggest `path` and gives no line.
- Seed 4, run as a 4th value in the tuple: printed `the number of names (3): ('message', 'format', 'expected') must be equal to the number of values (4): ('b', 'Nope', 'Nope\n', 'DEBUG')`. The values show which case and the extra value. The fix is implied.

*PORT_K* (direct counterparts on the case dataclasses; exit 3 each time)
- Seed 1, `delete=Route()`: printed `test_blog.py", line 38 … delete=Route(), … TypeError: Route.__init__() missing 1 required positional argument: 'path'`. It gives the line, the quoted source with the case id, and the missing input. It does not name the test.
- Seed 3: printed `line 71 … update=Route(pth="/2/update"), … got an unexpected keyword argument 'pth'`. It gives the line and the case. It does not suggest `path`.
- Seed 4: printed `line 51 … no_fields=FormatCase(…, level="DEBUG"), … FormatCase.__init__() got an unexpected keyword argument 'level'`.

*PORT_M* (exit 1 each time; 31 passed and 1 refused, except where stated)
- Seed 1: `login_required_delete gives no path, an input of test_login_required with no default: give path=… in login_required_delete`
- Seed 2: `format_level_twice unpacks its inputs with **: name each input, as case(test_format, message=…, format=…, expected=…, writer=…)`
- Seed 3: two lines. `…gives no path… give path=… in exists_required_update` and `gives pth, which is no input of test_exists_required: did you mean path?`
- Seed 4: `format_no_field gives level, which is no input of test_format: test_format takes message, format, expected, writer`
- Seed 5: `[computed-expected] format_message gives expected the value "Message: {}\n".format("a") (line 41), and an expected value is a literal`. I checked the line: 41 is the exact line of the value.
- Seed 6: `! refused: test_format has cases, so each case names each input: drop the default of writer, `= use(writer)``, then six lines of `⊘ format_message  blocked: test_format keeps a default beside its cases`
- Seed 7: under `── tests/loguru/test_more.py` it printed `[case-of-another-module] format_question is a case of test_format, a test of the module test_add_option_format: … so move it beside test_format`

*PORT_Q*
- Seed 1: `login_required_delete gives no path, an input of test_login_required with no default`. No fix and no line.
- Seed 2: same text as M.
- Seed 3: `…gives no path…` and `exists_required_update gives pth, which is no input of test_exists_required`. You must read the two lines together to see that `pth` should be `path`.
- Seed 4: `format_no_field gives level, which is no input of test_format`. It does not list the inputs.
- Seeds 5, 6 and 7: same text as M.

*PORT_T*
- Seed 1: `login_required_delete (line 95) gives no path, … with no default`. The line is correct, but there is no fix.
- Seed 2: `format_level_twice (line 45) unpacks its inputs with **: …`, plus the same fix as M.
- Seed 3: `exists_required_update (line 125) gives no path…` and `(line 125) gives pth, which is no input…`. There is no hint, and 125 is the first line of the case; the bad key is on 126.
- Seed 4: `format_no_field (line 43) gives level, which is no input of test_format`
- Seed 5: same as M (line 41).
- Seed 6: same as M.
- Seed 7: `format_question (line 4) is a case of test_format…`

*PORT_W*
- Seed 1: `login_required_delete (line 95) gives no path…: give path=… in login_required_delete`
- Seed 2: as T, with the line and the fix.
- Seed 3: `(line 125) … give path=… in exists_required_update` and `(line 125) gives pth…: did you mean path?`
- Seed 4: `format_no_field (line 43) gives level…: test_format takes message, format, expected, writer`
- Seeds 5 and 6: same as M.
- Seed 7: as T, with `(line 4)`.

**3. Strong and weak points**

*ORIGINAL_pytest*
- Strong: the ERROR block is short and easy to see, and it carries the `file::test` id. In seed 4 the printed tuple shows the faulty case by its values.
- Weak: it gives no line and no case index, and it does not suggest a right name (seed 3).
- Weak: one bad case stops the whole run (`Interrupted: 1 error during collection`), so none of the 32 cases ran.
- Weak: the summary line is cut off: `Failed: tests/flaskr/test_blog.py::test_log...`.
- Weak: there is no per-case input name, so seeds 1 and 3 have only rough counterparts, and dropping the value fails silently (seed 1b).

*PORT_K*
- Strong: Python's own traceback gives file:line and quotes the bad case line, including the case id.
- Weak: the error is about the dataclass (`Route.__init__()`), not the test. `Route` is shared by three tests, and the ids `update` and `delete` occur in two tests, so only the line tells them apart.
- Weak: it says "positional argument" for a case written with keywords.
- Weak: runner internals clutter the traceback (`_loader.py, line 184 … exec(code, …)`).
- Weak: the run aborts with `collected 0 items` and exit 3, so the other file's tests do not run either.

*PORT_M*
- Strong: on every seed the lines name the case, the test and the input, and say what to change: "give path=…", "did you mean path?" and the list of valid inputs. Only the bad case is refused.
- Weak: there is no line for a case on seeds 1–4 and 7, only the test's line in its heading.

*PORT_Q*
- Strong: it names the case and the test, and it shares M's full messages on seeds 2 and 5–7.
- Weak: on seeds 1, 3 and 4 it states the fault but not the fix, and it gives no line.

*PORT_T*
- Strong: each case refusal gives a line, and I checked them all: 95, 45, 125, 43 and 4.
- Weak: it has the same missing fix hints as Q. In seed 3 the line points at the start of the case, not at the bad key.

*PORT_W*
- Strong: it gives both the line and the fix hint. Its seed 3 output is the most complete of all six versions.
- Weak: in seed 3 the line points at the start of the case. In seed 6 it gives no line for the bad default, only the test's line, 34, in the heading.

**4.** No sum, ranking or weighting is given.

**5. Bugs and rough edges (not scored)**
- **Counts in the case-form ports.** In seed 6 the runners print `! refused:` but count `0 refused · 6 blocked · 1 project error`. In seed 7 they count `32 cases: 32 passed … 1 project error`: the refused case is neither a case nor a refusal in the count.
- **Missing repeat line.** FORM.md:240 says a refused case prints how to repeat its random values (`--seed N`), but none of the 28 case-form runs printed it. These refusals happen before any case runs, so this may be intended.
- **Four ports, one form.** M, Q, T and W share FORM.md, cases.py, the test files and NOTES.md byte for byte. Only the message templates in `run.py` differ, so seeds 2, 5, 6 and 7 print the same text apart from the line.
- **Long passing lines.** Each passing `✓` line prints a whole HTML page, so a refusal sits among 64 lines of output. The count line still shows it.
- **Wrong path in PORT_K's notes.** NOTES.md says the fixtures are in `tests/__fixtures__.py`. They are in `tests/flaskr/__fixtures__.py` and `tests/loguru/__fixtures__.py`.

**Files** (all under `/tmp/claude-1554-68/eval/blind/rater2/_review/`)
- Script that applied and ran the seeds: `apply.py`
- What each run printed, with its exit code: `out/<VERSION>-seed<N>.txt`
- The changed copies: `runs/<VERSION>/seed<N>/`

I did not run the type checkers. For seeds 1, 3 and 4 I scored pytest on the nearest counterparts I found, and different choices could change those three scores.
