## Resolved

**"both" holds the top mean on criterion 8: 5.00 on each of the five seeds, and each rater gave each seed 5. "exact" holds 5.00 on seeds 1 to 3, and 2.00 and 3.00 on seeds 4 and 5. "each" holds 5.00 on seed 4 alone. "main", the words of `main`, holds 1.67 to 3.33.** The four versions run one runner and one port. They differ only in whether a refusal of a stock names each of its faults or its first, and in whether its way out is exact. No seed is a fault in pytest or oxitest, so the raters scored neither.

The rating is [`proto/1563-stock-faults` at `e4ab4aa3`](https://github.com/kalonji-tools/purba/tree/e4ab4aa3/prototypes/1015-form/rating-1563): [the prompt](https://github.com/kalonji-tools/purba/blob/e4ab4aa3/prototypes/1015-form/rating-1563/ratings/RATER_PROMPT.md), [the ported tests](https://github.com/kalonji-tools/purba/tree/e4ab4aa3/prototypes/1015-form/rating-1457/benchmark), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/e4ab4aa3/prototypes/1015-form/rating-1563/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/e4ab4aa3/prototypes/1015-form/rating-1563/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/e4ab4aa3/prototypes/1015-form/rating-1563/ratings/rater3_scores.md).

A round compares only with itself.

5 is best. Each cell is the mean of the three raters, then each rater's score.

| seed | main | each | exact | both |
|---|--:|--:|--:|--:|
| 1, `App` also subclasses `Checkpoints` | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 2, `App` subclasses `Samples` alone, and keeps `def fingerprint` | 3.33 (3 · 4 · 3) | 3.33 (3 · 4 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 3, `App` spells `discard` as `dicard` | 2.67 (2 · 3 · 3) | 2.67 (2 · 3 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 4, `App.sample` yields, as pytest's fixture does, and `App` has no `discard` | 2.00 (2 · 2 · 2) | 5.00 (5 · 5 · 5) | 2.00 (2 · 2 · 2) | 5.00 (5 · 5 · 5) |
| 5, the changes of seeds 2 and 3 | 1.67 (1 · 2 · 2) | 2.67 (2 · 3 · 3) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) |

Each rater found with `diff` that the four versions differ only in one line of `run.py` and one sentence of `FORM.md` (3 of 3). So each rater knew which change it scored.

The strong and the weak points, as the raters wrote them. A ✓ marks a claim that [the probes](https://github.com/kalonji-tools/purba/blob/e4ab4aa3/prototypes/1015-form/rating-1563/ratings/redteam.txt) confirm.

- **both**: each fault shows in one run, each with what to change (3 of 3). On seed 4, the line of the lacked `discard` comes before the line of the `yield`, its cause (3 of 3) ✓.
- **exact**: each line that it prints says what to change (3 of 3). It names only the first fault, so seeds 4 and 5 take a second run (3 of 3), and no line says that more follow (raters 2 and 3) ✓.
- **each**: each fault shows in one run, and on seed 4 the lines name the `yield` and where the code after it goes (3 of 3). On seeds 1, 2, 3 and 5, its ways out are those of "main" (3 of 3).
- **main**: it names only the first fault, so seeds 4 and 5 take a second run (3 of 3). "drop one of them" does not say which base (3 of 3), and the way out of seed 2 asks for a `def fingerprint` that the class has (3 of 3). An empty `discard` beside `dicard` follows the way out of seed 3, and the run passes 32 with exit 0 (raters 1 and 2) ✓.

Faults of the runner, not of a version: each refusal of a stock prints once under each case that takes it, 12 times in a run (3 of 3) ✓. The rename looks only at the functions that are no method of a base, so a stock that subclasses `Checkpoints` and keeps `sample` and `discard` gets three lines that add a method (rater 3) ✓. [The README](https://github.com/kalonji-tools/purba/blob/e4ab4aa3/prototypes/1015-form/rating-1563/README.md) lists each fault, with the raters who named it.

Unchecked: each seed but the first is a `Samples` stock, so no seed rates the way out of a `Checkpoints` stock. No seed misspells two methods.

## What comes next

The person picks "both", and keeps the order of its lines: the line of a lacked method before the line of a method that yields. [Name each fault of a broken stock, with the exact way out that a blind rating picked](https://github.com/kalonji-tools/purba/issues/1570) makes `main` print these words, and settles how the faults of a case lay out. The record of a stock's undo keeps two lines in its Downside: that order, and a rename that looks only at the functions that are no method of a base.

Assisted-by: Claude:claude-opus-5-5
