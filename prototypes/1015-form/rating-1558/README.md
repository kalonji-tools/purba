# The blind rating of the lines of an async fixture, of a coroutine that a fixture or a stock's method gives, of a key that a fixture does not take, of a parameter of a stock that a `use(…)` sets, of a deeper fixture that yields, and of a value by position. Never merge.

Three raters, each in a fresh context, scored the form in each of four versions, beside pytest and oxitest.
The four versions run one runner, `run.py` of this folder's parent, and the same ported test files.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded nine faults in the port of flaskr, each alone, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

"Where" and "way out" each change the sketch in one thing, and "both" makes the two changes. The lines are those of [`ratings/seed.py`](ratings/seed.py), as part 6 of [`ratings/redteam.txt`](ratings/redteam.txt) shows them; a rater's own edit moves the line numbers.

| version | seed 1, an async `client` | seed 2, `client` gives a coroutine | seed 3, `App.sample` gives one | seed 4, `App.discard` gives one | seed 5, the key `ap` | seed 6, `use(App, config=…)` |
|---|---|---|---|---|---|---|
| the sketch | `client, the fixture of client, is async, and the runner runs no async fixture yet: make client a sync function` | `client, the fixture of client, gave a coroutine, and the runner runs no async fixture yet: make client return the value` | `App.sample gave a coroutine, and the runner runs no async method yet` | `App.discard gave a coroutine, and the runner runs no async method yet` | `use(client, …) gives ap, which is no parameter of client (line 93)` | `[stock-parameter-set] use(App, …) sets config, a parameter of the stock App (line 137)` |
| where | `client at tests/flaskr/test_blog.py:52, the fixture of client, is async, …` | `client at tests/flaskr/test_blog.py:56, the fixture of client, gave a coroutine, …` | `App.sample at tests/flaskr/test_blog.py:34 gave a coroutine, …` | `App.discard at tests/flaskr/test_blog.py:44 gave a coroutine, …` | the same as the sketch | the same as the sketch |
| way out | the same as the sketch | the same as the sketch | `…: make sample return the value` | `…: make discard do its work with no coroutine` | `…: did you mean app?` | `…: give each value a stock of its own, as a subclass of App` |
| both | where | where | where and way out | where and way out | way out | way out |

Seed 7 prints `[value-by-position] use(App, …) gives 1 value by position; name it: config=… (line 137); ` and then the line of seed 6 of its version.
Seeds 8 and 9 print the same line in each version: `database, the fixture of client through client → App, yields at tests/flaskr/test_blog.py:25, and the runner runs nothing after a yield: return the value, or make database a class of Samples and Fingerprints, with the rest in discard`, and `[value-by-position] use(client, …) gives 1 value by position; name it: app=… (tests/flaskr/fixtures.py:70)`.

## The scores

The only criterion is criterion 8, what the line tells, scored on each seed. 5 is best.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
"Not scored" marks a seed that the spec does not score in pytest or oxitest.

| seed | pytest | oxitest | the sketch | where | way out | both |
|---|--:|--:|--:|--:|--:|--:|
| 1, `client` is async | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 2, `client` gives a coroutine | 2.33 (3 · 2 · 2) | 2.00 (2 · 2 · 2) | 3.67 (4 · 4 · 3) | 4.67 (5 · 5 · 4) | 3.67 (4 · 4 · 3) | 4.67 (5 · 5 · 4) |
| 3, `App.sample` gives a coroutine | 2.67 (3 · 2 · 3) | 2.00 (2 · 2 · 2) | 2.67 (3 · 3 · 2) | 3.67 (4 · 4 · 3) | 3.67 (4 · 4 · 3) | 4.67 (5 · 5 · 4) |
| 4, `App.discard` gives a coroutine | 3.00 (3 · 3 · 3) | 2.67 (3 · 2 · 3) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 5, `use(client, ap=…)` | 3.33 (3 · 3 · 4) | no fault (3 of 3) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 6, `use(App, config=…)` | not scored | not scored | 3.67 (3 · 4 · 4) | 3.67 (3 · 4 · 4) | 4.67 (4 · 5 · 5) | 4.67 (4 · 5 · 5) |
| 7, `use(App, {…})` | not scored | not scored | 3.33 (3 · 3 · 4) | 3.33 (3 · 3 · 4) | 4.33 (4 · 4 · 5) | 4.33 (4 · 4 · 5) |
| 8, `database` yields | not scored | not scored | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 9, `use(client, use(App))` in another file | not scored | not scored | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |

In pytest, seed 5 is a misspelled fixture in `@pytest.mark.parametrize("ap", [None], indirect=True)` (raters 1 and 2), or `def client(ap)` in `conftest.py` (rater 3). In oxitest, seeds 1 to 3 change `tests/flaskr/__fixtures__.py` as the prompt says, seed 4 makes `app` a fixture that yields and calls an async teardown with no `await`, and seed 5 is `def client(ap: Fixture[Flask])`, which passes 32, because oxitest finds a fixture by its type (3 of 3).
Each rater found with `diff` that the four versions differ only in the words of `run.py` ✓ (3 of 3).
So each rater knew which change it scored.

