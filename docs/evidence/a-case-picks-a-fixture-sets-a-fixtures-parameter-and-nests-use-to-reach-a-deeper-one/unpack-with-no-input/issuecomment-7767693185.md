## Resolved

**"drop + note" holds the top mean on criterion 8: 4.00 on each of the three seeds, and each rater gave each seed 4. "add or drop" holds 4.00 on seeds 1 and 3, and 3.00 on seed 2. "bare", the words of `main`, holds 2.00, 1.67 and 2.00.** The three versions run one runner and one port. They differ only in the end of the line of a case that unpacks its inputs, of a test that takes no input.

The rating is [`proto/1568-unpack-no-input` at `d24ccf20`](https://github.com/kalonji-tools/purba/tree/d24ccf20/prototypes/1015-form/rating-1568): [the prompt](https://github.com/kalonji-tools/purba/blob/d24ccf20/prototypes/1015-form/rating-1568/ratings/RATER_PROMPT.md), [the ported tests](https://github.com/kalonji-tools/purba/tree/d24ccf20/prototypes/1015-form/rating-1566/benchmark), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/d24ccf20/prototypes/1015-form/rating-1568/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/d24ccf20/prototypes/1015-form/rating-1568/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/d24ccf20/prototypes/1015-form/rating-1568/ratings/rater3_scores.md).

A round compares only with itself.

5 is best. Each cell is the mean of the three raters, then each rater's score.

| seed | pytest | oxitest | bare | add or drop | drop + note |
|---|--:|--:|--:|--:|--:|
| 1, a case unpacks `settings` | 3.67 (3 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 2, the same, and the test takes `**config` | 2.67 (2 · 3 · 3) | no fault (3 of 3) | 1.67 (1 · 2 · 2) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) |
| 3, two cases unpack `on` and `off` | 3.67 (3 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |

Each rater found that the three versions differ only in the words of `run.py` (3 of 3). So each rater knew which change it scored. In oxitest, seeds 1 and 3 are the same code, as the prompt wrote them, so their scores are one measurement (3 of 3).

The strong and the weak points, as the raters wrote them. A ✓ marks a claim that [the probes](https://github.com/kalonji-tools/purba/blob/d24ccf20/prototypes/1015-form/rating-1568/ratings/redteam.txt) confirm.

- **drop + note**: on seed 2 it is the only version that says why `**config` takes no key, and it keeps the two changes of "add or drop" (3 of 3).
- **add or drop**: it quotes the text to drop, and "drop" passes in one step (3 of 3) ✓. On seed 2 it does not say why `**config` takes no key (3 of 3).
- **bare**: its template `case(test_config, )` is empty, and it does not say that the test takes no input (3 of 3). Followed as it reads, the case passes, and `TESTING` is gone (raters 2 and 3) ✓.

Why no version reached 5:

- No line names the key `TESTING` (3 of 3). The runner reads the case from its source, as [selection does on `main`, L117-L119](https://github.com/kalonji-tools/purba/blob/05ba4aef/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md?plain=1#L117-L119).
- "add each input" alone leads to a second refusal, `name each input, as case(test_config, TESTING=…)` (3 of 3) ✓.
- On seed 3, "drop" in both cases leads to `[same-inputs] … give it inputs of its own, or remove it` (rater 1) ✓.
- A case that gives no input, of a test that takes no input, passes with no line (rater 3) ✓. `main` passes it too, as [the probe on this issue](https://github.com/kalonji-tools/purba/issues/1568#issuecomment-7767204058) shows.

[The README](https://github.com/kalonji-tools/purba/blob/d24ccf20/prototypes/1015-form/rating-1568/README.md) lists each point, with the raters who named it.

Unchecked: no seed unpacks by both `*` and `**`, and in the runner such a case says `with **`, where `main` says `with * and **` ✓.

## What comes next

The person picks "drop + note", and ships it as rated: a test that takes an input keeps the words of `main`. The four reasons above go in the Downside of the record of a case, and no issue of their own. A pull request makes `main` print these words, checks them in `tests/case_refused.bats`, and writes them in the record of a case.

Assisted-by: Claude:claude-opus-5-5
