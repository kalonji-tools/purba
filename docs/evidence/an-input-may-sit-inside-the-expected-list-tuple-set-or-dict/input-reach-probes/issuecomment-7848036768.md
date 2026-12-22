## Resolved

**Three blind raters scored the two versions of the form beside pytest and oxitest. Every version fails each of the two seeds, with exit 1. The two versions tie on seed 1 (5.00), and differ most on the check of the dict: "containers" keeps the original's one check, and "main" splits it into three. "containers" scores higher on fidelity (5.00 against 4.00), readability and clarity (4.00 against 3.33), and complexity for the tester (3.00 against 2.00). The pick between them belongs to [May the expected value of a comparison hold an input inside a list, tuple, set or dict?](https://github.com/kalonji-tools/purba/issues/1602).**

In "main", an input sits on the expected side only alone; `== {"default": "2", "range": expect}` is refused. In "containers", an input may sit at any depth of a list, a tuple, a set or a dict, and each case gives it a literal.

The rating is [`proto/1627-input-in-container` at `9826be00`](https://github.com/kalonji-tools/purba/tree/9826be00/prototypes/1015-form/rating-1627): [the README](https://github.com/kalonji-tools/purba/blob/9826be00/prototypes/1015-form/rating-1627/README.md), [the probes](https://github.com/kalonji-tools/purba/blob/9826be00/prototypes/1015-form/rating-1627/probes/output.txt), [the prompt](https://github.com/kalonji-tools/purba/blob/9826be00/prototypes/1015-form/rating-1627/ratings/RATER_PROMPT.md), [the seeds](https://github.com/kalonji-tools/purba/blob/9826be00/prototypes/1015-form/rating-1627/ratings/seed.py), [the ports](https://github.com/kalonji-tools/purba/tree/9826be00/prototypes/1015-form/rating-1627/ports), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/9826be00/prototypes/1015-form/rating-1627/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/9826be00/prototypes/1015-form/rating-1627/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/9826be00/prototypes/1015-form/rating-1627/ratings/rater3_scores.md).

| criterion | pytest | oxitest | main | containers |
|---|--:|--:|--:|--:|
| 3, ease of use | 4.00 (4 · 4 · 4) | 3.67 (4 · 4 · 3) | 3.67 (3 · 4 · 4) | 4.33 (4 · 5 · 4) |
| 8, seed 1, a range with no maximum shows `x>1` | 4.00 (4 · 4 · 4) | 4.33 (5 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 8, seed 2, an option that is not required shows `required` | 4.67 (4 · 5 · 5) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.33 (4 · 4 · 5) |
| 1, readability | 4.67 (5 · 5 · 4) | 3.67 (4 · 4 · 3) | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) |
| 2, clarity | 4.00 (4 · 4 · 4) | 4.67 (4 · 5 · 5) | 3.33 (3 · 4 · 3) | 4.00 (4 · 4 · 4) |
| 4, complexity for the tester | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 3.00 (3 · 3 · 3) |
| 5, complexity of the implementation | 3.00 (2 · 3 · 4) | 2.33 (2 · 2 · 3) | 2.67 (4 · 2 · 2) | 2.67 (4 · 2 · 2) |
| 6, minimum working test | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 7, fidelity | the reference | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |

Each cell is the mean of the three raters, then each rater's score. 5 is best; on criteria 4 and 5, 5 is simplest. Each criterion judges click's test alone, where the ports of the two versions differ.

**Strong and weak points.**

- **main.** Strong: seed 1 names the key that failed and the first character that differs (3 of 3). Weak: the rule splits the one dict check into three checks, which hide that the dict is equal (3 of 3). Seed 2 shows the extra key and not its value (raters 2 and 3). The rule refuses the natural check that a tester adds (rater 2).
- **containers.** Strong: the body keeps both checks of the original (3 of 3). Seed 1 shows both dicts and the key that differs, and seed 2 shows the extra key with its value (3 of 3). Weak: a `cast` that the type checkers asked for adds noise (3 of 3). The `why` line of seed 2 quotes each key twice (3 of 3).
- **pytest.** Strong: the shortest file, with one concept (3 of 3). Weak: both type checkers flag `get_help_record(context)[1]`, its ids read `type2-x>=1`, and its diff is cut (3 of 3).
- **oxitest.** Strong: named cases, a message on each check, and both type checkers clean (3 of 3). Weak: the diff has no legend, and its `-` marks the reading, the reverse of pytest's (3 of 3); one assert with no message stops the whole run with exit 3 (3 of 3).

**A rough edge of the build touched "main".** Its rules sheet keeps, at `FORM.md` L166, the example `assert library.members == [name]`, which its own runner refuses (rater 2). Each rater scored "main" 2 on complexity for the tester; raters 1 and 3 did not meet the example. The README lists the other rough edges, and what this round chose.

A round compares only with itself.
