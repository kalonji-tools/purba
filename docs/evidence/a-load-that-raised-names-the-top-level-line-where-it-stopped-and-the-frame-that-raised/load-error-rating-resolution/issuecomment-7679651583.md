## Resolved

**"both" holds the top mean of the four forms on each seed, 5.00, 4.00 and 5.00, as pytest does. Each rater gave it a score at least as high as each other form on each seed. "none", the line of `main`, holds 2.00, 2.00 and 1.67.** The four forms run one port, and differ only in the lines under the project error of a test file whose import raised. "none" adds no line. "innermost" adds `raised in f() at path:N`, the innermost frame outside Python's standard library. "module" adds `at path:N`, the line at the top of the file that ran when the raise came. "both" adds the line of "module", then the line of "innermost" when it names another frame.

The rating is [`proto/1502-load-line` at `991a8ec9`](https://github.com/kalonji-tools/purba/tree/991a8ec9/prototypes/1015-form/rating-1517): [the prompt](https://github.com/kalonji-tools/purba/blob/991a8ec9/prototypes/1015-form/rating-1517/ratings/RATER_PROMPT.md), [the ported tests](https://github.com/kalonji-tools/purba/tree/991a8ec9/prototypes/1015-form/rating-1493/benchmark), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/991a8ec9/prototypes/1015-form/rating-1517/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/991a8ec9/prototypes/1015-form/rating-1517/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/991a8ec9/prototypes/1015-form/rating-1517/ratings/rater3_scores.md).

A round compares only with itself.

5 is best. Each cell is the mean of the three raters, then each rater's score.

| 8. what the line tells | pytest | oxitest | none | innermost | module | both |
|---|--:|--:|--:|--:|--:|--:|
| 8a. `reset_logger` raises | 5.00 (5 · 5 · 5) | 2.67 (3 · 2 · 3) | 2.00 (2 · 2 · 2) | 5.00 (5 · 5 · 5) | 3.67 (4 · 3 · 4) | 5.00 (5 · 5 · 5) |
| 8b. `remove(12345)` raises inside loguru | 4.00 (4 · 4 · 4) | 2.67 (3 · 2 · 3) | 2.00 (2 · 2 · 2) | 3.00 (3 · 3 · 3) | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) |
| 8c. a module that the file imports raises | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 1.67 (2 · 1 · 2) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |

The lines of the forms when `remove(12345)` raises inside loguru, each confirmed by [a fresh probe](https://github.com/kalonji-tools/purba/blob/991a8ec9/prototypes/1015-form/rating-1517/ratings/redteam.txt). Each form prints `test_add_option_format.py project error: ValueError: There is no existing handler with id 12345` first, and a blocked line for each test after.

| none | innermost | module | both |
|---|---|---|---|
| no line | `raised in remove() at <venv>/lib/python3.12/site-packages/loguru/_logger.py:1109` | `at tests/loguru/test_add_option_format.py:19`, the call at the top | `at tests/loguru/test_add_option_format.py:19`, then `raised in remove() at <venv>/…/loguru/_logger.py:1109` |

No form names line 11, the tester's line that called `remove(12345)`. pytest prints it (3 of 3).

The strong and the weak points, as the raters wrote them:

- **both**: two short lines name the line of the tester's file and the frame that raised (3 of 3). In (b), neither line names the tester's line 11 (3 of 3).
- **innermost**: the exact line of a raise in the tester's code (3 of 3). In (b), it names only loguru's frame, at an absolute path in site-packages; in (c), it does not name the line that imports `seeded` (3 of 3).
- **module**: its line is always in the tester's file, even when a library raised (3 of 3). It never names the line that raised, and in (c) it does not name `seeded.py` (3 of 3).
- **none**: the type and the message (3 of 3). No place at all; in (c), nothing points to `seeded.py` (3 of 3).
- **pytest**: the source line and `file:line` of each raise, and the chain of the import in (c) (3 of 3). The block repeats for each of the 20 items, about 970 lines in (b) (3 of 3).
- **oxitest**: it names the fixture (3 of 3). A fixture that raises prints no type, no file and no line, and the hint names "the exception above", which never prints (3 of 3).

Faults of the runner, not of a form. The count says `0 blocked · 1 file refused` under the blocked lines, and the cases of the file leave the count, as the spec kept the count of the runner (3 of 3). The blocked lines name the 8 tests of loguru's file, not its 20 cases (3 of 3). Rater 2 read `run.py` and saw that the forms differ only in the function that writes these lines. oxitest finds no module beside a test file, so each rater moved `seeded.py` to the root, as the spec said (3 of 3). [The README](https://github.com/kalonji-tools/purba/blob/991a8ec9/prototypes/1015-form/rating-1517/README.md) lists each fault, with the raters who named it.

Unchecked: each rater ran each seed once, and no seed raised more than one call below the tester's code.

## What comes next

The person picks "both". [Does the line of a module that did not load name the line that raised?](https://github.com/kalonji-tools/purba/issues/1502) writes its answer with that form.

Assisted-by: Claude:claude-opus-5-5
