## Resolved

**A bool is never a number: `==` fails when a bool meets a value that is not a bool, at any depth of a list, a tuple or a dict, and the failure prints a `why` line that names the item and the two classes. The rest compares as Python does. The person picked it on 2026-12-17, in the session (unmeasured on GitHub).** On criterion 9, the verdict meant, "bool" holds 5.00 on seed 1 and 1.00 on seed 2; "python", pytest and oxitest hold 1.00 on seed 1 and 5.00 on seed 2. On criterion 8, what the line tells, "bool" holds 4.33 on seed 1 and 3.33 on seed 2; no other version failed either seed.

The rating is [`proto/1611-bool-number` at `e8d1d888`](https://github.com/kalonji-tools/purba/tree/e8d1d888/prototypes/1015-form/rating-1611): [the prompt](https://github.com/kalonji-tools/purba/blob/e8d1d888/prototypes/1015-form/rating-1611/ratings/RATER_PROMPT.md), [the ported tests](https://github.com/kalonji-tools/purba/tree/e8d1d888/prototypes/1015-form/rating-1457/benchmark), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/e8d1d888/prototypes/1015-form/rating-1611/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/e8d1d888/prototypes/1015-form/rating-1611/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/e8d1d888/prototypes/1015-form/rating-1611/ratings/rater3_scores.md).

| seed · criterion | pytest | oxitest | python | bool |
|---|--:|--:|--:|--:|
| 1, `post_count` returns `True` · 9 | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 5.00 (5 · 5 · 5) |
| 1 · 8 | passes | passes | passes | 4.33 (5 · 4 · 4) |
| 2, `SELECT EXISTS(…)` gives `1` · 9 | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 1.00 (1 · 1 · 1) |
| 2 · 8 | passes | passes | passes | 3.33 (3 · 4 · 3) |

**Strong and weak points.**

- **bool.** Strong: it is the only version that fails seed 1, and its `why` line names the clash of a bool and a number (3 of 3). Weak: it fails seed 2, a correct check of a value that sqlite gives as `1` (3 of 3). The line does not say that the check must change, or how (3 of 3), and it does not name where the reading came from (3 of 3). `True != 1` fails too, so a check and its opposite fail together (raters 1 and 3).
- **python.** Strong: seed 2 passes, and each passing line prints its reading (3 of 3). Weak: seed 1 passes, exit 0 (3 of 3).
- **pytest** and **oxitest.** Strong: seed 2 passes (3 of 3). Weak: seed 1 passes, exit 0, and no passing line shows the reading (3 of 3).

The full ports print the same in both versions, so the seven criteria did not apply. Each rater found that the two versions differ only in the rule (3 of 3), so each knew which rule it scored.

A round compares only with itself.
