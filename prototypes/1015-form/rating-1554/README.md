# The blind rating of the lines of a case that selection refuses. Never merge.

Three raters, each in a fresh context, scored the form in each of four versions, beside pytest and oxitest.
The four versions run one runner, `run.py` of this folder's parent, and the same ported test files.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded seven faults in the ports of loguru and flaskr, each alone, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

"Where" and "way out" each change the sketch in one thing, and "both" makes the two changes. The lines are those of [`ratings/seed.py`](ratings/seed.py); a rater's own edit moves the line numbers.

| version | seed 1, an input left out | seed 2, `**` | seed 3, a key near an input | seed 4, a key near none | seed 7, a case of another module |
|---|---|---|---|---|---|
| the sketch | `login_required_delete gives no path, an input of test_login_required with no default` | `format_level_twice unpacks its inputs with **: name each input, as case(test_format, message=…, format=…, expected=…, writer=…)` | `exists_required_update gives no path, …`, and on the next line `exists_required_update gives pth, which is no input of test_exists_required` | `format_no_field gives level, which is no input of test_format` | `[case-of-another-module] format_question is a case of test_format, a test of the module test_add_option_format: a case sits in the module of its test, so move it beside test_format` |
| where | `login_required_delete (line 95) gives no path, …` | `format_level_twice (line 50) unpacks …` | `exists_required_update (line 125) gives …`, on each line | `format_no_field (line 43) gives level, …` | `format_question (line 4) is a case of …` |
| way out | `…: give path=… in login_required_delete` | the same as the sketch | `…: give path=… in exists_required_update`, and `…: did you mean path?` | `…: test_format takes message, format, expected, writer` | the same as the sketch |
| both | where and way out | the same as where | where and way out | where and way out | the same as where |

Seeds 5 and 6 print the same lines in each version: `[computed-expected] format_message gives expected the value "Message: {}\n".format("a") (line 41), and an expected value is a literal`, and `⊘ format_message  blocked: test_format keeps a default beside its cases` under each case of `test_format`, below the error of the test.

## The scores

The only criterion is criterion 8, what the line tells, scored on each seed. 5 is best.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
"Not scored" marks a seed that the spec does not score in pytest or oxitest.

| seed | pytest | oxitest | the sketch | where | way out | both |
|---|--:|--:|--:|--:|--:|--:|
| 1, a case leaves out `path` | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) | 4.33 (4 · 4 · 5) | 4.67 (5 · 4 · 5) | 4.67 (4 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 2, a case unpacks a dict with `**` | not scored | not scored | 4.67 (4 · 5 · 5) | 5.00 (5 · 5 · 5) | 4.67 (4 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 3, a case gives `pth` for `path` | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) | 3.67 (3 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.67 (4 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 4, a case also gives `level` | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.67 (3 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.67 (4 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 5, an expected value is a call | not scored | not scored | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 6, `test_format` keeps a default | not scored | not scored | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 7, a case of `test_format` in another module | not scored | not scored | 4.67 (4 · 5 · 5) | 5.00 (5 · 5 · 5) | 4.67 (4 · 5 · 5) | 5.00 (5 · 5 · 5) |

In pytest, seed 1 is a `pytest.param()` with no value, seed 3 is the name `"pth"` in `parametrize`, which both cases of the test share, and seed 4 is a fourth value in a row (3 of 3). In oxitest, each seed changes a case's dataclass: `Route()`, `Route(pth=…)` and `FormatCase(…, level="DEBUG")` (3 of 3).
Each rater found with `diff` that the four versions differ only in the words of `run.py` ✓ (3 of 3).
So each rater knew which change it scored.

## The strong and the weak points of each version

A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/redteam.txt`](ratings/redteam.txt)).

**The sketch:**

- Strong: each line names the case, its test and the fault, and only that case is refused, so the other 31 run (3 of 3). Seeds 2, 5, 6 and 7 say what to change (rater 3).
- Weak: no line of seeds 1 to 4 and 7 gives a location (3 of 3). Seed 3 prints two faults for one misspelled key, and the tester must join them ✓ (3 of 3). Seed 4 does not list the inputs of the test (3 of 3).

**Where:**

- Strong: each line of seeds 1 to 4 and 7 gives the line of the case, and rater 2 checked each number.
- Weak: seeds 3 and 4 do not say what to change (3 of 3). The line of seed 3 is the first line of the case, and the key sits on the next line ✓ (raters 2 and 3). The line of seed 2 is that of `case(…)`, and not that of the dict that holds the inputs (rater 3).

**Way out:**

- Strong: seed 3 says `did you mean path?`, seed 4 lists the inputs of the test, and seed 1 says `give path=…` (3 of 3).
- Weak: no line of seeds 1 to 4 and 7 gives a location (3 of 3). Seed 3 still prints two faults for one misspelled key (rater 3).

**Both:**

- Strong: each line gives a location and what to change, and each rater scored each seed 5 (3 of 3).
- Weak: seed 3 prints two faults for one misspelled key (raters 1 and 3), and its line is the first line of the case ✓ (rater 2). The error of seed 6 gives no line of the default, and only the heading of the test gives the line of its `def` (3 of 3).

**pytest:**

- Strong: each error names the file and the test, and seed 4 prints the values of the row (3 of 3).
- Weak: one error in collection stops the whole run, so no test runs (3 of 3). No error gives a line or a near name (3 of 3). A row that drops its one value is no case, and the run passes 31 with exit 0 (raters 1 and 2).

**oxitest:**

- Strong: Python's traceback gives the file and the line, and quotes the source line of the case (3 of 3).
- Weak: no error names the test (3 of 3). The error says "positional argument" for a value that the case gives by key (3 of 3). The first frame is oxitest's own loader, and the run collects 0 items, so the other file does not run either (3 of 3).

## Faults of this runner and this kit, not of a version

- The rules sheet is older than the runner, and is the same in each version ✓. It says that a misspelled or missing input gets a hint ✓, which only "way out" and "both" print (rater 3). It says that a refused case prints `python run.py --seed N file` ✓, and no refused case of seeds 1 to 4 prints it ✓ (rater 2). It says that seven checks put a name in brackets ✓, and its table holds neither `computed-expected` nor `case-of-another-module` (rater 3).
- The error of seed 6 says `refused`, and the count gives `0 refused · 6 blocked · 1 project error`. The case of seed 7 counts as no case, and the run exits 1 (3 of 3).
- Each passing check that compares with `in` prints a whole page of HTML (raters 2 and 3).
- The notes of the oxitest port name `tests/__fixtures__.py`, where the files sit under `tests/flaskr/` and `tests/loguru/` (rater 2), as earlier ratings found too.

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of this folder's parent at this commit: the runner refuses a case in the words of `main`'s selection, prints the case of a test of another module in `main`'s words, and prints each case of a test that keeps a default as blocked; the heading of a refused case gives no file and line, as `main` gives none; the rules are [`../rating-1551/forms/sketch/FORM.md`](../rating-1551/forms/sketch/FORM.md), with one rule more, that a case sits in the module of its test; [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, flask 3.1.2 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | those of [`../rating-1457/benchmark/`](../rating-1457/benchmark), read in place: loguru's `test_add_option_format.py` and flaskr's `test_blog.py`, in pytest, in oxitest, and in the form that keeps no default; each passes 32 |
| the seeds | [`ratings/seed.py`](ratings/seed.py) applies each seed to the form's port and runs each version; a near name is the one that `difflib.get_close_matches` gives |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
