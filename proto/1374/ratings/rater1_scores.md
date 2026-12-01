# Rater 1

PORT_R = oxitest, PORT_T = purba; wording K = `PURBA_WORDS=1`, wording M = `PURBA_WORDS=2` ([`KEY.txt`](KEY.txt)). The rater's report, word for word:

Rater 1 report. I ran every claim below. My scratch copies are under `<eval>/blind/rater1/_review/` (`*.c3` adds a case and a new test, `*.c3b` holds deliberate mistakes, `*.min` holds the minimum test, `*.c8*` the duplicated test, `*.c9*` the file-wide form, `*.mut` the raise mutants).

Summary: PORT_T's runner (purba) is the only one that notices a duplicated test or a redundant file-wide rule. Its wording M explains both faults exactly, while wording K says "for no test" for both, which is wrong both times. PORT_R (oxitest) is the most faithful and type-clean port with the best failure messages. But it ignored both the duplicated test and the file-wide mark it does not support, and exited 0 each time. The pytest original stays the most compact form to read and change.

1. SCORES (5 = best; for both complexity rows 5 = simplest)

| Criterion | ORIGINAL | PORT_R | PORT_T (K) | PORT_T (M) |
|---|---|---|---|---|
| 1 Readability | 4 | 4 | 3 | 3 |
| 2 Clarity | 4 | 5 | 3 | 3 |
| 3 Ease of use | 4 | 4 | 3 | 3 |
| 4 Tester complexity | 3 | 2 | 3 | 3 |
| 5 Impl complexity | 2 | 1 | 3 | 3 |
| 6 Min test | 5 | 4 | 5 | 5 |
| 7 Fidelity | ref | 5 | 4 | 4 |
| 8 Test defined twice | 1 | 1 | 4 | 5 |
| 9 File-wide form | 5 | 1 | 2 | 5 |

2. PER VERSION

ORIGINAL (pytest)
- Strongest: it is compact. The loguru file has 67 non-blank lines, and adding case "g" took one tuple line.
- Weakest: the type checkers catch nothing useful. A wrong-typed case `(7, "{message}!", "7!\n")` drew no diagnostic, because the 9 ty and 11 pyright errors already in conftest.py drown everything.
- Its failure output is good: `assert 'INFO|x\n' == 'INFO|y\n'` with a character diff.
- A duplicated test passes silently (exit 0).

PORT_R (oxitest)
- Strongest: clarity and type safety. Cases have names (`level_twice=FormatCase(...)`), and every assert carries a message.
- ty reports "All checks passed". When I put `message=7` in a case, ty flagged it at 66:27 and pyright flagged it too.
- Its failure box shows the assert line, `- left: 'INFO|x\n' + right: 'INFO|y\n'` with a caret, and the message.
- Weakest: it ignores what it does not support. `pytestmark = oxi.mark.smoke` and `oxitestmark = ...` both drew no error. `-E 'mark(smoke)'` then printed "no tests ran" and exited 0.
- strict="abort" stops the whole run (0 of 23 tests ran) for one bare assert, and prints only `bare-assert line 78`.
- The loguru file is 142 non-blank lines and needs a `TYPE_CHECKING`/`else` stand-in (lines 15-23).

PORT_T (purba)
- Strongest: it refuses a duplicated test (exit 4, neither copy runs). Its error messages say what to fix: `the parameter writer has no default, and purba cannot see which fixture builds it`.
- Weakest: the port is 188 non-blank lines of copy-paste. There are 20 `reset_logger()` calls, and the cases are named `test_format_a`..`_f`.
- The raise checks are weak. With no raise, the run prints `raised: UnboundLocalError: cannot access local variable 'error'`. With a wrong regex it prints only `expected is not None / reading None`, and never shows the message text.
- pyright reports 37 errors, so new mistakes get lost.

3. CRITERIA 8 AND 9, ONE LINE EACH

Criterion 8 (test defined twice):
- ORIGINAL, 1: "21 passed", exit 0, and only the second copy ran (I proved it by making only copy 2 fail: the failure is at line 57). There is no word about the duplicate.
- PORT_R, 1: "21 passed", exit 0, and only the second copy ran (a probe failed at :61). The count line still reads "from 9 functions", with no hint.
- PORT_T K, 4: it printed `[name-bound-again] line 34 binds test_YMD_could_be_day again … the tag "smoke" stands twice`. Renaming line 34 alone fixed it (22 passed, exit 0). The second line, `line 33 suppresses assert-before-expectation for no test`, is false, because line 33 sits above a def.
- PORT_T M, 5: it printed the same first line, then `line 33 suppresses assert-before-expectation, which line 5 already suppresses for test_YMD_could_be_day`. Both lines are accurate, and the rename alone fixed it.

