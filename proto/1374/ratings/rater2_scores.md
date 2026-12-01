# Rater 2

PORT_R = purba, PORT_T = oxitest; wording K = `PURBA_WORDS=2`, wording M = `PURBA_WORDS=1` ([`KEY.txt`](KEY.txt)). The rater's report, word for word:

I ran every version and every probe. All copies and scratch files are in `<eval>/blind/rater2/_review/`. ORIGINAL_pytest scores best overall: it is compact, it fails clearly, and it supports a file-wide mark. PORT_T (oxitest) gives the clearest tests and a clean type-check run. But it silently drops a duplicate test, and it silently ignores `pytestmark`. PORT_R (purba) is the only version that catches a duplicate test, and its K wording names the fix exactly. But the port is long and repetitive, and its hand-written raise checks report a missing raise as an `UnboundLocalError`.

## 1. Score table (5 = best; for both complexity rows, 5 = simplest)

| Criterion | ORIGINAL | PORT_R | PORT_T |
|---|---|---|---|
| 1 Readability | 4 | 3 | 4 |
| 2 Clarity | 4 | 3 | 5 |
| 3 Ease of use | 4 | 3 | 4 |
| 4 Complexity for the tester | 3 | 3 | 2 |
| 5 Complexity of the implementation | 3 | 3 | 2 |
| 6 Minimum working test | 5 | 5 | 4 |
| 7 Fidelity | (reference) | 3 | 4 |
| 8 A test defined twice | 1 | K 5 / M 3 | 1 |
| 9 A file-wide form | 5 | K 4 / M 3 | 1 |

## 2. Per version

**ORIGINAL_pytest**
- Strongest: the most compact form. The loguru tests take 87 lines plus a 30-line conftest. A failing case prints `assert 'g!\n' == 'g?\n'` with a `- g? / + g!` diff, and `DID NOT RAISE TypeError` when no raise happens.
- Weakest: the fixture `writer` appears out of nowhere through conftest. A pasted duplicate test is lost silently.
- Type checkers: pyright gives 11 errors and ty gives 9 diagnostics in the base. So a new test gets no type checking that helps.

**PORT_R (purba)**
- Strongest: it refuses a duplicate test with an exact line: `[name-bound-again] line 34 binds test_YMD_could_be_day again`.
- Weakest: the file is 245 lines, with 20 near-identical tests that each start with `reset_logger(); writer = make_writer()`.
- The raise checks are hand-written as try/except. When the expected raise does not happen, the run prints `raised: UnboundLocalError: cannot access local variable 'error'` and exits 4. It does not report "failed" with exit 1.
- pyright gives 37 errors in the base. Each new test that uses `make_writer` adds one more (37 → 39 after my two additions).

**PORT_T (oxitest)**
- Strongest: the cases have names (`function_reads_record=FormatCase(...)`), and the fields are typed. ty pinpoints a typo in a field: `Argument 'expectd' does not match any known parameter` at line 65.
- A failure prints the case name, the values, a caret under the difference, and the assert message.
- ty is clean, and pyright shows only the 2 dateutil stub errors.
- Weakest: the number of concepts. There is a frozen dataclass for each parametrize, a special `__fixtures__.py`, and an `if TYPE_CHECKING:/else` stand-in (lines 15-23) that works around `get_type_hints`. Strict mode also stops the whole run on one bare assert.

## 3. Criteria 8 and 9, one line each

**Criterion 8 (a test defined twice)**
- ORIGINAL, 1: `21 passed`, exit 0, with no message. I broke the first copy and the run still gave 21 passed, so the second copy ran and the first was lost silently.
- PORT_T, 1: `21 passed`, exit 0, with no message. The same breaking probe showed that the second copy ran.
- PORT_R wording K, 5: no copy ran (`1 blocked; 2 project errors`, exit 4). The two lines were the name-bound-again line and `line 33 suppresses assert-before-expectation, which line 5 already suppresses for test_YMD_could_be_day`. Renaming the copy fixed both, and the run gave `22 passed`, exit 0. The line was enough.
- PORT_R wording M, 3: the name-bound-again line is the same, but the second line says `line 33 suppresses assert-before-expectation for no test`. That is false: line 33 stands right above a `def`. I followed it literally, renamed the copy and deleted line 33. The next run gave a new project error, `[assert-before-expectation] line 37`, at exit 4. So the line misled me and cost one more round.

