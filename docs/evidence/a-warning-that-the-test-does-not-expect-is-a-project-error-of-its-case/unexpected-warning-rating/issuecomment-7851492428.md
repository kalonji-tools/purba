## Resolved

**Three blind raters scored the two versions of the form beside pytest and oxitest. Neither version fails a seed: both exit 0, where pytest and oxitest fail each seed. "main" prints nothing on seed 1 (1.00) and Python's line on stderr on seed 2 (2.67). "unexpected-warning" names each new warning on both seeds (2.33), but inside the `⚠ suppressed` line of the suppression that click's own deprecation forced on the port. The pick between them belongs to [Does a warning that the test does not expect fail its case?](https://github.com/kalonji-tools/purba/issues/1603).**

"main" keeps Python's default filters, and Python prints a warning that the test does not expect on stderr, above the lines of its case. "unexpected-warning" shows every category, and makes such a warning a project error of its case, `[unexpected-warning]`, which a test can suppress with a reason.

Click deprecates `isolated_filesystem` itself, so the port of "unexpected-warning" suppresses the check on both tests, and that suppression covers each seed's warning too. pytest runs under click's and loguru's own `filterwarnings = ["error"]`, which the person picked before the raters ran.

The rating is [`proto/1631-unexpected-warning` at `ec4598d4`](https://github.com/kalonji-tools/purba/tree/ec4598d4/prototypes/1015-form/rating-1631): [the README](https://github.com/kalonji-tools/purba/blob/ec4598d4/prototypes/1015-form/rating-1631/README.md), [the probes](https://github.com/kalonji-tools/purba/blob/ec4598d4/prototypes/1015-form/rating-1631/probes/output.txt), [the ports](https://github.com/kalonji-tools/purba/tree/ec4598d4/prototypes/1015-form/rating-1631/ports), [the prompt](https://github.com/kalonji-tools/purba/blob/ec4598d4/prototypes/1015-form/rating-1631/ratings/RATER_PROMPT.md), [the seeds](https://github.com/kalonji-tools/purba/blob/ec4598d4/prototypes/1015-form/rating-1631/ratings/seed.py), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/ec4598d4/prototypes/1015-form/rating-1631/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/ec4598d4/prototypes/1015-form/rating-1631/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/ec4598d4/prototypes/1015-form/rating-1631/ratings/rater3_scores.md).

| criterion | pytest | oxitest | main | unexpected-warning |
|---|--:|--:|--:|--:|
| 8, seed 1, a `temp_dir` also gives a `DeprecationWarning` | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 1.00 (1 · 1 · 1) | 2.33 (2 · 3 · 2) |
| 8, seed 2, each call also gives a `RuntimeWarning` | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 2.67 (3 · 2 · 3) | 2.33 (2 · 3 · 2) |
| 1, readability | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |
| 2, clarity | 3.67 (3 · 4 · 4) | 5.00 (5 · 5 · 5) | 3.67 (4 · 4 · 3) | 3.67 (4 · 4 · 3) |
| 3, ease of use | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.67 (3 · 3 · 2) |
| 4, complexity for the tester | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 5, complexity of the implementation | 3.33 (4 · 3 · 3) | 2.67 (3 · 3 · 2) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 6, minimum working test | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.67 (4 · 3 · 4) | 3.00 (3 · 3 · 3) |
| 7, fidelity | the reference | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |

Each cell is the mean of the three raters, then each rater's score. 5 is best; on criteria 4 and 5, 5 is simplest. Criterion 8 is scored on the printed lines, whatever the exit code.

**Strong and weak points.**

- **unexpected-warning.** Strong: every warning shows, with the line of the test that led to it (3 of 3). A new click test with no suppression is refused with a line that names its fix (3 of 3). loguru's file fails on any warning with no setting (3 of 3). Weak: one suppression covers every warning of the test, so both seeds pass with exit 0, under a reason written for the old warning (3 of 3). The test now needs click's warning: when click stops warning, the suppression is a project error, where the original passes (3 of 3).
- **main.** Strong: named cases with keyword inputs, and a failure's `expected`, `reading` and `why` (3 of 3). Weak: seed 1 prints nothing (3 of 3). Seed 2 prints Python's line on stderr with exit 0, and says nothing of what to change (3 of 3). Both files lose the projects' `filterwarnings = ["error"]` (3 of 3).
- **pytest.** Strong: the shortest files; both seeds fail and show the ignore mark that the new message escapes (3 of 3). Weak: the fixtures are out of sight of the test files (3 of 3); each seed's trace prints the docstring of `isolated_filesystem` (3 of 3).
- **oxitest.** Strong: the most faithful port; both seeds fail; each assert states its intent (3 of 3). Weak: `fx.click.runner` is `Any` to both checkers (3 of 3); with no warnings setting, the port carries a decorator of its own, and loguru's file passes a warning with exit 0 (3 of 3).

The README lists what this round chose and the rough edges of the build. Among them: in both forms, a check under a `with` whose undo deletes files fails as "the act raised FileNotFoundError", since the fork that reads a later check alone runs the undo first (3 of 3).

A round compares only with itself.
