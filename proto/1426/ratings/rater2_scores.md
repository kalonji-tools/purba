# Rater 2

The final answer of rater 2, as it returned. PORT_R is oxitest, PORT_T is purba; wording K is `PURBA_WORDS=2`, wording M is `PURBA_WORDS=1` ([`KEY.txt`](KEY.txt)).

```text
Rater 2 report (all files under /tmp/claude-1379/eval/blind/rater2/_review/)

Summary. I ran all three versions and they behave the same: 21 passed, exit 0. In both ports I added the "g" case and one new test of my own, wrote a minimum test, did the criterion-8 file, and probed some of the porters' claims.
- The original pytest file ranks first. It is the shortest and the easiest to change.
- PORT_T (purba) is second. Its tests are flat, one-assert functions that are easy to scan, and it gives the best criterion-8 message. Against that, its untyped helpers fail the type checkers and one rule in its rules sheet is wrong.
- PORT_R (oxitest) is last on my weighting. It has the clearest intent: named cases, an assert message on every check, and a very good failure screen. But it is the hardest to write in. One bare assert stops the whole run, it needs typing workarounds, and it silently ignores a file-wide mark.

1. Scores (5 = best; for both complexity rows, 5 = simplest)

| Criterion | ORIGINAL (pytest) | PORT_R (oxitest) | PORT_T (purba) |
|---|---|---|---|
| 1 Readability | 5 | 3 | 4 |
| 2 Clarity | 4 | 5 | 4 |
| 3 Ease of use | 5 | 3 | 4 |
| 4 Complexity for tester | 4 | 2 | 3 |
| 5 Complexity of implementation | 2 | 2 | 3 |
| 6 Minimum working test | 5 | 4 | 4 |
| 7 Fidelity | ref (5) | 5 | 4 |
| 8 File-wide form, no test | 3 | 1 | K (`PURBA_WORDS=2`): 5 / M (`PURBA_WORDS=1`): 4 |

2. Per version

ORIGINAL (pytest)
- Strongest point: it is the most compact. The test file has 67 non-blank lines, and the six `test_format` cases are a 6-row table (lines 6-16).
- Adding case "g" was a one-line edit, and my new test was 4 lines; both passed on the first run.
- A wrong-arity case gives a precise collection error: `in "parametrize" the number of names (3) ... must be equal to the number of values (2): ('g', 'g!\n')`.
- Weakest point: the type checkers are no help here. Before any change there are already 9 ty and 11 pyright errors (most in conftest's function-attribute `writer`), and neither checker caught the bad tuple.
- The asserts carry no messages, and case ids such as `test_format[e-<lambda>-e]` say little.

PORT_R (oxitest)
- Strongest point: intent and failure output. Cases have names such as `function_constant=FormatCase(...)` (test_add_option_format.py:61).
- Every assert has a message. A failure shows the case name, the bound values, a caret diff and the message: `└ format '{message}!' should render 'g' as 'g?\n'`.
- ty is clean, and it caught my misspelled keyword `expectd=` in a case.
- Weakest point: it costs the most to write in.
  - My new test without a message stopped everything: `bare-assert line 194 ... strict violations found — aborting (exit 3)`, with 0 of 23 tests run.
  - The port needs a `TYPE_CHECKING`/`else` stand-in for `FormatFunction` (lines 48-56), because oxitest calls `get_type_hints` on case classes when it collects.
  - Two type-ignore comments carry rule codes for both checkers on one line (line 170), and every parameter needs its own frozen dataclass.
  - 142 non-blank lines, against 67 in the original.

PORT_T (purba)
- Strongest point: each test is flat and has one assert, for example `assert format_output("g", "{message}!") == "g!\n"`.
- Test files need no import from purba, and my case and new test passed on the first try.
- A failure prints only the assert plus `expected 'g?\n' / reading 'g!\n'`.
- Weakest point: the untyped helpers carried over from loguru's conftest give 9 ty and 16 pyright errors (17 after my test).
- The `add_error` helper hides "did not raise": a failure prints `reading None (NoneType)` where pytest would say "DID NOT RAISE".
- Each test must remember to call `reset_logger()`. The names `test_format_a` to `test_format_f` say nothing about the case.
- One rule in rules/TESTS.md is false (see section 6).

3. Criterion 8
- ORIGINAL: 3. The form is `import pytest` then `pytestmark = pytest.mark.smoke`, then `import os`. The run printed `21 passed`, exit 0, and said nothing about a mark that covers no test. There was nothing to fix, and also no signal.
- PORT_R: 1. oxitest has no file-wide mark form. `pytestmark = oxi.mark.smoke` and `oxitestmark = [...]` are both silently ignored: the `--detail` card for a probe test shows no mark, and `-E 'mark(smoke)'` does not pick it. With the file in place the run printed `21 passed`, exit 0. Nothing tells you the form does not exist.
- PORT_T, wording K: 5. The run printed `tests/test_wrapped.py project error: line 1 suppresses assert-before-expectation in a module with no test`, with the count line `21 cases: 21 passed; 1 project error; 1 suppressed`, exit 4. It names the line, the check and the true cause. I deleted line 1 based on that line alone, and the rerun gave exit 0. The line was enough.
- PORT_T, wording M: 4. The run printed `line 1 suppresses assert-before-expectation, which no test of the module breaks`, exit 4. The same fix worked and the line was enough. It is less exact, though: it points at "no test breaks the check" rather than "there is no test", so a reader could go looking for a test that should break it.

4. Overall ranking

Weights:
- ×2: readability, clarity, ease of use, fidelity (the original gets 5 as the reference).
- ×1: tester complexity, implementation complexity, minimum test, criterion 8 (purba = mean of K and M, 4.5).

Totals out of 65:
1. ORIGINAL 52
2. PORT_T 46.5
3. PORT_R 41

If clarity and fidelity weighed ×3, PORT_R would close most of the gap, but it would not pass PORT_T.

5. Minimum working test

| Version | File | Non-blank lines | Imports | What the tester must know | First try |
|---|---|---|---|---|---|
| ORIGINAL | _review/ORIGINAL_pytest/tests/test_min.py | 5 | 1 (`from loguru import logger`) | `test_` prefix, the conftest fixture `writer` (and that the autouse reset happens), `logger` | Passed |
| PORT_R | _review/PORT_R/tests/test_min.py | 6 | 1 | `test_` prefix, `logger`, a list's `.append` as the sink, the strict rule that every assert needs a message | Aborted with `bare-assert`, exit 3; passed after adding a message |
| PORT_T | _review/PORT_T/tests/test_min.py | 6 | 1 | `test_` prefix, `logger`, the rule that the expectation comes last and compares against a literal | Passed (a list literal `["a\n"]` was accepted) |

Criteria 3, 5 and 7 in brief
- Ease of use (3): The original's "g" case was one line. PORT_R's was one keyword-argument line. PORT_T's was a new 2-line function. My extra test was `test_extra_field` (`{extra[user]} {message}` gives "ann hi\n"). Typos I planted were caught as follows:
  - pytest: a clear collection error.
  - oxitest: ty flagged it (missing-argument and unknown-argument), and the runner showed a `TypeError` traceback that includes oxitest's internal `_bridge/_loader.py` frame. The whole file was dropped ("collected 0 items").
  - purba: ty flagged the wrong arity, and the run reported `raised: TypeError` for that one case only.
- Implementation complexity (5): Neither runner's code is in my folder, so I judged each from its behaviour and API.
  - oxitest has an AST-rewriting loader, a scheduler that reported "22 workers", fixture injection with lifetimes, dataclass introspection at collection, a strict checker, a query language, and debug/inspect subcommands. The port needed two forced workarounds.
  - purba has no fixtures and no parametrize. It does need static assert analysis, runtime path tracing (`second-path`, `assert-before-expectation`), private-name tracing, suppression bookkeeping, tags and a query language.
  - pytest is large, but this file needs only fixtures, parametrize, marks and `raises`.
- Fidelity (7):
  - PORT_R checks the same things in every test and adds messages. It is looser in one place: I made the fixture teardown raise and got `1 passed`, `1 warning`, exit 0, where pytest reports an error.
  - PORT_T keeps the same checks, with these differences:
    - The reset after each test is dropped.
    - `pytest.raises` becomes a helper that catches any `Exception` and returns it.
    - The two `match=` regexes become string equality and `in`; both are equivalent here.
    - The last YMD assert becomes `is True`, which is stricter.
    - 21 separate tests replace the parametrized cases, so the ids change.
    - `smoke` becomes a tag with a meaning the porter wrote.

6. Bugs and rough edges (not scored)
- purba's rules sheet is wrong. rules/TESTS.md says "A name bound to a literal also works". I probed it: both `EXPECTED = "a"` at module level and `expected = "a"` in the test are refused with `[computed-expected] line 9 computes EXPECTED`. The message also says "computes" of a literal.
- oxitest ignores `pytestmark` and any similar name, with no warning.
- oxitest's strict abort is all-or-nothing. One bare assert means no test runs. The message gives the rule name, an absolute path and the line, but no hint how to fix it.
- oxitest swallows a fixture-teardown exception and still exits 0 (probed above).
- oxitest's collection errors expose an internal frame of the runner's loader.
- PORT_R's NOTES are inaccurate. They say "ty and pyright are clean", but CHECKERS.txt and my run show 2 pyright errors in test_internals.py (the same dateutil stub error as the original).
- purba did not capture output in my minimum test. loguru's default stderr line appeared in the run (pytest captures it).

I did not read the oxitest or purba source, because it is outside my folder. Implementation scores come from behaviour and the APIs only. Timings for criterion 3 are qualitative (number of edits and reruns), not stopwatch figures.
```