## The strong and the weak points of each version

A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/redteam.txt`](ratings/redteam.txt)).

**The sketch:**

- Strong: each seed is caught at the fixture, the stock or the `use(…)` that holds it, and each run exits 1 (rater 2). The lines of seeds 8 and 9 give the line of the `yield` and the file of the `use(…)`, and the run passes once the tester follows them (rater 1).
- Weak: no line of seeds 1 to 4 gives a location, and seeds 3 and 4 do not say what to change (3 of 3). Seed 5 names no near parameter (3 of 3), where the rules promise a hint ✓ (rater 2). Seed 6 does not say what to do instead (3 of 3). In seed 7, the only fix given leads to the refusal of seed 6 (rater 2).

**Where:**

- Strong: each line of seeds 1 to 4 gives the line of the `def` (3 of 3), and rater 2 checked each number.
- Weak: seeds 3 and 4 do not say what to change, seed 5 names no near parameter, and seed 6 does not say what to do instead (3 of 3).

**Way out:**

- Strong: each line says what to change: `did you mean app?`, `make discard do its work with no coroutine` (3 of 3).
- Weak: no line of seeds 1 to 4 gives a location (3 of 3), and `client, the fixture of client` is ambiguous without one (rater 1). The way out of seeds 6 and 7 is half of the fix: with `test_create` on a subclass of `App`, `client` and `auth` still take `App`, and the check `count == 2` fails ✓, until `client` takes the subclass too ✓ (rater 1).

**Both:**

- Strong: each line gives a location and what to change (3 of 3), and each rater scored seeds 1, 4 and 5 at 5.
- Weak: the way out of seeds 6 and 7 is half of the fix ✓ (rater 1). The two faults of seed 7 share one long line (raters 1 and 2).

**pytest:**

- Strong: the locals of a traceback name the function that made the coroutine, `open_client` or `load_data`, and the warning of seed 4 gives the file, the line and the call (3 of 3).
- Weak: seeds 2 and 3 fail at the test or the fixture that took the coroutine, as an `AttributeError` (3 of 3). In seed 1, 11 of 12 items fail on pytest's own `assert not self._finalizers` (3 of 3). Seed 4 passes 32 with exit 0, and leaves 12 database files (3 of 3). No line says what to change, and seed 1 gives only a link to pytest's docs (3 of 3).

**oxitest:**

- Strong: each line names a fixture (rater 3), and seed 1 names the async fixture rightly (raters 1 and 2).
- Weak: it calls a plain `def` that returns a coroutine an async fixture, its way out, "make the test async def", points away from the fixture, and its hint does not apply (3 of 3). No line gives a location, and seed 4 passes with exit 0 (3 of 3).

## Faults of this runner and this kit, not of a version

- A fixture or a method of a stock that gives a coroutine marks its case `!`, says "project error", and counts it twice: `12 refused · 0 blocked · 12 project errors` ✓ (3 of 3). The rules name a project error only for an undo that raises and for a suppression that suppresses nothing ✓ (raters 1 and 2).
- The refusal of seeds 2 and 3 prints `random was seeded for this case; python run.py --seed N … repeats it` ✓ (3 of 3).
- The rules list no async fixture among the refusals ✓: the one line that names `async` is that of an `async with` in a test (raters 1 and 2).
- `database, the fixture of client through client → App` names `client` twice (rater 2), and reads as if `database` were the fixture of `client` (rater 3).
- No version names the async function that a fixture calls: `open_client`, `load_data` or `close_database` (raters 2 and 3). A fault of a fixture prints once for each case that takes it, 12 times in seeds 1 to 4 (rater 2).
- oxitest keeps the temporary directories of a fixture whose downstream fixture fails (raters 1 and 2), and the notes of its port name `tests/__fixtures__.py`, where the files sit under `tests/flaskr/` (3 of 3), as earlier ratings found too.

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of this folder's parent at this commit: before it calls a fixture, the runner walks the fixtures of each case in `main`'s order, each fixture once, and refuses an async fixture, a fixture that yields, a value by position, a key that a fixture does not take and a parameter of a stock that a `use(…)` sets, in `main`'s words, joined by `; `; a fixture or a method of a stock that gives a coroutine is a project error of the case, under the case for an undo; each line says "the runner" where `main` says "purba"; the faults of the walk print as a refusal, where `main` prints a project error; the rules are [`../rating-1554/forms/sketch/FORM.md`](../rating-1554/forms/sketch/FORM.md), with the check of a value by position named `value-by-position`, as `main` names it; [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | those of [`../rating-1457/benchmark/`](../rating-1457/benchmark), read in place: loguru's `test_add_option_format.py` and flaskr's `test_blog.py`, in pytest, in oxitest, and in the form that keeps no default; each passes 32 |
| the seeds | [`ratings/seed.py`](ratings/seed.py) applies each seed to the form's port and runs each version; a near name is the one that `difflib.get_close_matches` gives |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
