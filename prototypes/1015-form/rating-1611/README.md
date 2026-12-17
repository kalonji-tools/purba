# The blind rating of a rule that a bool never equals a number, beside Python's own `==`. Never merge.

Three raters, each in a fresh context, scored the form in each of two versions, beside pytest and oxitest.
The two versions run one runner, and the same ported test files.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded two checks, each alone, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

Both versions compare by Python's own operator, and show a failure as `main` does: the `expected` line names the rule of the operator, and a value shows its class only when the two texts are the same.
"bool" also fails an `==` that Python holds when a bool meets a value that is not a bool, at any depth of a list, a tuple or a dict.
Its `why` line names the item and the two classes.
The lines are those of [`ratings/seed.py`](ratings/seed.py); a rater's own edit moves the line numbers.

| version | seed 1, `post_count` returns `True`, and `test_update` checks `count == 1` | seed 2, `SELECT EXISTS(…)` gives `1`, and `test_create` checks `created == True` |
|---|---|---|
| python | passes, exit 0 | passes, exit 0 |
| bool | fails, exit 1: `expected  1`, `reading   True`, `why       a bool is not an int` | fails, exit 1: `expected  True`, `reading   1`, `why       an int is not a bool` |

The tester of seed 1 meant a fail, and the tester of seed 2 meant a pass.
The full ports print the same in both versions: 32 cases pass. So the seven criteria do not apply.

## The scores

Criterion 9, the verdict meant, comes first. Criterion 8 is what the line tells. 5 is best.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
"passes" marks a run with no failure, which gets no score on criterion 8.

| seed · criterion | pytest | oxitest | python | bool |
|---|--:|--:|--:|--:|
| 1 · 9, the verdict meant | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 5.00 (5 · 5 · 5) |
| 1 · 8, what the line tells | passes | passes | passes | 4.33 (5 · 4 · 4) |
| 2 · 9, the verdict meant | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 1.00 (1 · 1 · 1) |
| 2 · 8, what the line tells | passes | passes | passes | 3.33 (3 · 4 · 3) |

Each rater found that the two versions differ only in `FORM.md` L42 and in `run.py` (3 of 3).
So each rater knew which rule it scored.
In oxitest, each rater added a message to each seeded assert, because its strict mode refuses an assert with none (3 of 3).

## Strong and weak points

- **bool.** Strong: it is the only version that fails seed 1, and its `why` line names the clash of a bool and a number (3 of 3). Weak: it fails seed 2, a correct check of a value that sqlite gives as `1` (3 of 3). The line does not say that the check must change, or how (3 of 3), and its `✗` marks the code's fault (raters 1 and 3). The line does not name where the reading came from, `post_count(db)` (3 of 3). `True != 1` fails too, so a check and its opposite fail together (raters 1 and 3). `count >= 1` holds on `True` (rater 3).
- **python.** Strong: seed 2 passes, and each passing line prints its reading, so `count == 1   True` shows to a reader of the passing lines (3 of 3). Weak: seed 1 passes, exit 0 (3 of 3).
- **pytest.** Strong: seed 2 passes (3 of 3), and a failure prints the source around the check (raters 1 and 2). Weak: seed 1 passes, and `-v` prints only `PASSED` (3 of 3).
- **oxitest.** Strong: seed 2 passes. Weak: seed 1 passes, and `-vv` prints a dot for each passing test, so no reading shows (3 of 3).

Rater 1 named a difference in kind, and no weight: the false passes of seed 1 are silent, and the false failure of seed 2 is loud, and is fixed with `== 1`.
Rater 2 named a cost: sqlite has no bool, so each check of a truth value that sqlite gives against `True` fails, and `== 1` says less of what the tester means.

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of [the version "main" of the rating of the undo line with the suggestion](../rating-1575/forms/main); the rules are its `FORM.md`; [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | those of [`../rating-1457/benchmark/`](../rating-1457/benchmark), read in place: loguru's `test_add_option_format.py` and flaskr's `test_blog.py`, in pytest, in oxitest, and in the form that keeps no default; each passes 32 |
| the blind folders | [`ratings/build_blind.sh`](ratings/build_blind.sh); the draw of the letters is [`ratings/KEY.txt`](ratings/KEY.txt) |
| the seeds | [`ratings/seed.py`](ratings/seed.py) applies each seed to the form's port and runs each version |
| the scores | [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`ratings/rater2_scores.md`](ratings/rater2_scores.md), [`ratings/rater3_scores.md`](ratings/rater3_scores.md) |
