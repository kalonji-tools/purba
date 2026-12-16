# The blind rating of five versions of the line of a key that a case gives to a test that takes no input. Never merge.

Three raters, each in a fresh context, scored the form in each of five versions, beside pytest and oxitest.
The five versions run one runner and the same ported test files.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded three faults in the port of flaskr's `test_factory.py`, each alone, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

The versions differ only in the end of the line of a key that a case gives to a test that takes no input. The lines are those of [`ratings/seed.py`](ratings/seed.py); a rater's own edit moves the line number.

| version | seed 1, `testing=True` | seed 2, `testing=True, expected=True` | seed 3, `TESTING=True` to `def test_config(**config)` |
|---|---|---|---|
| bare | `testing_on (line 52) gives testing, which is no input of test_config` | that line, and a second for `expected` | `testing_on (line 52) gives TESTING, which is no input of test_config` |
| says none | `…: test_config takes no input` | each of the two lines ends `…: test_config takes no input` | `…: test_config takes no input` |
| says add | `…: add the input testing to test_config` | `…: add the input testing to test_config`, and `…: add the input expected to test_config` | `…: add the input TESTING to test_config` |
| add or drop | `…: add the input testing to test_config, or drop testing from testing_on` | each of the two lines names its key twice | `…: add the input TESTING to test_config, or drop TESTING from testing_on` |
| drop + note | the line of "add or drop" | the lines of "add or drop" | `…, or drop TESTING from testing_on; **config takes no key of a case` |

## The scores

The only criterion is criterion 8, what the line tells, scored on each seed. 5 is best.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| seed | pytest | oxitest | bare | says none | says add | add or drop | drop + note |
|---|--:|--:|--:|--:|--:|--:|--:|
| 1, a case gives `testing` | 3.00 (3 · 3 · 3) | 2.67 (3 · 2 · 3) | 3.33 (3 · 3 · 4) | 3.67 (4 · 3 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 2, a case gives `testing` and `expected` | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) | 3.33 (3 · 3 · 4) | 3.67 (4 · 3 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 3, a case gives `TESTING` to a test that takes `**config` | 2.00 (2 · 2 · 2) | no fault (3 of 3) | 2.33 (2 · 2 · 3) | 2.67 (2 · 2 · 4) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |

In pytest, each seed is a `parametrize` of the same names (3 of 3). In oxitest, each seed is a `parametrize` with two cases, `testing_on` and `testing_off`, of a frozen dataclass (3 of 3). With two cases, `**config` takes `TESTING`, and seed 3 has no fault ✓ (3 of 3).
Each rater found that the five versions differ only in the words of `run.py` ✓ (3 of 3).
So each rater knew which change it scored.

## The strong and the weak points of each version

A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.py`](ratings/redteam.py), [`ratings/redteam.txt`](ratings/redteam.txt)).

**Each version:**

- Strong: the line names the case, its line, the key and the test, and only that case is refused, so the other 33 run (3 of 3). A case with two keys gets a line for each key in one run (3 of 3).

**Bare:**

- Weak: no line says what to change (3 of 3). On seed 3 the line reads as false beside `def test_config(**config)` (raters 2 and 3).

**Says none:**

- Strong: the line says why the key is no input, so it is no misspelling (raters 1 and 2). On seed 3 it tells that the runner counts no input in `**config` (rater 3).
- Weak: it says no change (3 of 3). On seed 3 it reads as false beside `def test_config(**config)` (raters 1 and 2). It repeats on each key of seed 2 (rater 3).

**Says add:**

- Strong: the line names a change, and the change makes the run pass ✓ (3 of 3).
- Weak: it names only one change, and not "drop the key from the case" (3 of 3). After the change, the case passes while the test never reads the input, and no line says so ✓ (raters 1 and 3). On seed 3 it says nothing of `**config` (3 of 3), and the change keeps a `**config` that no case can fill (rater 2).

**Add or drop:**

- Strong: the line names two changes, and each makes the run pass ✓ (3 of 3).
- Weak: on seed 3 it does not say why `**config` takes no key (3 of 3). After "add", the case passes while the test never reads the input ✓ (raters 1 and 3), and on seed 3 the `**config` stays, though no case can fill it (rater 2). On seed 2 both changes repeat on each line (rater 1).

**Drop + note:**

- Strong: on seed 3 it is the only version that says why `**config` takes no key, and it keeps the two changes of "add or drop" (3 of 3). On seeds 1 and 2 it prints the line of "add or drop" (3 of 3).
- Weak: the note shows only where the test takes no named input. With `def test_config(debug, **config)` and `case(test_config, debug=False, TESTING=True)`, the line ends `test_config takes debug`, with no note ✓ (rater 1). The line of seed 3 is long, 172 characters with no indent, and the note comes after the changes (rater 2).

**pytest:**

- Strong: the line names the file, the test and the key (3 of 3).
- Weak: it names only the first key, so seed 2 takes two runs ✓ (3 of 3). It gives no line of the `parametrize` and no change (3 of 3). One error in collection stops the whole run ✓ (3 of 3). On seed 3 it does not say why `**config` takes no name of a `parametrize` (3 of 3). Its short summary cuts the line off (3 of 3).

**oxitest:**

- Strong: it names each case and prints its values (3 of 3).
- Weak: the `TypeError` points into oxitest's own code, and no line names the test file ✓ (3 of 3). It names only the first key, so seed 2 takes two runs (3 of 3). It gives no change (3 of 3). The same fault prints once for each case ✓ (raters 1 and 3). `**config` takes `TESTING` with no line ✓ (3 of 3).

## Faults of this runner and this kit, not of a version

- The runner does not report an input that the test never reads ✓ (raters 1 and 3).
- A test with `*args` or `**kwargs` that runs no longer crashes the runner ✓, as it did in [the rating of the line of a key given to a test that takes no input](../rating-1566/README.md). No rater met a crash.

## How it ran

| what | where |
|---|---|
| the form | `run.py`, `cases.py` and `FORM.md` of [the version "says add" of the rating of the line of a key given to a test that takes no input](../rating-1566/forms/says-add), where `given_of` reads no `*args` and no `**kwargs`, and the rules sheet says that `*args` and `**kwargs` take no key of a case; [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | those of [`../rating-1566/benchmark/`](../rating-1566/benchmark) over [`../rating-1457/benchmark/`](../rating-1457/benchmark), read in place; each version passes 34 |
| the seeds | [`ratings/seed.py`](ratings/seed.py) applies each seed to the form's port and runs each version |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
