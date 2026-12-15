# Rater 3

Key: sketch = K, where = T, way out = W, both = Q, oxitest = M.

Rater 3 report: what each version's printed lines tell a tester when a case is written wrong

Every seed I ran produced a fault in every version, so no cell is "no fault". The four ports in a form with `case` (K, T, W, Q) refuse each seed with a line that names the case and the fault, and they still run the other 31 cases (exit 1). Their tests, FORM.md and cases.py are the same byte for byte. Their run.py files differ only in the fault lines: T adds "(line N)", W adds a fix hint, and Q adds both (K run.py:1074, 1078, 1087, 3341). Only the hint changes a score: on seed 3 (misspelt key) and seed 4 (extra key), K and T name the fault but leave the fix for the tester to work out. pytest and oxitest stop the whole run at collection. pytest names the test but not the case. oxitest prints a raw Python traceback that points at the exact source line but does not name the test.

Scale: 5 = the line names the fault, the case (or test or module), and a fix with no choice left. 4 = the tester must work out one of these, or join two lines to get it. Lower scores were not needed.

1. Table

| version | s1 | s2 | s3 | s4 | s5 | s6 | s7 |
|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | not scored | 4 | 4 | not scored | not scored | not scored |
| PORT_M (oxitest) | 4 | not scored | 4 | 4 | not scored | not scored | not scored |
| PORT_K | 5 | 5 | 4 | 4 | 5 | 5 | 5 |
| PORT_T | 5 | 5 | 4 | 4 | 5 | 5 | 5 |
| PORT_W | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| PORT_Q | 5 | 5 | 5 | 5 | 5 | 5 | 5 |

2. Evidence

**ORIGINAL_pytest** (exit 2 on all three seeds, "Interrupted: 1 error during collection", no test ran)
- s1 (nearest thing: `pytest.param()` in place of "/1/delete", because a parametrize with one name has no key per case): `tests/flaskr/test_blog.py::test_login_required: in "parametrize" the number of names (1): ['path'] must be equal to the number of values (0): ()`. It names the file, the test and the fault. The case is shown only by its empty values, with no index and no line. **4**
- s3 (nearest thing: the argname `"pth"` in the decorator, which hits both cases): `In tests/flaskr/test_blog.py::test_exists_required: function uses no argument 'pth'`. It names the file, the test and the bad name. The right name, `path`, must be read from the signature. **4**
- s4 (nearest thing: a 4th value, `"DEBUG"`, in the `("b", …)` tuple): `test_format: in "parametrize" the number of names (3): ('message', 'format', 'expected') must be equal to the number of values (4): ('b', 'Nope', 'Nope\n', 'DEBUG')`. It names the test and shows both lists, so the case is found by its values. The values are positional, so it cannot say which one is extra. **4**

**PORT_M (oxitest)** (exit 3 on all three seeds, "collected 0 items", a traceback)
- s1 (`delete=Route()`): `test_blog.py", line 38 … delete=Route(), … TypeError: Route.__init__() missing 1 required positional argument: 'path'`. It gives the exact line, the case id inside the quoted source, and the missing field. It does not name the test. It calls a field written by keyword "positional". The first frame is oxitest's own `_loader.py:184`. **4**
- s3 (`update=Route(pth=…)`): `line 71 … update=Route(pth="/2/update") … got an unexpected keyword argument 'pth'`. It gives the exact line and the bad key. It does not point to `path`, and it does not name the test. **4**
- s4 (`FormatCase(…, level="DEBUG")`): `line 51 … no_fields=FormatCase(…, level="DEBUG") … got an unexpected keyword argument 'level'`. It gives the line and the case id. Whether to drop the key or add a field is left open. **4**

**PORT_K** (exit 1 on every seed; the other cases ran)
- s1: `! login_required_delete refused` / `login_required_delete gives no path, an input of test_login_required with no default`. This tells the fault, the case and the fix. **5**
- s2: `format_level_twice unpacks its inputs with **: name each input, as case(test_format, message=…, format=…, expected=…, writer=…)`. The fix is written out. **5**
- s3: two separate lines, `exists_required_update gives no path, …` and `exists_required_update gives pth, which is no input of test_exists_required`. The tester must join them to see "rename pth". **4**
- s4: `format_no_field gives level, which is no input of test_format`. It does not list the inputs, so the tester must decide whether to drop or rename the key. **4**
- s5: `[computed-expected] format_message gives expected the value "Message: {}\n".format("a") (line 41), and an expected value is a literal`. It gives the case, the line, the bad text and the rule. **5**
- s6: under ` test_format  (tests/loguru/test_add_option_format.py:34)`: `! refused: test_format has cases, so each case names each input: drop the default of writer, \`= use(writer)\``. Six lines `⊘ format_… blocked: test_format keeps a default beside its cases` follow. **5**
- s7: under `── tests/loguru/test_more.py`: `! [case-of-another-module] format_question is a case of test_format, a test of the module test_add_option_format: … so move it beside test_format`. **5**

