# The blind rating of the line of a key that a case gives to a test that takes no input. Never merge.

Three raters, each in a fresh context, scored the form in each of three versions, beside pytest and oxitest.
The three versions run one runner and the same ported test files.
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

## The scores

The only criterion is criterion 8, what the line tells, scored on each seed. 5 is best.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| seed | pytest | oxitest | bare | says none | says add |
|---|--:|--:|--:|--:|--:|
| 1, a case gives `testing` | 3.33 (3 · 4 · 3) | 2.33 (2 · 3 · 2) | 3.67 (3 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 2, a case gives `testing` and `expected` | 2.33 (2 · 3 · 2) | 2.00 (2 · 2 · 2) | 3.67 (3 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 3, a case gives `TESTING` to a test that takes `**config` | 2.00 (2 · 2 · 2) | 1 (1 · no fault · no fault) | 2.33 (2 · 2 · 3) | 3.00 (3 · 3 · 3) | 3.33 (3 · 3 · 4) |

In pytest, each seed is a `parametrize` of the same names (3 of 3). In oxitest, each seed is a case of a frozen dataclass in `@oxi.parametrize`. Raters 1 and 3 scored the run with one case, which strict mode stops at `single-case-parametrize` ✓. Rater 2 scored a run with two cases, where Python's `TypeError` names the first key. With two cases, `**config` takes `TESTING`, and seed 3 has no fault (raters 2 and 3, and rater 1's probe).
Each rater found with `diff` that the three versions differ only in the words of `run.py` ✓ (3 of 3).
So each rater knew which change it scored.

## The strong and the weak points of each version

A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.py`](ratings/redteam.py), [`ratings/redteam.txt`](ratings/redteam.txt)).

**Each version:**

- Strong: the line names the case, its line, the key and the test, and only that case is refused, so the other 33 run (3 of 3). A case with two keys gets a line for each key in one run (3 of 3).
- Weak: no line of seed 3 says that `**config` takes no input that a case gives (3 of 3).

**Bare:**

- Weak: no line says why the key is no input, or what to change (3 of 3). On seed 3 the line reads as false beside `def test_config(**config)` (raters 2 and 3).

**Says none:**

- Strong: the line says why the key is no input (3 of 3). On seed 3 it is the only line that hints that the runner counts no input in `**config` (rater 2).
- Weak: it says no change (3 of 3). It repeats on each key of seed 2 (raters 2 and 3). On seed 3 it reads as false beside `def test_config(**config)` (3 of 3).

**Says add:**

- Strong: the line names a change, and on seeds 1 and 2 the change makes the run pass ✓ (3 of 3).
- Weak: it names only one change, and not "drop the key from the case" (3 of 3). After the change, the case passes while the test never reads `testing`, and no line says so ✓ (3 of 3). On seed 3, the change as written, `def test_config(TESTING, **config)`, meets the runner's crash below ✓ (3 of 3).

**pytest:**

- Strong: the line names the file, the test and the key (3 of 3).
- Weak: it names only the first key, so seed 2 takes two runs ✓ (3 of 3). It gives no line and no change (3 of 3). One error in collection stops the whole run ✓ (3 of 3). On seed 3 it does not say why `**config` takes no name of a `parametrize` (3 of 3).

**oxitest:**

- Strong: with two cases, the run continues and prints each case's values (rater 2).
- Weak: with one case, strict mode stops the whole run at `single-case-parametrize`, and no line names the key ✓ (3 of 3). With two cases, the `TypeError` points into oxitest's own code, and names only the first key (3 of 3). `**config` takes `TESTING` with no line (3 of 3).

## Faults of this runner and this kit, not of a version

- **A test with `*args` or `**kwargs` that runs crashes the runner** ✓ (3 of 3): `✗ testing_on › runner … KeyError: 'config'`, and the count says `1 failed`. `Shape.params` gives `*args` and `**kwargs` no input in each version, and `given_of` still reads them from the signature. The runner of [the rating of the lines of a case](../rating-1554/forms/both/run.py) refused such a test before any case; each version here drops that refusal, so that seed 3 reaches the line of its key. The rules sheet has no rule of `*args` or `**kwargs` (3 of 3).
- The runner does not report an input that the test never reads ✓ (3 of 3).
- The rules sheet says that a refused case prints `python run.py --seed N file` ✓, and no refused case of the three seeds prints it ✓ (rater 3).
- The runner prints each fault of a case on a line of its own.

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of [the version "both" of the rating of the lines of a case](../rating-1554/forms/both), with its rules sheet, where `*args` and `**kwargs` take no input, a test may have them, and the rules sheet no longer says that a misspelled or missing input gets a hint; [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | those of [`../rating-1457/benchmark/`](../rating-1457/benchmark), read in place, and flaskr's `test_factory.py` at flask 3.1.2 in [`benchmark/`](benchmark): the original in pytest, and a port into the form and into oxitest by a fresh context that read only the rules sheet and the oxitest port's fixtures; each version passes 34 |
| the seeds | [`ratings/seed.py`](ratings/seed.py) applies each seed to the form's port and runs each version |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
