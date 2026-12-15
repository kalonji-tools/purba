# The blind rating of the lines of a stock left changed, and of each refusal of a stock. Never merge.

Three raters, each in a fresh context, scored the form in each of four versions, beside pytest and oxitest.
The four versions run one runner, `run.py` of this folder's parent, and the same ported test files.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded eight faults in flaskr's port, each alone, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

"Where" and "way out" each change the sketch in one thing, and "both" makes the two changes. The lines are those of [`ratings/seed.py`](ratings/seed.py); a rater's own edit moves the line numbers.

| version | seed 1, a stock left changed | seeds 2 to 5, a broken class | seeds 6 and 7, a method that is async or yields | seed 8, an async generator method |
|---|---|---|---|---|
| the sketch | `⚠ project error: [stock-left-changed] UsersDb after restore at tests/flaskr/test_blog.py:47: [(1, 'other')] != [(1, 'test')]` | `App subclasses Samples and Checkpoints` | `App.sample is async`, `App.sample yields` | `App.sample is async` |
| where | `… at tests/flaskr/test_blog.py:47`, and under it `expected  [(1, 'test')]` and `reading   [(1, 'other')]` | `App at tests/flaskr/test_blog.py:22 subclasses …` | `App.sample at …:25 is async`, `App.sample yields at …:37` | `App.sample at …:26 is async` |
| way out | the same as the sketch | `…: drop one of them`, `…: add Samples or Checkpoints`, `…: add Fingerprints and def fingerprint(self, value, /)`, `…: add def discard(self, value, /)` | `…: make sample a plain def`, `…: return the value, and undo it in discard` | `App.sample is async and yields: make sample a plain def that returns the value` |
| both | the same as where | where and way out | where and way out | `App.sample at …:26 is async and yields: …` |

In each version, the later case that takes the stock gives `⊘ test_update  blocked: test_create (tests/flaskr/test_blog.py:171) left UsersDb changed`.
The runner refuses a broken stock in the words and the order of `main`'s checks, and prints each refusal under each case that takes the stock.

## The scores

The only criterion is criterion 8, what the line tells, scored on each seed. 5 is best.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
"Not scored" marks a seed that the spec does not score in pytest or oxitest.

