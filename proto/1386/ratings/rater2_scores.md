# Rater 2

KEY: PORT_R = oxitest, PORT_T = purba. The report below is the rater's final answer, word for word.

All three versions run green on the given commands: pytest and oxitest report 21 passed and 1 skipped, and purba reports 22 cases with 21 passed and 1 skipped. PORT_R (oxitest) is the most faithful port and the only one that passes both type checkers (ty and pyright both report 0 errors). Its costs are its concepts: a frozen dataclass per parametrize case, injection by type, a `TYPE_CHECKING` workaround, and strict mode, which stops the whole run when one assert has no message. PORT_T (purba) is plain Python with one decorator. It writes out the 20 parametrized items as 20 separate test functions, and the type-checker noise rises (ty finds 24, pyright 39 errors, against 9 and 9 in the original). It also refuses the forms that criteria 8 and 9 ask for. It catches a non-bool skip condition on every machine, where pytest crashes only when CI is set.

Everything below was run in copies under `_review/`.

**1. Scores (5 = best; on both complexity rows, 5 = simplest)**

| Criterion | ORIGINAL pytest | PORT_R oxitest | PORT_T purba |
|---|---|---|---|
| 1 Readability | 4 | 3 | 4 |
| 2 Clarity | 4 | 5 | 4 |
| 3 Ease of use | 5 | 4 | 3 |
| 4 Complexity for the tester | 3 | 2 | 4 |
| 5 Complexity of the implementation | 2 | 2 | 4 |
| 6 Minimum working test | 5 | 4 | 4 |
| 7 Fidelity | ref | 5 | 4 |
| 8 Reason from a name | 5 | 5 | 2 |
| 9 The skip twice | 5 | 5 | 3 |
| 10 Condition that is no bool | 2 | 4 | 5 |

**2. Per version**

**ORIGINAL (pytest)**
- Strongest: it is compact, 111 non-blank lines. Adding case g was one tuple line (line 15), and my new test was 4 lines; both passed first time.
- The failure output shows the parameter values and a diff (`assert 'g!\n' == 'g?\n'`).
- Weakest: the fixtures are invisible. `writer` and the autouse reset come from `conftest.py` by parameter name, and test ids read `test_invalid_format[format2]`.
- Trap: a str skip condition is `eval`'d. With `CI=true` the run printed `Error evaluating 'skipif' condition / true / NameError: name 'true' is not defined`.

**PORT_R (oxitest)**
- Strongest: every case has a name and every assert has a message. A failure prints `exclamation - test_format`, a caret diff, and `format '{message}!' should render 'g' as 'g?\n'`.
- Checkers: ty and pyright both report 0 errors. The two ignores it needs are at `tests/__fixtures__.py:22` and `tests/test_add_option_format.py:137`.
- Weakest: it is heavy. One dataclass per parametrize, a `TYPE_CHECKING` shim (lines 15-23) because oxitest calls `get_type_hints` at collection time, and `tmp: TempDir` injected by type.
- With `-vv` the output is only `.....s`: no test names, and the skip reason appears only in `--json PATH`.

**PORT_T (purba)**
- Strongest: there are no framework concepts in a test. Each one is plain Python with literal inputs and expected values.
- Its refusals name a rule and a fix, e.g. `[assert-before-expectation] line 12 … check this state in a test of its own`.
- Weakest: repetition. 258 non-blank lines, 9 copies of `error = None / try / except`, and `reset_logger()` called 20 times.
- It cannot express a table: my loop over cases was refused.
- Type noise: the untyped `make_writer` is copied into the files, so ty finds 24 and pyright 39 errors (9 and 9 in the original).

**3. Criteria 8, 9 and 10 again**

**Criterion 8, reason from a name**
- ORIGINAL 5: `reason=REASON` worked; `test_file_deleted…` PASSED, exit 0.
- PORT_R 5: `reason=REASON` worked; the JSON shows the test `passed`, exit 0.
- PORT_T 2: `project error: the reason of skip_if is no string literal with text, such as "needs a POSIX pipe"`, and the test did not run (exit 4). The line was enough to fix it, but the only fix is to drop `REASON`. The form the criterion asks for is impossible here.

