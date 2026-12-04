# Rater 3

The final answer of rater 3, as it returned. PORT_R is purba, PORT_T is oxitest; wording K is `PURBA_WORDS=1`, wording M is `PURBA_WORDS=2` ([`KEY.txt`](KEY.txt)).

```text
All three versions pass as delivered: pytest 21/21, purba 21/21 with 1 suppression, oxitest 21/21 under strict mode. Port T (oxitest) keeps the original's structure most closely and passes both type checkers, except for 2 pyright errors that the original also has. Its costs are extra concepts and some silent failure modes. Port R (purba) is plain Python that anyone can read. Its costs are repetition, a refusal of fixtures and parametrize, and an unusual assertion grammar. Criterion 8 separates them most: purba has a file-wide form and names the fault on one line (wording M is more exact than K). oxitest has no form I could find, and it ignores every attempt without a word.

1. Scores (5 = best; for the two complexity rows, 5 = simplest)

| Criterion | Original (pytest) | Port R (purba) | Port T (oxitest) |
|---|---|---|---|
| 1 Readability | 4 | 4 | 3 |
| 2 Clarity | 4 | 3 | 5 |
| 3 Ease of use | 4 | 3 | 4 |
| 4 Tester complexity | 3 | 3 | 2 |
| 5 Implementation complexity | 2 | 3 | 2 |
| 6 Minimum working test | 5 | 5 | 4 |
| 7 Fidelity | ref (5) | 4 | 5 |
| 8 File-wide form, no test | 3 | K: 4 / M: 5 | 1 |

2. Per version

Original (pytest)
- Strongest: it is compact (67 non-blank lines). Adding the "g" case took one line (`("g", "{message}!", "g!\n"),`), and my new test passed on the first try.
- Weakest: `writer` is magic from conftest, and the parametrize tuples are positional. Both checkers are already noisy (ty: 9 diagnostics, pyright: 11 errors, all in conftest and the `_ymd` call), and neither caught my arity typo. pytest did catch it at collection, with a clear message: "the number of names (3) … must be equal to the number of values (2)", exit 2.

Port R (purba)
- Strongest: each test is plain code with no fixtures and no decorators. The failure output is very clear: `expected 'g?\n'` / `reading 'g!\n'`. The query `purba @.purba/failed.q` reran only the failed case.
- Weakest: a lot of repetition. The file grows to 120 non-blank lines, against 67, and the same markup message is checked 5 times, at lines 122–149.
- Other weak points:
  - A missing raise shows as `reading None (NoneType)`. You have to work out that this means "nothing was raised".
  - Every new test must remember `reset_logger()`. Nothing catches it when you forget.
  - Pyright adds one false `.read` error per new test (16 → 17).

Port T (oxitest)
- Strongest: cases have names (`exclaim=FormatCase(...)`), and every assert carries an intent message. ty reports "All checks passed!", and it caught my typo: `missing-argument … expected` at line 65.
- Weakest: concepts and workarounds.
  - The file opens with a `TYPE_CHECKING` stand-in block. I confirmed it is needed: without it, collection fails with `NameError: name 'FormatFunction' is not defined`.
  - Each parametrize needs its own frozen dataclass.
  - Line 137 carries a suppression comment for each of the two type checkers.
  - One bare assert aborts the whole suite: `bare-assert line 195 … aborting (exit 3)`, and 0 tests run.

3. Criterion 8, one line each

- Original: 3. `pytestmark = pytest.mark.smoke` followed by `import os` gives "21 passed", exit 0. The runner says nothing about a mark that covers no test. The form also cannot come first in the file, because it needs `import pytest` above it.
- Port R, wording K: 4. The run printed `tests/test_wrapped.py project error: line 1 suppresses assert-before-expectation, which no test of the module breaks`, exit 4. Deleting line 1 from that line alone was enough, and the rerun exited 0. But the text implies the module has tests, and K prints the same text when a real, non-breaking test is present.
- Port R, wording M: 5. The run printed `… line 1 suppresses assert-before-expectation in a module with no test`, exit 4. This names the actual cause, and the line alone was enough to fix it. M switches back to the K text when a test exists, so it is exact in both cases.
- Port T: 1. oxitest has no file-wide mark form. `pytestmark`, `oxitestmark`, `marks` and `__marks__` are all ignored without a message: exit 0, "21 passed". `oxitest query tests -E 'mark(smoke)'` did not list a test I added under that line. No message names the fault, so there was nothing to fix from.

4. Overall ranking

Weights: clarity 20%, fidelity 20% (the original counts as 5), readability 15%, ease of use 15%, criterion 8 10%, tester complexity 10%, implementation complexity 5%, minimum test 5%. Port R's criterion 8 is the mean of K and M (4.5).

1. Original (pytest): 3.95
2. Port T (oxitest): 3.65
3. Port R (purba): 3.60

T and R are effectively tied. T wins on clarity and fidelity; R wins on readability, simplicity and criterion 8.

Criterion 3 detail (adding the "g" case and one new test of my own)
- Original: 1 line for the case; 5 lines for the new test. Both passed at once.
- Port R: the case had to be a new function, `test_format_g`, which passed. My first draft of the new test took `writer` as a parameter. purba refused it: "the parameter writer has no default, and purba cannot see which fixture builds it". That is clear, but the fix (`reset_logger(); writer = make_writer()`) is knowledge the message does not give. ty caught the arity typo; at run time it showed as `raised: TypeError: format_output() missing 1 required positional argument`.
- Port T: 1 line for the case. The new test was aborted for having no assert message; it passed after I added one.

Criterion 7 detail (fidelity)
- Port R:
  - Same: every input and expected value.
  - Different: the `pytest.raises` checks are now a catch-all helper plus `isinstance`. That gives the same pass/fail result but a weaker diagnostic. The regex `^…$` became an exact `==`, and the `.* most likely` regex became an `in` check; both are equal or stricter.
  - More: `could_be_day(31) is True` is stricter than truthiness. purba forced it with `[not-one-comparison]`, which I reproduced. The function returns `True`, so it still passes.
  - Less: the reset after each test is gone (it now runs only before), and the case ids changed.
- Port T:
  - Same: all checks. `oxi.raises` matches with search, like pytest; my probe with `match=r"likely"` passed.
  - More: an intent message on every assert.
  - Different: `format` is renamed `fmt`, and `Writer` is a class.
  - Less: this comes from the framework, not the port. A raising fixture teardown gives only "23 warnings" and exit 0; I confirmed the porter's claim.

5. Minimum working test

Saved in `/tmp/claude-1379/eval/blind/rater3/_review/min/`. All three pass.

| Version | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| Original | 6 | 1 (`from loguru import logger`) | `test_` prefix, `logger` |
| Port R | 6 | 1 | as Original, plus purba's rule that the expectation is the last statement and is one comparison against a literal |
| Port T | 6 | 1 | as Original, plus the assert message that strict mode requires |

The Port T version without a message (`T_min_bare.py`) is refused: `bare-assert line 8 … aborting (exit 3)`. The Port R minimum test also prints loguru's default stderr line, because purba has no autouse reset.

6. Bugs and rough edges (not scored)
- purba, wrong message: `TESTS.md` says "a name bound to a literal also works". But `expected = "a"; assert helper() == expected` is refused with `[computed-expected] line 7 computes expected`, which is false. The same pattern with `"a" + "b"` on the left passes. I confirmed the porter's claim.
- purba, no rerun line: a file-level project error prints no rerun line, although the run exits 4.
- oxitest, ignored mark variables: module-level mark variables are ignored without a message (criterion 8).
- oxitest, hidden teardown failure: a teardown exception exits 0 and shows only as a warning count.
- oxitest, failure points into the framework: when an expected raise does not happen, the header points at the framework file `…/oxitest/_bridge/_raises.py:40`, not at the test. Collection tracebacks also include a loader frame.
- oxitest, `-vv`: it still prints dots, not one line per test.

I skipped reading the runner source code, because it is outside my folder and the auto-mode classifier denied the attempt. I judged criterion 5 from `--help`, `dir(oxitest)`, the rules sheets and the workarounds each port needed. All my probe copies are under `/tmp/claude-1379/eval/blind/rater3/_review/`.
```
