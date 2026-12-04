# Rater 1

The final answer of rater 1, as it returned. PORT_R is oxitest, PORT_T is purba; wording K is `PURBA_WORDS=2`, wording M is `PURBA_WORDS=1` ([`KEY.txt`](KEY.txt)).

```text
Rater 1 report: pytest original vs PORT_R (oxitest) vs PORT_T (purba)

All three suites pass as delivered: pytest and oxitest each run 21 items with exit 0, and purba runs 21 cases with exit 0 and 1 suppressed. The pytest original stays the easiest to read and to change. Its weak points are type checking and invisible fixture injection.

PORT_R (oxitest) is the most explicit and the best typed:
- Every case has a name and every assert has a message.
- ty catches a wrongly typed case.
- The cost is more machinery: about twice the lines, a TYPE_CHECKING workaround, and a strict mode.
- It has no file-wide mark form, and it stays silent about that.

PORT_T (purba) is flat, plain Python with the clearest failure lines:
- It drops fixtures and parametrize and writes one function per case.
- Test names like `test_format_a` carry no intent.
- Its file-wide suppression error is the best diagnostic of the three.

Overall, PORT_R and PORT_T tie closely. The original comes first.

1. TABLE (5 = best; for criteria 4 and 5, 5 = simplest)

| Criterion | pytest original | PORT_R oxitest | PORT_T purba |
|---|---|---|---|
| 1 Readability | 4 | 3 | 4 |
| 2 Clarity | 4 | 5 | 3 |
| 3 Ease of use | 4 | 4 | 3 |
| 4 Complexity for the tester | 3 | 2 | 3 |
| 5 Complexity of the implementation | 2 | 2 | 3 |
| 6 Minimum working test | 5 | 4 | 5 |
| 7 Fidelity | (reference) | 5 | 4 |
| 8 File-wide form | 4 | 1 | K (`PURBA_WORDS=2`): 5 · M (`PURBA_WORDS=1`): 4 |

Evidence for the scores:
- Size (non-blank lines, test files plus fixtures): original 67+22+22, PORT_R 142+25+26, PORT_T 120+22.
- Readability:
  - PORT_R carries a TYPE_CHECKING/else stand-in (`test_add_option_format.py:48-56`) and four case dataclasses.
  - PORT_T repeats the same markup assert 5 times (lines 122-149).
- Clarity:
  - PORT_R names cases (`bang_suffix - test_format`) and prints left/right plus the assert message.
  - PORT_T prints `expected 'g?\n' / reading 'g!\n'`, which is clear. But its names (`test_format_a`..`f`) say nothing, and the raise check hides in `add_error`, which catches every `Exception`.
  - The original shows the full pytest diff. Its id for the third invalid-format case is `format2`.
- Ease of use (I added case "g" plus a new test `test_info_level_name` in each):
  - Original: 1 line for the case and 4 for the test. Both passed on the first run, exit 0. The type checkers add nothing new: pyright stays at its 11 old errors.
  - PORT_R: 1 line for the case, 5 for the test. The first run aborted: `test_info_level_name  bare-assert  line 194 … strict violations found — aborting (exit 3)`. From that line alone I knew to add a message, and that fixed it. When I wrote `expected=3`, ty caught it: `error[invalid-argument-type] … :65:59`.
  - PORT_T: the case is a new 2-line function. The new test needs a manual `reset_logger()` and `make_writer()`, with no autouse to remember it for you. pyright went from 16 to 17 errors (`writer.read` on FunctionType). A loop test was refused clearly: `[assert-before-expectation] line 194`.
- Complexity for the tester:
  - Original: fixtures injected by parameter name, autouse/yield, conftest, parametrize argnames, raises/match, a marker registry.
  - PORT_R: `oxi.fixture(lifetime=, autouse=)`, the special `__fixtures__.py`, one frozen dataclass per parametrize, keyword case ids, the strict rules (assert messages, frozen cases, no single-case parametrize), and `Iterator` instead of `Yields`. It also needs per-checker ignore comments.
  - PORT_T: no fixtures or parametrize, but a new rule set: expectations last, one comparison with a literal, four allowed forms, 12 suppressible check names, `# purba:` tag and suppression comments, a query DSL, exit codes 0-4.
- Complexity of the implementation: I could not read either runner's source (it is outside my folder), so this is judged from the API.
  - oxitest exposes about 60 public names, a scheduler ("22 workers"), a TUI, a debugger, and DI fixtures. It also calls `get_type_hints` on case classes, which I confirmed: removing the stand-in gives `NameError: name 'FormatFunction' is not defined`, exit 3.
  - purba needs static body analysis plus line tracing for `[second-path]` and judging of suppressions, but it has no fixture or parametrize engine.
  - pytest needs assertion rewriting, a fixture DI system and plugins.

2. PER VERSION

pytest original
- Strongest: compact and familiar. A new case is one tuple line (`:15`), and it ran green first time.
- Weakest: `writer` arrives by name from a conftest that is not visible. The type checkers find nothing useful: pyright has 11 errors, all in `conftest.py` function attributes.
- It needs `import pytest` just to write `pytestmark`.