| seed | pytest | oxitest | the sketch | where | way out | both |
|---|--:|--:|--:|--:|--:|--:|
| 1, a case leaves a stock changed | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 2, `App` also subclasses `Checkpoints` | not scored | not scored | 2.67 (3 · 2 · 3) | 3.00 (3 · 2 · 4) | 3.67 (4 · 3 · 4) | 4.00 (4 · 3 · 5) |
| 3, `App` subclasses `Fingerprints` alone | not scored | not scored | 3.33 (4 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.33 (5 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 4, `App` subclasses `Samples` alone | not scored | not scored | 3.33 (4 · 3 · 3) | 4.00 (4 · 4 · 4) | 3.67 (4 · 4 · 3) | 4.33 (4 · 5 · 4) |
| 5, `App` spells `discard` as `dicard` | not scored | not scored | 3.33 (4 · 3 · 3) | 4.00 (4 · 4 · 4) | 3.67 (4 · 3 · 4) | 4.33 (4 · 4 · 5) |
| 6, `App.sample` is `async` | 2.67 (3 · 3 · 2) | 3.00 (3 · 3 · 3) | 3.33 (4 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.33 (5 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 7, `App.sample` yields | not scored | not scored | 3.00 (3 · 3 · 3) | 3.33 (3 · 3 · 4) | 4.33 (5 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 8, `App.sample` is `async` and yields | 2.67 (3 · 3 · 2) | 3.00 (3 · 3 · 3) | 2.33 (3 · 2 · 2) | 2.67 (3 · 2 · 3) | 4.00 (5 · 3 · 4) | 4.67 (5 · 4 · 5) |

In pytest and oxitest, seed 1 is a fixture `users` that deletes, after the test, each row above the largest id that it kept (3 of 3). Seeds 6 and 8 make the fixture `app` an `async def`, and one that yields.
Each rater found with `diff` that the four versions differ only in the words of `run.py` (3 of 3).
So each rater knew which change it scored.

## The strong and the weak points of each version

A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/redteam.txt`](ratings/redteam.txt)).

**The sketch:**

- Strong: each line names the stock, and the method or the base at fault. On seed 1, the line names the case, the line of `restore` and the two fingerprints, and the blocked line names the case that changed the stock (3 of 3).
- Weak: no refusal gives a location, and none says what to change (3 of 3). On seed 1, the two values carry no labels (3 of 3). On seed 8, the line hides the `yield`, so a second run refuses it (3 of 3).

**Where:**

- Strong: each refusal gives the line of the `class`, of the `def` or of the `yield`, and each rater found the line numbers right (3 of 3). On seed 1, the values sit on two lines, labelled `expected` and `reading` (3 of 3).
- Weak: no refusal says what to change (3 of 3). On seed 8, the line hides the `yield` (3 of 3). On seed 7, the line does not say where the code after the `yield` goes (raters 1 and 2).

**Way out:**

- Strong: on seed 7, the line says where the code after the `yield` goes, and on seed 8 it names both faults (3 of 3).
- Weak: no refusal gives a location (3 of 3). On seed 1, the two values carry no labels (3 of 3).

**Both:**

- Strong: each refusal gives a location and what to change, seed 8 names both faults, and seed 1 labels its values (3 of 3).
- Weak: on seed 4, the way out asks for a `def fingerprint` that the class already has ✓ (3 of 3). On seed 5, the line names `discard`, and not the misspelled `dicard` (3 of 3). On seed 2, "drop one of them" does not say which (raters 1 and 2). On seed 8, the line does not say where the code after the `yield` goes, which seed 7 does (rater 2).

**pytest:**

- Strong: the first error of seeds 6 and 8 names the fixture and the cause, and links to its page (3 of 3).
- Weak: seed 1 passes with exit 0, and the database keeps `(1, 'other')` (3 of 3). After the first error, each of the other 11 tests fails on pytest's own `assert not self._finalizers` (3 of 3). Seeds 6 and 8 print the same output (3 of 3).

**oxitest:**

- Strong: each error of seeds 6 and 8 names both fixtures, `client` and `app` (3 of 3).
- Weak: seed 1 passes with exit 0 (3 of 3). No error gives a location, and its hint points at an exception that is not there (3 of 3). Seed 6 prints a `RuntimeWarning` from oxitest's own code (3 of 3).

## Faults of this runner and this kit, not of a version

No fresh probe checked these, unless marked.

- The rules sheet is older than the runner. It says that a stock subclasses `Samples`, `Checkpoints` "or both" ✓, and the runner refuses both, as `main` does. Raters 1 and 2 scored seed 2 lower for it. Its table gives `stock-without-fingerprints` to a `Checkpoints` stock alone ✓, and the runner gives it to a `Samples` stock too, as `main` does.
- The runner gives one fault of a stock in each run, and a lacked method comes before a method that yields ✓. So a port that deletes `discard` and yields in `sample` prints only `lacks discard`, in each version ✓ (raters 2 and 3). `main`'s kit checks in the same order. The rules sheet says that a refusal names every fault at once ✓.
- Each refusal of a stock prints once under each case that takes the stock, 12 times in each run of seeds 2 to 8 (3 of 3).
- No line of seed 1 names the line of the case that changed the stock (rater 3).
- The notes of the oxitest port name `tests/__fixtures__.py`, where the files sit under `tests/flaskr/` and `tests/loguru/` (3 of 3), as earlier ratings found too.
- Seed 1 writes a database under `/tmp`, and each rater removed the files that its own runs made (3 of 3).

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of this folder's parent at this commit: the runner refuses a broken stock in the words and the order of `main`'s checks, and a stock left changed is a project error under its case, in `main`'s words; the rules are [`../rating-1548/forms/sketch/FORM.md`](../rating-1548/forms/sketch/FORM.md); [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | those of [`../rating-1457/benchmark/`](../rating-1457/benchmark), read in place: loguru's `test_add_option_format.py` and flaskr's `test_blog.py`, in pytest, in oxitest, and in the form that keeps no default; each passes 32 |
| the seeds | [`ratings/seed.py`](ratings/seed.py) applies each seed to the form's port and runs each version; seed 1 pastes [`ratings/PASTE_stock.py`](ratings/PASTE_stock.py) |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
