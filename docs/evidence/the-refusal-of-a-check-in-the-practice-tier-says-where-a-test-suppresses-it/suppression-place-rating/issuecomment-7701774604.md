## Resolved

**"above its first decorator" and "above line <top>" hold the top mean on criterion 9: 5.00 each, and each rater gave each 5. "above its def", the words that [the rating of where a line tells how to suppress a check](https://github.com/kalonji-tools/purba/issues/1541) rated, holds 3.00. oxitest holds 2.00, and pytest 1.33.** The three forms run one runner and one port, and print the words on a line under the line of the check. They differ only in where the words say the suppression goes. In each form, a `# purba: suppress[…]` above no test refuses its file, as on `main`.

The rating is [`proto/1471-suppress-site` at `e1ffab67`](https://github.com/kalonji-tools/purba/tree/e1ffab67/prototypes/1015-form/rating-1543): [the prompt](https://github.com/kalonji-tools/purba/blob/e1ffab67/prototypes/1015-form/rating-1543/ratings/RATER_PROMPT.md), [the ported tests](https://github.com/kalonji-tools/purba/tree/e1ffab67/prototypes/1015-form/rating-1526/benchmark), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/e1ffab67/prototypes/1015-form/rating-1543/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/e1ffab67/prototypes/1015-form/rating-1543/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/e1ffab67/prototypes/1015-form/rating-1543/ratings/rater3_scores.md).

A round compares only with itself.

5 is best. Each cell is the mean of the three raters, then each rater's score.

| criterion | pytest | oxitest | above its def | above line <top> | above its first decorator |
|---|--:|--:|--:|--:|--:|
| **9. the name in a suppression** | 1.33 (1 · 1 · 2) | 2.00 (2 · 2 · 2) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |

The runs that each rater counted to let a seed run, the first run of the seed included:

| seed | above its def | above line <top> | above its first decorator |
|---|--:|--:|--:|
| the test has a decorator | 3 · 3 · 3 | 2 · 2 · 2 | 2 · 2 · 2 |
| the test has none | 2 · 2 · 2 | 2 · 2 · 2 | 2 · 2 · 2 |

Each rater found that the three forms differ only in these words (3 of 3). At the test with a decorator, each rater followed "above its def" and first put the comment between the decorator and the `def` (3 of 3). The runner refused the file, and a third run passed. The spec let "above its def" score 5 only where a rater put the comment above the decorator from those words, and no rater did.

The strong and the weak points, as the raters wrote them. A ✓ marks a claim that [the runs of each seed](https://github.com/kalonji-tools/purba/blob/e1ffab67/prototypes/1015-form/rating-1543/ratings/seeds.txt) confirm.

- **above its first decorator**: right with and without a decorator (3 of 3). It uses the words of the rules of the form, and holds when lines shift (rater 3). The tester finds the decorator, and the test's header names the line of the `def` (3 of 3).
- **above line <top>**: an exact line to go to, and each rater put both comments right at the first try (3 of 3). The number is right only for the file as it was (3 of 3, unprobed). The block of the first seed holds three numbers: the case at 176, the test's header at 161, and the words at 160 (rater 2).
- **above its def**: right for the test with no decorator (3 of 3), and wrong for a test with one (3 of 3). A comment between the decorator and the `def` refuses the file, and the run drops 33 cases (3 of 3) ✓.
- **Each form**: the suppression covers each case of the test, and sits about 16 lines above the case it is for. Only the reason links the two (3 of 3).
- **pytest**: it prints nothing for either seed, and a tester has no place for a reason that it reads (3 of 3).
- **oxitest**: it has no check for a value by position or a file left in the tree. It refuses the second seed for its assert with no message, and its only switch is `strict` for the whole project (3 of 3).

Faults that come from `main`, not from a form. The fault of a comment between the decorator and the `def` reads `line 161 suppresses above no test` ✓, and does not say where the comment goes (3 of 3). These are the words of [`purba_comment.rs` L444 at `78a647e0`](https://github.com/kalonji-tools/purba/blob/78a647e0/crates/selection/src/purba_comment.rs#L444). The rules of the form say "directly above the `def` of a test or above its first decorator", which reads as allowing a comment between the decorator and the `def` (rater 3). [The record of a suppression, L48 at `78a647e0`](https://github.com/kalonji-tools/purba/blob/78a647e0/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L48), has the same words. [The README](https://github.com/kalonji-tools/purba/blob/e1ffab67/prototypes/1015-form/rating-1543/README.md) lists each fault, with the raters who named it.

Unchecked: no probe edits a file above a test, so the claim that a line number goes stale is the raters' judgement. Each test of the ports carries one decorator, so no seed had two.

## What comes next

The person picks "above its first decorator". [Does the refused line of a check in the practice tier say that a test can suppress it, and how?](https://github.com/kalonji-tools/purba/issues/1471) writes its answer with these words, on a line under the line of the check. The words of `main`'s fault, and of the record's L48, are for that answer to settle.

Assisted-by: Claude:claude-opus-5-5
