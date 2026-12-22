## Resolved

**"drop + note" holds the top mean on criterion 8: 5.00 on each of the three seeds, and each rater gave each seed 5. "add or drop" holds 5.00 on seeds 1 and 2, and 4.00 on seed 3. "says add" holds 4.00, 4.00 and 3.00. "says none", the words of `main`, holds 3.67, 3.67 and 2.67, and "bare" holds 3.33, 3.33 and 2.33.** The five versions run one runner and one port. They differ only in the end of the line of a key that a case gives to a test that takes no input.

The rating is [`proto/1569-drop-key-kwargs-note` at `9ccdac84`](https://github.com/kalonji-tools/purba/tree/9ccdac84/prototypes/1015-form/rating-1569): [the prompt](https://github.com/kalonji-tools/purba/blob/9ccdac84/prototypes/1015-form/rating-1569/ratings/RATER_PROMPT.md), [the ported tests](https://github.com/kalonji-tools/purba/tree/9ccdac84/prototypes/1015-form/rating-1566/benchmark), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/9ccdac84/prototypes/1015-form/rating-1569/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/9ccdac84/prototypes/1015-form/rating-1569/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/9ccdac84/prototypes/1015-form/rating-1569/ratings/rater3_scores.md).

A round compares only with itself.

5 is best. Each cell is the mean of the three raters, then each rater's score.

| seed | pytest | oxitest | bare | says none | says add | add or drop | drop + note |
|---|--:|--:|--:|--:|--:|--:|--:|
| 1, a case gives `testing` | 3.00 (3 · 3 · 3) | 2.67 (3 · 2 · 3) | 3.33 (3 · 3 · 4) | 3.67 (4 · 3 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 2, a case gives `testing` and `expected` | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) | 3.33 (3 · 3 · 4) | 3.67 (4 · 3 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 3, a case gives `TESTING` to a test that takes `**config` | 2.00 (2 · 2 · 2) | no fault (3 of 3) | 2.33 (2 · 2 · 3) | 2.67 (2 · 2 · 4) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |

Each rater found that the five versions differ only in the words of `run.py` (3 of 3). So each rater knew which change it scored.

The strong and the weak points, as the raters wrote them. A ✓ marks a claim that [the probes](https://github.com/kalonji-tools/purba/blob/9ccdac84/prototypes/1015-form/rating-1569/ratings/redteam.txt) confirm.

- **drop + note**: on seed 3 it is the only version that says why `**config` takes no key, and it keeps the two changes of "add or drop" (3 of 3). The note shows only where the test takes no named input: with `def test_config(debug, **config)`, the line ends `test_config takes debug` (rater 1) ✓.
- **add or drop**: each of its two changes makes the run pass (3 of 3) ✓. On seed 3 it does not say why `**config` takes no key (3 of 3).
- **says add**: it names one change, which makes the run pass ✓, and not "drop the key" (3 of 3). After the change, the case passes while the test never reads the input (raters 1 and 3) ✓.
- **says none**: it says why the key is no input (raters 1 and 2), and no change (3 of 3). On seed 3 it reads as false beside `def test_config(**config)` (raters 1 and 2).
- **bare**: no line says what to change (3 of 3). On seed 3 it reads as false beside `def test_config(**config)` (raters 2 and 3).

Faults of the runner, not of a version: it does not report an input that the test never reads (raters 1 and 3) ✓. A test that takes `*args` or `**kwargs` and runs no longer crashes it ✓. [The README](https://github.com/kalonji-tools/purba/blob/9ccdac84/prototypes/1015-form/rating-1569/README.md) lists each point, with the raters who named it.

Unchecked: no seed gives a key to a test that takes `*args` alone, so only a probe shows that note ✓.

## What comes next

The person picks "drop + note", and ships it as rated: a test that takes an input keeps the words of `main`. The pick also answers [How do raters who know nothing of the design score the line of a key that a case gives to a test that takes no input?](https://github.com/kalonji-tools/purba/issues/1566), whose three versions this rating rated again. [Give the way out that a blind rating picked for a key that a case gives to a test that takes no input](https://github.com/kalonji-tools/purba/issues/1571) makes `main` print these words, and rewrites the record of a case, which waits on #1566.

Assisted-by: Claude:claude-opus-5-5
