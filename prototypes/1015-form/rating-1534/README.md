# The blind rating of the line of a fixture that yields, and of the lines of an undo that raises. Never merge.

Three raters, each in a fresh context, scored the form in each of three versions, beside pytest and oxitest.
The three versions run one runner, `run.py` of this folder's parent, and the same ported test files.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded four faults in flaskr's port of each version, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

Each version differs from the sketch in one thing. The lines are those of [`ratings/seed.py`](ratings/seed.py); a rater's own edit moves the line numbers.

| version | seed 1, a fixture that yields | seeds 2 to 4, an undo that raises |
|---|---|---|
| the sketch | `app, the fixture of client through client, yields, and the runner runs nothing after a yield: return the value, or make app the fixture of a stock` | `⚠ project error: UsersDb.restore raised OperationalError: no such table: user` |
| where | `… yields at tests/flaskr/test_blog.py:31, and the runner runs nothing after a yield: …` | the same, and under it `raised in restore() at tests/flaskr/test_blog.py:47` |
| the bases | `…: return the value, or make app a class of Samples and Fingerprints, with the rest in discard` | the same as the sketch |

In each version, a fingerprint that raises after `restore` gives `⚠ project error: UsersDb.fingerprint raised RuntimeError: seeded after restore`, and the later case gives `⊘ test_update  blocked: test_create (tests/flaskr/test_blog.py:174) left UsersDb unchecked`.
The runner of the prototype names itself "the runner" in each of its lines, so line 1 says "the runner" where [the record](https://github.com/kalonji-tools/purba/blob/78a647e0/docs/decisions/execution-refuses-a-fixture-whose-function-yields.md?plain=1#L48) says "purba".

## The scores

The only criterion is criterion 8, what the line tells, scored on each seed. 5 is best.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
"No fault" marks a seed that ran with no fault in that version, so it has no score.

| seed | pytest | oxitest | the sketch | where | the bases |
|---|--:|--:|--:|--:|--:|
| 1, a fixture that yields | no fault | no fault | 3.67 (4 · 4 · 3) | 4.33 (5 · 4 · 4) | 4.67 (5 · 5 · 4) |
| 2, a `discard` that raises | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) |
| 3, a `restore` that raises | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) |
| 4, a fingerprint that raises after `restore` | 5.00 (5 · 5 · 5) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) |

oxitest has no `Checkpoints` and no fingerprint, and pytest has no fingerprint. So each rater wrote the nearest fault of its own for oxitest on seeds 2 to 4, and for pytest on seed 4, and said what it wrote (3 of 3).
Each rater found with `diff` that the three versions differ only in two printed lines of `run.py` (3 of 3).
So each rater knew which change it scored.

## The strong and the weak points of each version

A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/redteam.txt`](ratings/redteam.txt)).

**The sketch:**

- Strong: each undo line names the stock, the method and the exception type. The count line adds `· N project errors`, and the run exits 1. In seed 4, the blocked line names the case that left the stock unchecked (3 of 3).
- Weak: no line gives a location. In seed 2, `discard` holds two identical `os.unlink` calls, so the tester reads the method to find the one that raised (3 of 3).
- Weak: "make app the fixture of a stock" sends the tester to the rules sheet (3 of 3).

**Where:**

- Strong: each line gives the file and line of the `yield`, or of the raise in the stock's method. Each rater checked the line numbers against the source, and each pointed at the statement that yields or raises (3 of 3).
- Weak: the way out of seed 1 is the sketch's, "the fixture of a stock" (3 of 3).

**The bases:**

- Strong: the way out of seed 1 names the bases and where the code after the `yield` goes. It is the shape of the port's own `App`, which passes (3 of 3).
- Weak: no line gives a location, on any seed (3 of 3).

**pytest:**

- Strong: each cleanup fault shows the fixture's source with `>` at the statement that raised, the exception type, the file and the line, and the run exits 1 (3 of 3).
- Weak: seed 2 printed 355 lines, the fixture's source once for each of 12 tests (3 of 3). The heading names the test, and not the fixture (rater 2).

**oxitest:**

- Strong: a fixture that yields runs its cleanup, as in pytest (3 of 3). Each notice names the fixture, the phase and the test (3 of 3).
- Weak: a cleanup that raises prints a notice after `32 passed`, and the run exits 0 (3 of 3). The notice drops the exception type and the line, so seed 4 says only `seeded` (3 of 3).

## Faults of this runner and this kit, not of a version

No fresh probe checked these, unless marked.

- Seed 1 prints one refusal line for each route to the fixture that yields: 25 lines for one `yield` in 12 cases ✓ (3 of 3). [The record, L54](https://github.com/kalonji-tools/purba/blob/78a647e0/docs/decisions/execution-refuses-a-fixture-whose-function-yields.md?plain=1#L54) gives one line to a case that reaches two such fixtures.
- `app, the fixture of client through client` and `app, the fixture of app` read badly where an input and its fixture share a name (3 of 3). Each version has the record's shape, `temp_db, the fixture of db through app`.
- `RuntimeError: seeded after restore` runs the runner's words into the message of the exception (3 of 3).
- "Return the value" passes, and drops the cleanup with no line ✓ (rater 3). The database file sits in the case's temporary directory, which the runner removes (raters 1 and 2).
- The notes of the oxitest port name `tests/__fixtures__.py`, where the file sits under `tests/flaskr/` (3 of 3), as [the rating of a test with cases that keeps no default](../rating-1457/README.md) found too.
- The stock to paste writes `/tmp/users-<key>.db`, outside `TMPDIR`, so that it outlives a case (3 of 3). Each rater removed the files that its runs made.

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of this folder's parent at this commit: a fixture that yields is refused before its case, and an undo that raises is a project error under the case; the rules are [`../rating-1526/forms/sketch/FORM.md`](../rating-1526/forms/sketch/FORM.md) with three lines added; [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the probes | [`../probes-1534/`](../probes-1534): each version's line of each seed, a `yield` in a branch that never runs, and a fixture that yields reached through another ([`OUTPUT.txt`](../probes-1534/OUTPUT.txt)) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | those of [`../rating-1457/benchmark/`](../rating-1457/benchmark), read in place: loguru's `test_add_option_format.py` and flaskr's `test_blog.py`, in pytest, in oxitest, and in the form that keeps no default; each passes 32 |
| the seeds | [`ratings/seed.py`](ratings/seed.py) applies each seed to the form's port and runs each version; [`ratings/PASTE_stock.py`](ratings/PASTE_stock.py) and [`ratings/PASTE_fixture.py`](ratings/PASTE_fixture.py) are the code of seeds 3 and 4 |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