**Criterion 9, the skip twice**
- ORIGINAL 5: two stacked `skipif`; the test ran and passed.
- PORT_R 5: two stacked `oxi.mark.skip`; the test ran and passed.
- PORT_T 3: `project error: skip_if stands twice on the test; join the conditions with or, under one reason`, and the test did not run (exit 4). The line was enough: the joined skip passes. But the two reasons merge into one.

**Criterion 10, a condition that is no bool**
- ORIGINAL 2: without CI the test ran and failed on the removed 3.14 guard (`NameError: Template`, exit 1). With `CI=true` the run crashed on the `eval` of `"true"` (exit 1). The line does not say that pytest evaluates a str condition. Both checkers flag `str | None`, and `bool(...)` fixes it.
- PORT_R 4: without CI the test ran (`NameError`, exit 1). With `CI=true` it was skipped with `not on CI` (exit 0). The value is used as a truthy value, so it works, but nothing warns about it: the checkers are silent.
- PORT_T 5: both runs gave `project error: TypeError: the condition of skip_if is a NoneType, not a bool` (then `a str`), and the file was blocked (exit 4). That is the same result with and without CI, so the fault shows on any machine before CI. The line was enough: after `bool(...)` it behaves like the other two.

**4. Overall ranking**

Weights: Fidelity ×2, Clarity ×1.5, Ease of use ×1.5, implementation complexity ×0.5, all other criteria ×1.
- PORT_R 3.80
- ORIGINAL 3.67 (without Fidelity)
- PORT_T 3.40

On the 9 criteria all three share: ORIGINAL 3.67, PORT_R 3.57, PORT_T 3.29. Between the ports, PORT_R is ahead of PORT_T.

**5. Minimum working test** (files are `_review/min_*/tests/test_min.py`; all pass)

| Version | Non-blank lines | Imports | Names to know |
|---|---|---|---|
| ORIGINAL | 5 | 1 (`logger`) | `test_` prefix, the `writer` fixture injected by name, the autouse reset |
| PORT_R | 6 | 1 | `test_` prefix, a message on every assert |
| PORT_T | 6 | 1 | `test_` prefix, a literal on one side of the assert |

- PORT_R: my first try failed with `bare-assert line 8`, and the whole run aborted (exit 3).
- PORT_T: there is no reset, so loguru's default stderr line leaked to the screen.

**6. Ease of use, measured**
- ORIGINAL: case g took 1 line, the new test 4 lines. The checkers found nothing new.
- PORT_R: case g took 1 kwarg line. My new test without an assert message aborted the whole run: `bare-assert line 78`, exit 3, 0 tests run. The line was clear, and the fix took one edit. The checkers stayed at 0 errors, so they remain a useful signal.
- PORT_T: case g and the new test took 6 lines each, and both passed first time. Pyright went from 39 to 41 errors, all noise from the untyped helper.

**7. Fidelity details**
- PORT_R checks more: it adds assert messages. It checks differently only in a few names:
  - the parameter `format` became `fmt`;
  - the `writer` function became a `Writer` class;
  - `clear` was dropped;
  - `1/0` became `_ = 1/0`.
- PORT_T checks less in one place: in `test_add_option_format.py` it resets the logger before each test but not after (the original's autouse teardown is gone). It checks differently in three ways:
  - `pytest.raises(match=^…$)` became `str(error) == "…"` (slightly stricter);
  - the `.* most likely a mistake` match became a substring check (equivalent);
  - the 6+3+5+2 parametrized items became 16 separate tests.

**8. Rough edges (not scored)**
- oxitest: `collected 22 items from 10 functions` when 11 test functions exist (24 from 11 when 12 exist), so the skipped one seems not to be counted.
- oxitest shows the NameError as `ERROR` and `1 error` on screen, but as `failed` in the JSON. Its paths are absolute and long.
- oxitest: `--json` needs a PATH; the port's notes read as if it prints to the screen.
- purba does not capture stderr.
- purba: a non-bool skip condition blocks every test in the file, not only the skipped one.
- Both ports' `NOTES.md` give their run as 2 tests (`1 passed, 1 skipped`), but their `OUTPUT.txt` shows 22. The notes look stale.
- Not checked: framework source. No runner code is in the folder, so criterion 5 is judged from each API and the workarounds the ports needed. I did not verify PORT_R's documentation claims about `reason=""` or about `query -v`.
