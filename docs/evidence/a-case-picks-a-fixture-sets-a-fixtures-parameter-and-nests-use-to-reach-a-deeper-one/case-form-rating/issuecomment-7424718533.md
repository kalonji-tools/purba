## Resolved

**Tune scored above nest on the one task where the two forms differ, and nest scored above tune on reading mistakes, by one rater's point.** A round compares only with itself.

```python
# nest
root = case(test_data_dir, expected="/xdg/site/foo", dirs=use(dirs, uid=use(uid, value=0)))
# tune
root = case(test_data_dir, expected="/xdg/site/foo", tune=[use(uid, value=0)])
```

The prototype is [`proto/case-and-fixtures` at `2c321a56`](https://github.com/kalonji-tools/purba/tree/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430). It is never merged. [Its README](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/README.md) holds the report. Both forms run on the runner of #1429. [`form_b.py`](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/form_b.py) writes tune's `cases.py` and `FORM.md` from nest's.

5 is best. Each cell is the mean of the three raters, then each rater's score.

| criterion | pytest | oxitest | nest | tune |
|---|--:|--:|--:|--:|
| 8, a case sets an input of a fixture that the test does not name | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | **5.00** (5 · 5 · 5) |
| 9, two mistakes in a case: `uid` set twice; a case of the fixture `uid` | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | **5.00** (5 · 5 · 5) | 4.67 (4 · 5 · 5) |

- **Tune is one flat line, and a reader of one case sees the uid** (3 of 3). Nest must name `dirs`, although only `uid` varies.
- **Rater 1 scored tune 4 on criterion 9.** Two values on one line name one line twice (`at test_unix.py:112 and test_unix.py:112`), and the hint for a case of a fixture shows `x=use(…)`, never `tune=[…]`.
- **Criteria 1 to 7 score nest and tune the same.** The porter's two ports are the same files, because the platformdirs test names `uid`.

Each rater's own ranking, by its own weighting:

- rater 1: nest 3.90, tune 3.90, pytest 3.82, oxitest 3.20; it broke the tie toward nest, for the reserved name `tune`
- rater 2: pytest 4.05, tune 3.85, nest 3.70, oxitest 3.10
- rater 3: tune 3.95, nest 3.85, pytest 3.65, oxitest 3.20

Found against tune, and confirmed by a fresh probe ([`redteam.txt`](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/ratings/redteam.txt)), with no criterion that scores it:

- **A value given by position becomes the tune, and the case passes** ([L165](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/ratings/redteam.txt#L165)). Nest refuses the same line ([L185](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/ratings/redteam.txt#L185)).
- **A test input named `tune` refuses the whole file** ([L150](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/ratings/redteam.txt#L150)).
- **A failure's inputs line leaves the tune out** ([L91](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/ratings/redteam.txt#L91)). Under nest it shows `dirs=use(dirs, uid=…)`, which hides the value too ([L65](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/ratings/redteam.txt#L65)).

The first two follow from where `tune` sits: before `*args: P.args`, because pyright and ty each refuse a keyword after it ([probe](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/probes-b/kwonly_after_args.py)).

The rating:

- the prompts: [rater](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/ratings/RATER_PROMPT.md), [form porter](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/ratings/PORTER_PROMPT_form.md), [oxitest porter](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/ratings/PORTER_PROMPT_oxitest.md)
- the scores: [rater 1](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/ratings/rater2_scores.md), [rater 3](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/ratings/rater3_scores.md), [the letters](https://github.com/kalonji-tools/purba/blob/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/ratings/KEY.txt)
- the ported tests: [`benchmark/`](https://github.com/kalonji-tools/purba/tree/2c321a562018b3dd3e98b2139dd34c0448586135/prototypes/1015-form/rating-1430/benchmark); the second real test is platformdirs' [`test_place_file_with_use_site_for_root_keeps_site_dir_readable`](https://github.com/tox-dev/platformdirs/blob/ce1f58f8d95607244e66ba21531e47fe5bcb7db1/tests/test_unix.py#L2391-L2406), whose cases set the input of its fixture `uid`

Runs: CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, platformdirs at `ce1f58f8`, pyright 1.1.414 and ty 1.1.0.

Unmeasured: a real test that reaches a fixture it does not name. Neither real test does, so only the raters' own added test (criterion 8) rates the rule that the two forms differ in.
