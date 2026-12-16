# The blind rating of three versions of the line of a case that unpacks its inputs, of a test that takes no input. Never merge.

Three raters, each in a fresh context, scored the form in each of three versions, beside pytest and oxitest.
The three versions run one runner and the same ported test files.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded three faults in the port of flaskr's `test_factory.py`, each alone, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

The versions differ only in the end of the line of a case that unpacks its inputs, of a test that takes no input. The lines are those of [`ratings/seed.py`](ratings/seed.py); a rater's own edit moves the line number.

| version | seed 1, `**settings` | seed 2, `**settings` to `def test_config(**config)` | seed 3, `**on` and `**off` |
|---|---|---|---|
| bare | `testing_on (line 53) unpacks its inputs with **: name each input, as case(test_config, )` | the line of seed 1 | that line for each case |
| add or drop | `…: add each input to test_config, or drop **settings from testing_on` | the line of seed 1 | `…, or drop **on from testing_on`, and `…, or drop **off from testing_off` |
| drop + note | the line of "add or drop" | `…, or drop **settings from testing_on; **config takes no key of a case` | the lines of "add or drop" |

## The scores

The only criterion is criterion 8, what the line tells, scored on each seed. 5 is best.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| seed | pytest | oxitest | bare | add or drop | drop + note |
|---|--:|--:|--:|--:|--:|
| 1, a case unpacks `settings` | 3.67 (3 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 2, the same, and the test takes `**config` | 2.67 (2 · 3 · 3) | no fault (3 of 3) | 1.67 (1 · 2 · 2) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) |
| 3, two cases unpack `on` and `off` | 3.67 (3 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |

In pytest, each seed is a `parametrize` of the keys of the dict (3 of 3). In oxitest, each seed is a `parametrize` with two cases, `testing_on` and `testing_off`, of a frozen dataclass (3 of 3). With `**config`, oxitest passes `TESTING` to it, and seed 2 has no fault ✓ (3 of 3).
Each rater found that the three versions differ only in the words of `run.py` ✓ (3 of 3).
So each rater knew which change it scored.

## The strong and the weak points of each version

A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.py`](ratings/redteam.py), [`ratings/redteam.txt`](ratings/redteam.txt)).

**Each version:**

- Strong: the line names the case, its line and the `**`, and only that case is refused, so the other 33 run ✓ (3 of 3). On seed 3, each case gets a line of its own, with its own line number (3 of 3).
- Weak: no line names the key `TESTING` (3 of 3).

**Bare:**

- Weak: the template `case(test_config, )` is empty, and "name each input" contradicts it (3 of 3). The line does not say that the test takes no input (3 of 3). Followed as it reads, the case passes, and `TESTING` is gone ✓ (raters 2 and 3). Read as "name `TESTING`", it leads to a second refusal that names the fault (raters 1 and 2). On seed 2 it says nothing of `**config` (3 of 3).

**Add or drop:**

- Strong: the line names two changes, and quotes the text to drop: `**settings`, `**on`, `**off` (3 of 3). "drop" passes in one step ✓ (3 of 3).
- Weak: "add each input" alone leads to a second refusal, `name each input, as case(test_config, TESTING=…)` ✓ (3 of 3, on the line that "add or drop" and "drop + note" share on seed 1). On seed 2 it does not say why `**config` takes no key, and "add each input" is unclear beside `**config` (3 of 3). On seed 3, "drop" in both cases leads to `[same-inputs]` ✓ (rater 1).

**Drop + note:**

- Strong: on seed 2 it is the only version that says why `**config` takes no key, and it keeps the two changes of "add or drop" (3 of 3). On seeds 1 and 3 it prints the line of "add or drop" (3 of 3).
- Weak: "add each input" alone leads to a second refusal ✓ (3 of 3, on the line that the two versions share on seed 1). On seed 3, "drop" in both cases leads to `[same-inputs]` ✓ (rater 1).

**pytest:**

- Strong: the line names the key `TESTING` and the test (3 of 3).
- Weak: it gives no line of the `parametrize` and no change (3 of 3). One error in collection stops the whole run ✓ (3 of 3). On seed 2 the line is the same word for word, and does not say why `**config` takes no name of a `parametrize` ✓ (3 of 3). Its short summary cuts the line off (3 of 3).

**oxitest:**

- Strong: it names each case, its value and the key (3 of 3).
- Weak: the only place it names is in oxitest's own code ✓ (3 of 3). It gives no change (3 of 3). The fault is an error as the test is called, not a refusal before it (3 of 3). On seed 2, `**config` takes `TESTING` with no line ✓ (3 of 3).

## Faults of this runner and this kit, not of a version

- In oxitest, seeds 1 and 3 are the same code, as the prompt writes them, so their scores are one measurement (3 of 3).
- The runner reads a case from its source, so no version can name a key that a case unpacks. Yet the runner holds those keys as it runs ✓ (raters 1 and 2).
- A case that gives no input, of a test that takes no input, passes with no line ✓ (rater 3).
- After "add" and the line that follows it, the case passes while the test never reads `TESTING`, and no line says so ✓, as in [the rating of the line of a key given to a test that takes no input](../rating-1569/README.md).
- `FORM.md` L242 says that a refused case shows how to repeat its values of random, and no refused case shows it (rater 3).
- A case that unpacks by both `*` and `**` says `with **` ✓. No seed meets it.

## How it ran

| what | where |
|---|---|
| the form | `run.py`, `cases.py` and `FORM.md` of [the version "drop + note" of the rating of the line of a key given to a test that takes no input](../rating-1569/forms/drop-note), where the runner refuses a later case whose inputs have the syntax tree of an earlier case of its test, under `same-inputs`, and the rules sheet names that check; [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | those of [`../rating-1566/benchmark/`](../rating-1566/benchmark) over [`../rating-1457/benchmark/`](../rating-1457/benchmark), read in place; each version passes 34 |
| the seeds | [`ratings/seed.py`](ratings/seed.py) applies each seed to the form's port and runs each version, and checks where "drop" leads |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