Criterion 9 (file-wide form):
- ORIGINAL, 5: the test breaks no rule, so I used its mark. `pytestmark = pytest.mark.smoke` gave 21 passed, exit 0, and `-m smoke` gave "1 passed, 20 deselected".
- PORT_R, 1: the test breaks no rule here either, so I used its mark. oxitest has no file-wide form, and it does not say so. A module mark is silently dropped, exit 0, and only a probe without the test's own mark showed "no tests ran".
- PORT_T K, 2: it printed `line 1 suppresses assert-before-expectation for no test`, exit 4. That is misleading. The only fix the line suggests is deleting line 1, which undoes the file-wide form (that did turn the run green).
- PORT_T M, 5: it printed `line 1 suppresses assert-before-expectation, which each test of the module suppresses itself`, exit 4. The line is exact: deleting the test's own suppression gave 21 passed, exit 0.

4. RANKING

Weights:

| Criterion | Weight |
|---|---|
| Clarity | 15% |
| Ease of use | 15% |
| Fidelity | 15% |
| Readability | 10% |
| Tester complexity | 10% |
| Criterion 8 | 12.5% |
| Criterion 9 | 12.5% |
| Impl complexity | 5% |
| Min test | 5% |

To compare the original with the ports, I left fidelity out and rescaled the remaining weights:

| Version | Score without fidelity | Score with fidelity |
|---|---|---|
| PORT_T (M) | 3.71 | 3.75 |
| ORIGINAL | 3.53 | — |
| PORT_T (K) | 3.12 | 3.25 |
| PORT_R | 2.88 | 3.20 |

The overall order is PORT_T with wording M, then ORIGINAL, then PORT_T with wording K, then PORT_R. The 25% I put on criteria 8 and 9 decides the order. If those two weigh nothing, PORT_R and ORIGINAL rank above PORT_T.

5. MINIMUM WORKING TEST

Every version passes with this body:

```python
def test_min():
    out = []
    logger.add(out.append, format="{message}")
    logger.debug("a")
    assert out == ["a\n"]
```

- ORIGINAL: 6 non-blank lines, 1 import (`from loguru import logger`). Names to know: the `test_` prefix. It passed (exit 0).
- PORT_R: 6 lines, 1 import, but strict mode refused the bare assert (`bare-assert line 8`, exit 3). It passed once I added `, "the sink gets the message and a newline"`. Names to know: the `test_` prefix and the rule that every assert carries a message.
- PORT_T: 6 lines, 1 import. It passed as written ("1 case: 1 passed"). Names to know: the `test_` prefix and the rule that the final assert is one comparison against a literal.
- ty is clean on all three files.

6. BUGS AND ROUGH EDGES (not scored)

- PORT_R/NOTES.md:3 says "ty and pyright are clean". pyright reports 2 errors at test_internals.py:12 and :32, which come from the original, and PORT_R's own CHECKERS.txt shows them too.
- In oxitest, a query that selects nothing (`-E 'mark(smoke)'` with nothing marked, or `mark(nosuch)`) prints "no tests ran" and exits 0.
- In oxitest, a typo in a case field (`expectd=`) gives a raw collection traceback. The traceback is clear, but it comes with exit 3 and 0 tests run.
- purba prints the same text, "for no test", for two different faults (criteria 8 and 9). It is false in both.
- purba fires `name-bound-again` on a duplicated test. PORT_T's notes say that check has no definition in rules/, and SUPPRESSIONS.md lists it as one a tester can suppress.
- purba's rules give no form for checking a raise. PORT_T's try/except idiom draws 8 "possibly unbound" errors and 3 FunctionType errors from pyright.
- PORT_T removed the logger reset that ran after each test (teardown); now it only resets before each test, so the last test leaves handlers behind.

I did not verify PORT_R's claim that an exception in reset_logger's teardown is only a printed notice. I judged implementation complexity from the API and the rules only, because no framework source is in the folder. ruff (F811) was not available to see whether a linter catches the duplicated test.