**PORT_T**: the lines are the same as K's, plus a line number: s1 `(line 95)`, s2 `(line 45)`, s3 `(line 125)` on both lines, s4 `(line 43)`, s7 `(line 4)`. s5 and s6 are the same as K. The line number saves a search, but it does not supply the fix on s3 and s4, so the scores equal K's.

**PORT_W**: the lines are the same as K's, plus a hint:
- s1: `…: give path=… in login_required_delete` **5**
- s3: `…gives pth, which is no input of test_exists_required: did you mean path?` **5**
- s4: `…: test_format takes message, format, expected, writer`. The list shows that `level` is not a typo of any input and that the case already gives all four, so the key must go. **5**
- s2, s5, s6 and s7 are the same as K. **5**

**PORT_Q**: both additions. Examples: `exists_required_update (line 125) gives pth, which is no input of test_exists_required: did you mean path?` and `format_no_field (line 43) gives level, …: test_format takes message, format, expected, writer`. s2 shows `(line 45)` and s7 shows `(line 4)`. s5 and s6 are the same as K. All seeds **5**.

3. Strong and weak points

- **ORIGINAL_pytest.** Strong: one plain line with file::test, and on s4 it shows both the names and the values. Weak: a parametrize case has no name or line, so the case is found only by its values. One bad case stops the whole run: "collected 20 items / 1 error", none ran. The short summary cuts the line off: `Failed: tests/flaskr/test_blog.py::test_log...`.
- **PORT_M (oxitest).** Strong: the exact file:line, with the faulty source line quoted. Weak: it is a raw traceback that starts in oxitest internals, and it never names the test. The message is Python's dataclass wording ("positional argument"). One bad file gives "collected 0 items" for the whole run: on s1 the 20 loguru items, which had no fault, did not run either.
- **PORT_K.** Strong: every seed is refused by case name, under a module header and a test header with file:line, and the other cases still run. s2, s5, s6 and s7 print an explicit fix. Weak: the misspelt key on s3 comes out as two unlinked faults. s4 gives no list of inputs. Neither line has a line number.
- **PORT_T.** Strong: the same as K, plus a line number on every case-level fault. Weak: the same missing hints as K on s3 and s4. On s3 the line given is 125, where the case starts, while the bad key sits on line 126.
- **PORT_W.** Strong: "did you mean path?" on s3, the list of inputs on s4, and an explicit "give path=…" on s1. Weak: no line numbers. On s3 it still prints the "gives no path" line beside the hint, so one typo makes two faults.
- **PORT_Q.** Strong: both a line number and a hint on s1, s3 and s4. Weak: the same double report on s3. s6 has no line number, but the test header gives file:line 34.

4. No sum, ranking or weighting is given.

5. Bugs and rough edges (not scored)

- FORM.md, identical in all four form ports, says "a misspelled or missing input (with a hint)". K and T print no hint on s3 or s4, so they break their own rules sheet.
- On s6 the line says "! refused", but the count line says `0 refused · 6 blocked · 1 project error`. FORM.md uses ⊘ blocked for stages, and calls a refusal "the test's fault". So three words describe one fault.
- On s7 the count line says `32 cases: 32 passed … · 1 project error`, and the run exits 1. The stray case is not counted as a case, and it never runs.
- The tags `[computed-expected]` (s5) and `[case-of-another-module]` (s7) are not in FORM.md's table, which says "Seven checks put a name in brackets".
- On s2 the line points to the `case(…)` line (45). It does not point to the dict on line 44, which holds the values to move.
- Even on a clean run, the form runner prints the whole HTML page for each passing `in` check. NOTES.md says this too.
- pytest (exit 2) and oxitest (exit 3) stop the whole run. The form runners exit 1 and run the rest.

The raw output and exit code of each run are in `/tmp/claude-1554-68/eval/blind/rater3/_review/out_<VERSION>_s<N>.txt`. The seeded test files are in `_review/seeds/s1` to `s7`, and the run copies are in `_review/runs/`. All six versions passed unchanged (32 of 32, exit 0) before the seeds.

Not checked: I did not run the type checkers, because the criterion covers only what the runner prints. I did not run pytest or oxitest on seeds 2 and 5 to 7, since those are not scored. Risk: the pytest seed 1 and seed 3 counterparts are my own nearest choices, because pytest has no per-case key; seed 3 there hits both cases of the test, not one.
