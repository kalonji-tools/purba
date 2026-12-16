# The blind rating of the line of a raise, with and without Python's suggestion. Never merge.

Three raters, each in a fresh context, scored the form in each of three versions, beside pytest and oxitest.
The three versions run one runner, and the same ported test files.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded six faults, each alone, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

The versions differ only in the words of an exception. The lines are those of [`ratings/seed.py`](ratings/seed.py); a rater's own edit moves the line numbers.

| version | seed 1, the fixture `client` calls `app.test_clint()` | seed 5, a `KeyError` with a note |
|---|---|---|
| main | `client raised AttributeError: 'Flask' object has no attribute 'test_clint'`, and under it `raised in client() at tests/flaskr/test_blog.py:54` | `App.sample raised KeyError: 'DATABSE'`, and under it `raised in sample() at tests/flaskr/test_blog.py:32` |
| python | `… 'test_clint'. Did you mean: 'test_client'?`, and under it the line of main | the line of main, and under it `create_app sets DATABASE from the test config`, then `raised in sample() at …:32` |
| own | the line of main, then `raised in client() at …:54`, then `write test_client, not test_clint` | the same as python |

The six seeds are each of a kind of line: a fixture that raises (1), a stock's `sample` that raises (2), the act of a test that raised (3), a file whose import raised (4), a raise with a note (5), and a suggestion of Python that points the wrong way, `client.fetch("/")` with `Did you mean: 'patch'?` (6).
The runner of the prototype names itself "the runner", where `main` says "purba".

## The scores

The only criterion is criterion 8, what the line tells, scored on each seed. 5 is best.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
Each version and each original faulted on each seed.

| seed | pytest | oxitest | main | python | own |
|---|--:|--:|--:|--:|--:|
| 1, a fixture that raises | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 2, a stock's `sample` that raises | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 3, the act raised a `NameError` | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 4, a file whose import raised | 5.00 (5 · 5 · 5) | 2.00 (2 · 2 · 2) | 3.67 (4 · 4 · 3) | 4.67 (5 · 5 · 4) | 4.67 (5 · 5 · 4) |
| 5, a raise with a note | 5.00 (5 · 5 · 5) | 2.00 (2 · 2 · 2) | 3.33 (4 · 3 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 6, a suggestion that points the wrong way | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.33 (3 · 3 · 4) | 2.33 (2 · 2 · 3) |

In pytest and oxitest, seeds 1, 2, 4 and 5 change the file that holds the fixtures, and seed 6 reads the page inside an `assert` (3 of 3).
Each rater found with `diff` or `md5` that the three versions differ only in `run.py` (3 of 3).
So each rater knew which change it scored.
Raters 1 and 2 drew the same letters.

## The strong and the weak points of each version

A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/redteam.txt`](ratings/redteam.txt)).

**main:**

- Strong: each line names the fixture, the stock, the test or the file, the type of the exception, and where it was raised (3 of 3). On seed 6 nothing misleads (3 of 3).
- Weak: no line says what to change (3 of 3). Seed 5 drops the note ✓ (3 of 3).

**python:**

- Strong: seeds 1 to 4 give Python's suggestion, and seed 3 gives the `Did you mean: 'client'?` of a `NameError`, which pytest drops ✓ (3 of 3). Seed 5 keeps the note ✓ (3 of 3). On seed 6, the wrong guess reads as a question, as pytest prints it (rater 3).
- Weak: seed 6 carries Python's wrong guess, `Did you mean: 'patch'?` (3 of 3).

**own:**

- Strong: `write test_client, not test_clint` is the most direct way out on seeds 1 to 4 (3 of 3). Seed 5 keeps the note ✓ (3 of 3).
- Weak: seed 6 turns Python's wrong guess into an order, `write patch, not fetch`. Each rater followed it: the run passes, 32 passed and exit 0, with a check that reads a `405 Method Not Allowed` page ✓ (3 of 3).

**pytest:**

- Strong: each raise shows its source with `>` at the statement, its file and line, the suggestion of an `AttributeError` and an `ImportError`, and the note (3 of 3). Seed 4 shows the line of the import, `conftest.py:6` (rater 3).
- Weak: seed 3 drops the suggestion of the `NameError` ✓ (3 of 3). A fixture's raise prints once for each of 12 tests, about 200 to 272 lines (3 of 3). Seed 4 interrupts the run, so loguru's tests never run (3 of 3).

**oxitest:**

- Strong: a raise in a test shows its file, line and source (3 of 3).
- Weak: a fixture's raise prints `Error in fixture 'client': <text>`, with no type, file or line, and a hint that points at an exception "above" that it never prints (3 of 3). Seed 5 prints `Error in fixture 'app': 'DATABSE'` (3 of 3). Seed 4 names no test file, collects 0 items and exits 3 (3 of 3).

## Faults of this runner and this kit, not of a version

No fresh probe checked these, unless marked.

- The line of a file whose import raised names no line ✓ (raters 2 and 3; rater 1 found that only one import names `create_app`).
- A raise in the act counts as `1 failed`, while the rules sheet says "a refusal is the test's fault; a failure is the code's" ([`FORM.md` L231](forms/main/FORM.md?plain=1#L231)) (3 of 3).
- A raise in the act prints `⊘ … blocked: the act did not end as the test says` for each check, and the count line says `0 blocked` ✓ (raters 1 and 2).
- A fixture's raise counts as `12 refused · 12 project errors` ✓ (raters 2 and 3), as the rating of a fixture's lines found too.
- Under each fault, the runner prints `random was seeded for this case; … repeats it` (raters 2 and 3).
- The notes of the oxitest port name `tests/__fixtures__.py`, where the files sit under `tests/flaskr/` (3 of 3), as earlier ratings found too.

Python suggests no name that is too far from the wrong one for their length ✓: `auht` gets no suggestion of `auth`, and `clinet` gets `Did you mean: 'client'?`. So seed 3 changes `client`, where the spec first changed `auth`.

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of [the version "both" of the rating of a fixture's lines](../rating-1548/forms/both), which prints a raise as `main` does; the rules are its `FORM.md`; [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms), and "main" is that version unchanged |
| python | each place that prints the text of an exception adds what `traceback.TracebackException.from_exception` prints after that text; the line of a build, of the act or a setup, of a reading, of an input's build, and of a file whose import raised also prints each note on a line of its own |
| own | each place keeps the words of main; the same lines print each note, and then the suggestion as `write <near>, not <name>` or `import <module>`, under the line of the place |
| a fault of the rated build | at `266f92c2`, the helper of python and own took the name `hint`, which the runner's helper of a near name has, so a key that is no input, or a suppression that names no check, raised `TypeError`; no seed reaches these lines, and [`ratings/redteam.sh`](ratings/redteam.sh) prints the same before and after the rename |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | those of [`../rating-1457/benchmark/`](../rating-1457/benchmark), read in place: loguru's `test_add_option_format.py` and flaskr's `test_blog.py`, in pytest, in oxitest, and in the form that keeps no default; each passes 32 |
| the seeds | [`ratings/seed.py`](ratings/seed.py) applies each seed to the form's port and runs each version |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
