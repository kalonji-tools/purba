## Resolved

**"under" and "end" hold the top mean on criterion 9, which the spec puts first: 4.00 each, and each rater gave each 4. "once" holds 3.33, and "none", the line of `main`, holds 2.33, as pytest does. On criterion 8, each form holds 4.00, and each rater gave each form 4.** The four forms run one runner and one port, and differ only in where a line tells how a test can suppress a check that a test may suppress. "none" adds no words. "end" adds `; a test can suppress it above its def: # purba: suppress[<check>] <reason>` at the end of the line of the check. "under" adds the same words, without `; `, on a line under it. "once" adds one line under the count line, which names each such check that the run met: `a test can suppress [<check>] above its def: # purba: suppress[<name>] <reason>`.

The rating is [`proto/1471-suppress-line` at `d0aa0f9c`](https://github.com/kalonji-tools/purba/tree/d0aa0f9c/prototypes/1015-form/rating-1541): [the prompt](https://github.com/kalonji-tools/purba/blob/d0aa0f9c/prototypes/1015-form/rating-1541/ratings/RATER_PROMPT.md), [the ported tests](https://github.com/kalonji-tools/purba/tree/d0aa0f9c/prototypes/1015-form/rating-1526/benchmark), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/d0aa0f9c/prototypes/1015-form/rating-1541/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/d0aa0f9c/prototypes/1015-form/rating-1541/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/d0aa0f9c/prototypes/1015-form/rating-1541/ratings/rater3_scores.md).

A round compares only with itself.

5 is best. Each cell is the mean of the three raters, then each rater's score.

| criterion | pytest | oxitest | none | end | under | once |
|---|--:|--:|--:|--:|--:|--:|
| **9. letting a case run on purpose** | 2.33 (2 · 3 · 2) | 1.00 (1 · 1 · 1) | 2.33 (2 · 3 · 2) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.33 (3 · 4 · 3) |
| 8. what the line tells | 2.00 (2 · 2 · 2) | 1.67 (2 · 1 · 2) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |

Each rater found that the four forms differ only in these words (3 of 3). No form adds words to a case with no name, or under a suppressed check ([the runs of each seed](https://github.com/kalonji-tools/purba/blob/d0aa0f9c/prototypes/1015-form/rating-1541/ratings/seeds.txt)).

The strong and the weak points, as the raters wrote them. A ✓ marks a claim that [a fresh probe](https://github.com/kalonji-tools/purba/blob/d0aa0f9c/prototypes/1015-form/rating-1541/ratings/redteam.txt) confirmed.

- **under**: the comment sits on its own line at the case, with the name of the check filled in, ready to copy (3 of 3). Each refused or failed case gets one more line, six for the file left in the tree (3 of 3) ✓.
- **end**: the comment can be copied as it is, with the name filled in (3 of 3). The line of the first seed is 214 characters long (3 of 3) ✓. One sentence mixes "name each" and "suppress" (rater 3).
- **once**: the run prints the words once, and names only the checks that a test may suppress (3 of 3). The tester fills in `<name>`, and the line is far from the case and names no test (3 of 3).
- **none**: the cleanest lines (rater 1). No printed line says that a test can suppress the check, or how, so each rater wrote the comment from the rules of the form (3 of 3).
- **Each form with words**: "above its def" misleads where the test has a decorator, because the runner reads a suppression only above the first decorator (raters 1 and 3) ✓. For the file left in the tree, the words offer a suppression where the fix is to write the file under the case's temporary directory (raters 1 and 2).
- **pytest**: `xfail` sits on the case with a reason, but it expects a failure, and `-v` cuts the reason short (3 of 3). It says nothing of the file left in the tree (3 of 3).
- **oxitest**: it says nothing of the first seed or of the file left in the tree, and a case with no name stops the collection of both files (3 of 3).

Faults of the runner, not of a form. A suppression between the decorator and the `def` (raters 1 and 3), or above the line of the case (raters 1 and 2), is ignored with no line ✓. A file left in the tree counts as failed, not refused (rater 2). [The README](https://github.com/kalonji-tools/purba/blob/d0aa0f9c/prototypes/1015-form/rating-1541/README.md) lists each fault, with the raters who named it.

Unchecked: each rater ran each seed once. No seed broke a named check that a test may never suppress, because the ports hold no stock.

## What comes next

The person picks "under". [Does the refused line of a check in the practice tier say that a test can suppress it, and how?](https://github.com/kalonji-tools/purba/issues/1471) writes its answer with that form. On `main`, a test starts at its first decorator ([`purba_comment.rs` L659-L668 at `78a647e0`](https://github.com/kalonji-tools/purba/blob/78a647e0/crates/selection/src/purba_comment.rs#L659-L668)), so the words "above its def" are for that answer to settle.

Assisted-by: Claude:claude-opus-5-5
