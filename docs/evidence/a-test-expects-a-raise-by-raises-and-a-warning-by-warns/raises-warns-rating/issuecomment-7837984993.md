## Resolved

**Three blind raters scored the two versions of the form beside pytest and oxitest. Every version fails each of the four seeds, with exit 1. The two versions differ most on seed 3, where click's warning stops: "pieces" says that the statement did not warn (4.67), and "main" reads `0 >= 1`, then an `IndexError` (3.00). The pick between them belongs to [What form do `raises` and `warns` take when they join the kit?](https://github.com/kalonji-tools/purba/issues/1600).**

"pieces" expects a raise by `with raises(E, match=…)` and a warning by `with warns(W, match=…)`. "main" expects a raise by a `try` of one path and a warning by `catch_warnings(record=True)`, as `main` has it.

The rating is [`proto/1616-raises-warns` at `07c753fe`](https://github.com/kalonji-tools/purba/tree/07c753fe/prototypes/1015-form/rating-1616): [the README](https://github.com/kalonji-tools/purba/blob/07c753fe/prototypes/1015-form/rating-1616/README.md), [the probes](https://github.com/kalonji-tools/purba/blob/07c753fe/prototypes/1015-form/rating-1616/probes/output.txt), [the prompt](https://github.com/kalonji-tools/purba/blob/07c753fe/prototypes/1015-form/rating-1616/ratings/RATER_PROMPT.md), [the seeds](https://github.com/kalonji-tools/purba/blob/07c753fe/prototypes/1015-form/rating-1616/ratings/seed.py), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/07c753fe/prototypes/1015-form/rating-1616/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/07c753fe/prototypes/1015-form/rating-1616/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/07c753fe/prototypes/1015-form/rating-1616/ratings/rater3_scores.md).

| criterion | pytest | oxitest | pieces | main |
|---|--:|--:|--:|--:|
| 8, seed 1, loguru accepts the built-in `format()` | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 4.33 (4 · 4 · 5) | 4.33 (4 · 5 · 4) |
| 8, seed 2, the error of a markup says another message | 3.67 (4 · 3 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 8, seed 3, click's warning stops | 4.67 (5 · 4 · 5) | 3.67 (4 · 3 · 4) | 4.67 (5 · 4 · 5) | 3.00 (3 · 3 · 3) |
| 8, seed 4, click's warning says another message | 4.67 (4 · 5 · 5) | 4.00 (4 · 4 · 4) | 4.67 (4 · 5 · 5) | 4.33 (4 · 4 · 5) |
| 1, readability | 4.67 (4 · 5 · 5) | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) | 3.33 (3 · 4 · 3) |
| 2, clarity | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |
| 3, ease of use | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |
| 4, complexity for the tester | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.33 (2 · 2 · 3) | 2.00 (2 · 2 · 2) |
| 5, complexity of the implementation | 3.67 (4 · 5 · 2) | 2.33 (3 · 3 · 1) | 2.67 (2 · 2 · 4) | 2.67 (2 · 2 · 4) |
| 6, minimum working test | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 4.67 (4 · 5 · 5) | 3.33 (3 · 4 · 3) |
| 7, fidelity | the reference | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |

Each cell is the mean of the three raters, then each rater's score. 5 is best; on criteria 4 and 5, 5 is simplest. Rater 1's report gave no score on criterion 6; asked for that row alone, it scored it from its own counts.

**Strong and weak points.**

- **pieces.** Strong: its lines of a raise and of a warning name the expectation and what came (3 of 3). The rater's additions brought no new finding of either type checker (3 of 3). Its smallest tests are as short as pytest's (3 of 3). Weak: the line of seed 1 shows the `with`, not the call that did not raise (raters 1 and 2). A `raises` of the type alone, as the original has, is refused (rater 2), and the form forces a `match=` that the original `test_invalid_format` lacks (rater 3).
- **main.** Strong: seed 2 prints `expected`, `reading`, the first character that differs, and the inputs (3 of 3). Seed 1 names the call that did not raise (3 of 3). Weak: seed 3 never says "warning", and an `IndexError` follows (3 of 3). The click port checks no category, and reads only the first warning (3 of 3). `got = None` before a `try` costs lines and a finding of each type checker (3 of 3). `seen[0].category is UserWarning` is refused (raters 1 and 3).
- **pytest.** Strong: the easiest to extend (3 of 3). Weak: the diff of seed 2 has no labels (3 of 3).
- **oxitest.** Strong: the most faithful port, and its assert messages state the intent (3 of 3). Weak: each failure opens in oxitest's own frames (3 of 3), and `Fixture[T]` fails both type checkers on each use (3 of 3).

The README lists what this round chose, among them that "main"'s click port checks `len(seen) >= 1` before it reads `seen[0]`, and the rough edges of the build.

A round compares only with itself.
