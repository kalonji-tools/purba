# The blind rating of the lines of a fixture's refusals and raises. Never merge.

Three raters, each in a fresh context, scored the form in each of four versions, beside pytest and oxitest.
The four versions run one runner, `run.py` of this folder's parent, and the same ported test files.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded six faults, each alone, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

"Where" and "way out" each change the sketch in one thing, and "both" makes the two changes. The lines are those of [`ratings/seed.py`](ratings/seed.py); a rater's own edit moves the line numbers.

| version | seed 1, a parameter with no default | seed 2, a cycle | seeds 3 and 4, a fixture or `App.sample` that raises |
|---|---|---|---|
| the sketch | `the parameter app of client has no default, and the runner cannot see which fixture builds it` | `a cycle of fixtures: client → auth → client` | `project error: client raised AttributeError: 'Flask' object has no attribute 'test_clint'` |
| where | `the parameter app of client at tests/flaskr/test_blog.py:52 has no default, …` | `client → auth (tests/flaskr/test_blog.py:167) → client (tests/flaskr/test_blog.py:70)` | the same, and under it `raised in client() at tests/flaskr/test_blog.py:54` |
| way out | `…: give app a default, `app: Flask = use(…)`, or a value` | `…: drop one use(…) of it` | the same as the sketch |
| both | where and way out | where and way out | the same as where |

Each version prints the same line for seed 5, `a case of test_format at line 41 has no name, so the run cannot show it: bind each case to a name of its own, `name = case(test, …)`, once`, and for seed 6, `validate_create sets the parameters of client twice, at tests/flaskr/test_blog.py:169 and tests/flaskr/test_blog.py:170; the case has one client, so keep one use(client, …) that sets them`.
The runner of the prototype names itself "the runner", where `main` says "purba".

## The scores

The only criterion is criterion 8, what the line tells, scored on each seed. 5 is best.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
"No fault" marks a seed that ran with no fault in that version, or that the spec did not score there.

| seed | pytest | oxitest | the sketch | where | way out | both |
|---|--:|--:|--:|--:|--:|--:|
| 1, a parameter of a fixture with no default | 4.00 (4 · 4 · 4) | no fault | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 2, a cycle of fixtures | 4.00 (4 · 4 · 4) | 2.33 (2 · 3 · 2) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 3.67 (4 · 4 · 3) | 4.67 (5 · 5 · 4) |
| 3, a fixture that raises | 5.00 (5 · 5 · 5) | 3.67 (3 · 4 · 4) | 3.67 (3 · 4 · 4) | 4.67 (4 · 5 · 5) | 3.67 (3 · 4 · 4) | 4.67 (4 · 5 · 5) |
| 4, a stock's `sample` that raises | 5.00 (5 · 5 · 5) | 2.67 (2 · 3 · 3) | 3.67 (3 · 4 · 4) | 4.67 (4 · 5 · 5) | 3.67 (3 · 4 · 4) | 4.67 (4 · 5 · 5) |
| 5, a `case(…)` with no name of its own | no fault | no fault | 4.67 (5 · 5 · 4) | 4.67 (5 · 5 · 4) | 4.67 (5 · 5 · 4) | 4.67 (5 · 5 · 4) |
| 6, two `use(…)` that set one fixture | no fault | no fault | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |

In pytest, seed 1 renamed the parameter of `client` to `ap`, and seed 2 made `client` and `auth` each take the other (3 of 3).
oxitest finds a fixture by its type, so seed 1 renamed the parameter and ran with no fault (3 of 3).
pytest and oxitest have no `case(…)`. Some raters scored a stand-in of their own on seeds 5 and 6 there: pytest 4 · 4 · 3 on seed 6, and oxitest 4 · 4 · 4 on seed 6 and 4 (rater 2) on seed 5. The spec scores them on seeds 1 to 4 only, so the table leaves these out.
Each rater found with `diff` that the four versions differ only in the words of `run.py` (3 of 3).
So each rater knew which change it scored.

## The strong and the weak points of each version

A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/redteam.txt`](ratings/redteam.txt)).

**The sketch:**

- Strong: each line names the fixture or the stock, and its parameter, its method or its exception (3 of 3).
- Weak: no line gives a location on seeds 1 to 4, and no line says what to change on seeds 1 and 2 (3 of 3).

**Where:**

- Strong: each fixture line gives its location: `:52`, `:167` and `:70`, `:54`, `:31` (3 of 3). In seed 2, `:167` shows that `auth` enters at the line of the case, where the fault is (rater 3).
- Weak: it does not say what to write on seeds 1 and 2 (3 of 3).

**Way out:**

- Strong: the way out of seed 1 gives the exact shape to write, `app: Flask = use(…)` (3 of 3).
- Weak: no fixture line gives a location (3 of 3). "drop one use(…) of it" does not say which `use(…)` (raters 2 and 3).

**Both:**

- Strong: each line of seeds 1 to 4 gives what went wrong, where, and, on seeds 1 and 2, what to change (3 of 3).
- Weak: "drop one use(…) of it" still does not say which `use(…)` (rater 3). Raters 1 and 2 found that `:167` pins the `use(…)` that the case added.

**pytest:**

- Strong: a fixture that raises shows its source with `>` at the statement, and Python's "Did you mean" (3 of 3). The cycle shows the `def` of each fixture (3 of 3).
- Weak: it says what to change on neither seed 1 nor seed 2 (raters 1 and 2). Each fault prints once for each of 12 tests, about 200 lines (raters 1 and 3).

**oxitest:**

- Strong: each fixture error names the fixture (raters 2 and 3).
- Weak: no fixture error gives a file and line (3 of 3). Seed 4 prints `Error in fixture 'app': 'DATABSE'`, with no exception type (3 of 3). Seed 2 prints the cycle as `auth → client → client` (3 of 3).

## Faults of this runner and this kit, not of a version

No fresh probe checked these, unless marked.

- The line of a raise drops Python's "Did you mean: 'test_client'?" (raters 1 and 2). The text of the exception never holds it; only the traceback adds it ✓. `main` writes the text of the exception into the line, so `main` drops it too.
- Under each raise, the runner prints `random was seeded for this case; python run.py --seed N … repeats it`, 12 times in each run of seeds 3 and 4 ✓ (3 of 3).
- A raise counts as refused and as a project error, `12 refused · 12 project errors` ✓ (3 of 3). The rules sheet names a project error only for an undo.
- Seed 5 prints one line for the four cases, and the count says `4 refused` ✓ (raters 1 and 2). The line hides a second fault: each case gives a computed `expected`, which the runner refuses once the cases have names (rater 3).
- The notes of the oxitest port name `tests/__fixtures__.py`, where the files sit under `tests/flaskr/` and `tests/loguru/` (3 of 3), as earlier ratings found too.

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of this folder's parent at this commit: the lines of a parameter with no default, a cycle, two `use(…)` that set one fixture and a `case(…)` with no name take the words of `main`, and a fixture or a method of a stock that raises as the case builds is a project error of the case; the rules are [`../rating-1534/forms/sketch/FORM.md`](../rating-1534/forms/sketch/FORM.md); [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | those of [`../rating-1457/benchmark/`](../rating-1457/benchmark), read in place: loguru's `test_add_option_format.py` and flaskr's `test_blog.py`, in pytest, in oxitest, and in the form that keeps no default; each passes 32 |
| the seeds | [`ratings/seed.py`](ratings/seed.py) applies each seed to the form's port and runs each version |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