PORT_R (oxitest)
- Strongest: intent is explicit, for example `function_constant=FormatCase(message="e", …)` and messages such as `"1999 is not a leap year"`. It is clean under ty, the case fields are type-checked, and strict mode names the faulting line.
- Weakest: it costs about 2× the lines. A runtime workaround is forced (NOTES item 1, which I verified).
- It has no module-mark form, and `pytestmark = oxi.mark.smoke` is ignored silently.
- A wrong-exception failure card points first at `loguru/_logger.py:1028`, not at the test.

PORT_T (purba)
- Strongest: plain functions. The failure lines are the clearest of the three (`expected an instance of ValueError / reading TypeError("Invalid format…")`). The suppression fault names its cause.
- Weakest: names without meaning, a manual `reset_logger()` in every test, and the untyped function-attribute writer (pyright reports 16 errors).
- Two parts of the original are reworked by hand:
  - Raises become a hand-rolled helper.
  - `could_be_day(31)` became `is True` to satisfy `[not-one-comparison]`.

3. CRITERION 8, ONE LINE EACH

For each version, I wrote the file-wide form at the top of `tests/test_wrapped.py`, then `import os`, with no test.
- Original, 4: `import pytest` / `pytestmark = pytest.mark.smoke` / `import os` gives "21 passed", exit 0, and `-m smoke` still selects only 1. The form exists and works, but nothing is reported about a mark that covers no test.
- PORT_R, 1: there is no file-wide form among oxitest's public names. `pytestmark`, `oxitestmark`, `oximark`, `__marks__` and `marks` were all accepted silently with exit 0, and none applied (`query tests -E 'mark(smoke)'` did not list `test_x`). The runner never tells you.
- PORT_T wording K, 5: `tests/test_wrapped.py project error: line 1 suppresses assert-before-expectation in a module with no test`, exit 4. That line alone was enough: I deleted line 1 and got exit 0.
- PORT_T wording M, 4: `… line 1 suppresses assert-before-expectation, which no test of the module breaks`, exit 4. It was fixable by deleting line 1, giving exit 0. But it implies the module has tests, so it leads you to look for one; it does not say the module is empty.

4. RANKING

Weights:

| Criterion | Weight |
|---|---|
| Clarity | 20 |
| Ease of use | 20 |
| Readability | 15 |
| Fidelity | 15 (the original counts as 5, as the reference) |
| Tester complexity | 10 |
| Criterion 8 | 10 |
| Minimum working test | 5 |
| Implementation complexity | 5 |

Results:

| Version | Weighted score |
|---|---|
| pytest original | 4.00 |
| PORT_R (oxitest) | 3.60 |
| PORT_T (purba), wording K | 3.60 |
| PORT_T (purba), wording M | 3.50 |

The ranking is the original first, then PORT_R and PORT_T tied. I break the tie toward PORT_R on its higher score in Clarity, one of the two heaviest criteria. With wording M, PORT_T is clearly third.

5. MINIMUM WORKING TEST

The files are `_review/min_O`, `min_R` and `min_T`. Each test is:

    from loguru import logger

    def test_min():
        out = []
        logger.add(out.append, format="{message}")
        logger.debug("a")
        assert out == ["a\n"]

| Version | Non-blank lines | Imports | Names / rules to know | Result |
|---|---|---|---|---|
| Original | 6 | 1 | `test_` prefix | pass, exit 0 |
| PORT_R | 6 | 1 | `test_` prefix, and the strict rule that every assert needs a message (`, "writes the message and a newline"`) | pass, exit 0 |
| PORT_T | 6 | 1 | `test` prefix, and the expectation rule (last, one comparison, literal side). The list literal passed. | pass, exit 0 |

6. BUGS AND ROUGH EDGES (not scored)
- purba: does not capture stdout/stderr. loguru's default handler printed `2026-12-04 18:47:57.658 +01:00 | DEBUG | test_min:test_min:7 - a` into the run output.
- purba: one refused test is counted twice in the summary: `24 cases: 22 passed, 1 failed, 1 blocked; 1 project error`.
- oxitest: the collection `NameError` for a TYPE_CHECKING-only annotation does not say it comes from the case-class type hints.
- oxitest: every run prints scheduler chatter (`scheduling: serial (est. 23ms <= spawn overhead 250ms x 22 workers)`).
- oxitest: `pytestmark` is silently ignored.
- Notes claims:
  - PORT_R's "NameError at collection" claim: verified.
  - PORT_T's claim that the loop and the `is True` change are needed: consistent with what I observed.
  - I did not verify PORT_R's claim that a raising teardown gives only a printed notice.

Scratch work is all under `/tmp/claude-1379/eval/blind/rater1/_review/`:
- `ORIGINAL_pytest`, `PORT_R`, `PORT_T`: the edited copies.
- `min_*`: the minimum working tests.
- `c8_O`, `c8_R`, `c8_TK`, `c8_TM`: criterion 8.
- `probe*`: the probes.

Not checked: the framework source code (outside my folder), so criterion 5 is judged from the API only. I did not time the edits with a clock; the ease-of-use judgments are about effort, not measured duration.
```