**Criterion 9 (a file-wide form)**
- ORIGINAL, 5: `pytestmark = pytest.mark.smoke` works. The run gave 21 passed, exit 0, and `-m smoke` selects the test.
- PORT_T, 1: oxitest has no form for this. Neither `dir(oxitest)` nor the `oxi.mark` docstring shows one. `pytestmark = oxi.mark.smoke` is ignored silently: 21 passed, exit 0. With the test's own mark removed, `-E 'mark(smoke)'` printed `collected 0 items … no tests ran`, exit 0. Nothing tells you.
- PORT_R wording K, 4: the run printed `line 1 suppresses assert-before-expectation, which each test of the module suppresses itself` and exited 4, although 21 tests passed. Deleting line 1 gave exit 0. The line was enough. The rule is strict, though: a redundant suppression makes the run fail.
- PORT_R wording M, 3: the run printed `line 1 suppresses assert-before-expectation for no test`, exit 4. The line does not say why. Deleting line 1 still fixed it, so the line was enough to act on but not to understand the fault.

## 4. Ranking

Weights: readability 10, clarity 15, ease 15, tester complexity 10, implementation complexity 5, minimum test 5, fidelity 15, criterion 8 12.5, criterion 9 12.5. ORIGINAL takes 5 on fidelity because it is the reference. PORT_R is scored with wording K, which `RUN.md` uses by default.

| Rank | Version | Weighted score |
|---|---|---|
| 1 | ORIGINAL | 3.80 |
| 2 | PORT_R (K) | 3.48 |
| 3 (tie) | PORT_T | 3.10 |
| 3 (tie) | PORT_R (M) | 3.10 |

Without the fidelity row, the scores are ORIGINAL 3.59, PORT_R (K) 3.56 and PORT_T 2.94.

## 5. Minimum working test

All three versions take the same 6 non-blank lines and one import, `from loguru import logger`. The body is `out=[]; logger.add(out.append, format="{message}"); logger.debug("a"); assert "".join(out) == "a\n"`.

| Version | Result | Names to know | Extra |
|---|---|---|---|
| ORIGINAL | passed | `logger`, the `test_` prefix | none |
| PORT_R | passed | the same two | Must know that the last assert compares against a literal. purba does not capture stderr, so loguru's DEBUG line printed into the run output. |
| PORT_T | passed | the same two | The project's strict mode requires an assert message. Without it the run printed `bare-assert line 8` and exited 3. |

## Criterion 3: adding a case and a new test

| Version | Edits | Retries | First failure |
|---|---|---|---|
| ORIGINAL | 1 line for the case plus a 5-line test | 0 | — |
| PORT_R | 2 new functions, 14 lines | 0 | — |
| PORT_T | 1 line plus 6 lines | 1 | `strict violations … bare-assert line 188` stopped the whole run |

A wrongly shaped tuple in pytest gives a clear collection error ("number of names (3) must be equal to the number of values (2)").

## Criterion 7: fidelity

- **PORT_R** loses the teardown reset. Its raise checks report a missing raise as "raised", not "failed". The `isinstance` check after `except` is always true. The last assert of the dateutil test became `is True`, which is slightly stricter. The `match=` check through `re.search` keeps pytest's meaning.
- **PORT_T** keeps the same checks, values and `match=` meaning, and adds assert messages. One difference I verified: an exception in the fixture teardown printed 21 notices and still exited 0.

## Criterion 5: implementation complexity

Neither runner's code is in the folder, so I judged it from each API:
- purba needs a static analyser of the test text, tracing of the lines a helper runs (for second-path), and bookkeeping for the suppressions. It has no fixtures, no parametrize and no capture.
- oxitest needs everything pytest has, plus strict checks, typed case introspection and scheduling.
- The PORT_T port had to work around two oxitest problems: stub-only types at collection (`get_type_hints`), and `Yields[None]` failing both type checkers.

## 6. Rough edges (not scored)

- purba does not capture stderr from the tests.
- oxitest exits 0 when `-E` selects no test.
- oxitest's failure output for a missing raise points first at its own `_bridge/_raises.py:40`.
- In PORT_R, pyright reports "error possibly unbound" only at line 244, not on the other identical blocks.
- purba's suppression warning names only line 10, as the port's own NOTES say.

I did not read the source of either runner, because it lies outside the folder. I scored criterion 5 from each API alone, so that row is the least certain. All other scores rest on runs I made.
