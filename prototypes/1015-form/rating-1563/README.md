# The blind rating of a refusal of a stock that names each of its faults, and of an exact way out. Never merge.

Three raters, each in a fresh context, scored the form in each of four versions.
The four versions run the runner of the version "both" of [the rating of the lines of a stock](../rating-1551/forms/both), and the same ported test files.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded five faults in flaskr's port, each alone, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

"each" and "exact" each change "main" in one thing, and "both" makes the two changes. "main" prints the words of `main`. The lines are those of a rater's own edit of the port; `…` stands for `tests/flaskr/test_blog.py`.

| version | seed 1, `App` also subclasses `Checkpoints` | seed 2, `App` subclasses `Samples` alone | seed 3, `discard` spelled `dicard` | seed 4, `App.sample` yields, and no `discard` | seed 5, seeds 2 and 3 |
|---|---|---|---|---|---|
| main | `App at …:22 subclasses Samples and Checkpoints: drop one of them` | `[stock-without-fingerprints] App at …:22 subclasses Samples and no Fingerprints: add Fingerprints and def fingerprint(self, value, /)` | `App at …:22 lacks discard of Samples: add def discard(self, value, /)` | the line of the lacked `discard` | the line of seed 2 |
| each | the same as main | the same as main | the same as main | the line of the lacked `discard`, and under it `App.sample yields at …:37: return the value, and undo it in discard` | the line of seed 2, and under it the line of seed 3 |
| exact | `…: drop Checkpoints, as App has no method of it` | `…: add Fingerprints` | `…: rename dicard at …:39 to discard` | the same as main | the line of seed 2 |
| both | the same as exact | the same as exact | the same as exact | the same as each | the line of seed 2, and under it the line of seed 3 |

In "main" and "exact", the rules sheet says that a refusal of a stock names only its first fault. In each version, it says that a stock subclasses `Samples` or `Checkpoints`, and that each stock with no `Fingerprints` is refused.

## The scores

The only criterion is criterion 8, what the line tells, scored on each seed. 5 is best.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
No seed is a fault in pytest or in oxitest, so the raters scored neither (3 of 3): each has a plain fixture `app`, and no class of a stock.

| seed | main | each | exact | both |
|---|--:|--:|--:|--:|
| 1, `App` also subclasses `Checkpoints` | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 2, `App` subclasses `Samples` alone, and keeps `def fingerprint` | 3.33 (3 · 4 · 3) | 3.33 (3 · 4 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 3, `App` spells `discard` as `dicard` | 2.67 (2 · 3 · 3) | 2.67 (2 · 3 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 4, `App.sample` yields, as pytest's fixture does, and `App` has no `discard` | 2.00 (2 · 2 · 2) | 5.00 (5 · 5 · 5) | 2.00 (2 · 2 · 2) | 5.00 (5 · 5 · 5) |
| 5, the changes of seeds 2 and 3 | 1.67 (1 · 2 · 2) | 2.67 (2 · 3 · 3) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) |

Each rater found with `diff` that the four versions differ only in one line of `run.py` and one sentence of `FORM.md` (3 of 3).
So each rater knew which change it scored.

## The strong and the weak points of each version

A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/redteam.txt`](ratings/redteam.txt)).

**main:**

- Strong: each line names the stock and the line of its class (3 of 3).
- Weak: a refusal names only its first fault, and no line says that more follow (raters 2 and 3) ✓. On seed 4, the line names the lacked `discard` and hides the `yield`, and on seed 5 it hides `dicard`, so each takes a second run (3 of 3). On seed 1, "drop one of them" does not say which base, and dropping `Samples` gives a line that adds a method of `Checkpoints` (3 of 3) ✓. On seed 2, the way out asks for a `def fingerprint` that the class has at line 44 (3 of 3). On seed 3, an empty `discard` beside `dicard` follows the way out, and the run passes 32 with exit 0 (raters 1 and 2) ✓.

**each:**

- Strong: each fault shows in one run. On seed 4, the lines name the `yield`, its line, and where the code after it goes (3 of 3).
- Weak: on seeds 1, 2, 3 and 5, the ways out are those of "main" (3 of 3). On seed 4, the line of the lacked `discard` comes before the line of the `yield`, its cause (raters 2 and 3) ✓.

**exact:**

- Strong: each line that it prints says what to change: the base to drop and why, `add Fingerprints` alone, and the misspelled `dicard` with its line (3 of 3).
- Weak: a refusal names only its first fault, and no line says that more follow (raters 2 and 3) ✓. On seed 4, the line hides the `yield`, and on seed 5 it hides `dicard`, so each takes a second run (3 of 3).

**both:**

- Strong: each fault shows in one run, each with what to change (3 of 3). No rater found a weak point that is not in the other versions too.
- Weak: on seed 4, the line of the lacked `discard` comes before the line of the `yield` (3 of 3) ✓.

## Faults of this runner, not of a version

No fresh probe checked these, unless marked.

- Each refusal of a stock prints once under each case that takes the stock, 12 times in each run, and 24 times with two faults (3 of 3) ✓.
- The way out that renames looks only at the functions that are no method of a base, as the spec says. So a stock that subclasses `Checkpoints` and keeps `sample` and `discard` gets three lines that add a method, and none that renames (rater 3) ✓.
- A stock that has each method of its base passes, even beside a method whose name is near one of them: an empty `discard` beside `dicard` passes 32 with exit 0 (rater 1) ✓.
- A test with one case prints `! refused:` and `so none of its 1 case(s) runs`, and a test with more cases prints a line for each case (rater 3). Rater 1 found `1 case(s)` awkward.
- The raters' edit of seed 4 keeps the `yield` on line 37. [`ratings/seed.py`](ratings/seed.py) also adds an import, so it prints lines 23 and 38.

## How it ran

| what | where |
|---|---|
| the form | the runner, the rules and the `cases.py` of [`../rating-1551/forms/both/`](../rating-1551/forms/both); [`rules/derive.py`](rules/derive.py) replaces its `stock_fault` with one that gives each fault or the first, and the exact way out or `main`'s, and writes each version into [`forms/`](forms) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | those of [`../rating-1457/benchmark/`](../rating-1457/benchmark), read in place: loguru's `test_add_option_format.py` and flaskr's `test_blog.py`, in pytest, in oxitest, and in the form that keeps no default; each passes 32 |
| the seeds | [`ratings/seed.py`](ratings/seed.py) applies each seed to the form's port and runs each version |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
