# The blind rating of the type of `isinstance` and the argument of `startswith` and `endswith` by a rule of names. Never merge.

Three raters, each in a fresh context, scored the form in each of two versions, beside pytest and oxitest.
The two versions run one runner, and differ in what a test may write as the type of `isinstance` and as the argument of `startswith` and `endswith`.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded two changes of the code under test, each alone, as [the prompt](ratings/RATER_PROMPT.md) says, and scored the seven criteria on loguru's `test_formatting.py` and click's `test_termui.py`.

**A round compares only with itself.**

## The versions

| | "main" | "named-expected" |
|---|---|---|
| `assert got.startswith("ann".upper())` | passes | refused: `the expected value computes \`'ann'.upper()\`; an expected value is a literal, …` |
| `assert isinstance(order, type(other))` | passes | refused: `the expected value computes \`type(other)\`, and isinstance takes a class by its name` |
| `assert isinstance(order, int \| None)` | passes | passes |
| `isinstance(order.total, kind)` fails, where the case gives `kind=Order` | `expected  an instance of kind` | `expected  an instance of Order` |
| a case gives `kind=type(checkout("bob"))` | passes | refused: `gives kind=…, the class of an isinstance, which computes …` |
| the type or the argument is an input, in a test with no case | passes | refused |

Before the rating, [`probes/`](probes) ran each rule on both versions; [`probes/output.txt`](probes/output.txt) holds what each printed.

## The seeds

The lines are those of [`ratings/seed.py`](ratings/seed.py), which edits loguru and click under `app/` and never a test.

| seed | pytest | oxitest | "main" | "named-expected" |
|---|---|---|---|---|
| 1, a message that is no string gives the cause `TypeError` without colors | fails, exit 1 | fails, exit 1 | `expected  an instance of TypeError if colors else AttributeError`, `reading  TypeError(…)`, `inputs  … colors=False` | `expected  an instance of AttributeError`, `reading  TypeError(…)`, `inputs  … colors=False cause=<class 'AttributeError'>` |
| 2, the line of a bar ends with no `%` | passes | passes | passes | `expected  to end with '  0%'`, `reading  '  [-----…-----]    0' (str)` |

"main", pytest and oxitest pass seed 2: each port keeps `endswith(progress.format_pct())`, which reads the value from the code under test.

## The scores

Criterion 3, ease of use, comes first; criterion 8, what the line tells, is scored on each seed. Each criterion judges loguru's `test_formatting.py` and click's `test_termui.py`. 5 is best; on criteria 4 and 5, 5 is simplest.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)). "passes": the seed's run passed, so that seed has no score.

| criterion | pytest | oxitest | main | named-expected |
|---|--:|--:|--:|--:|
| 3, ease of use | 4.67 (5 · 4 · 5) | 3.67 (4 · 3 · 4) | 3.67 (4 · 4 · 3) | 3.33 (3 · 4 · 3) |
| 8, seed 1 | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 8, seed 2 | passes | passes | passes | 5.00 (5 · 5 · 5) |
| 1, readability | 4.33 (4 · 4 · 5) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 3.33 (3 · 4 · 3) |
| 2, clarity | 3.33 (3 · 3 · 4) | 3.00 (3 · 3 · 3) | 3.33 (3 · 3 · 4) | 4.67 (4 · 5 · 5) |
| 4, complexity for the tester | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 5, complexity of the implementation | 3.67 (4 · 3 · 4) | 2.67 (3 · 2 · 3) | 1.33 (1 · 2 · 1) | 1.33 (1 · 2 · 1) |
| 6, minimum working test | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 4.67 (5 · 4 · 5) | 4.67 (5 · 4 · 5) |
| 7, fidelity | the reference | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) |

## Strong and weak points

- **main.** Strong: the port keeps every check of the original, `TypeError if colors else AttributeError` and `endswith(progress.format_pct())` too (3 of 3). Its seed-1 line shows the reading and the inputs (3 of 3). A type checker flags a case that leaves an input out (raters 1 and 2). Weak: it passes seed 2, and its passing line prints `'…    0'` with no `%` (3 of 3). Its seed-1 line shows the expected class as the expression, `TypeError if colors else AttributeError`, so the reader works it out from the inputs (3 of 3). The click test is written twice, once for each way of its `if` (3 of 3).
- **named-expected.** Strong: the only version that fails seed 2 (3 of 3). Both seed lines show the class or the ending that was expected, and the reading (3 of 3). Each expected value is in the case, by its name or as a literal (3 of 3). Weak: the click check of `"  0%"` pins click's text, and checks more than the original (3 of 3). Each new case must also give `cause`, so the cases grow long (3 of 3). Its two rules forced the inputs `cause` and `ending` (raters 1 and 3), and the expected value sits away from the assert (rater 1).
- **pytest.** Strong: the shortest files, and the easiest to extend (3 of 3). Its seed-1 line shows the cause it got, and points at `str.format` (3 of 3). Weak: it passes seed 2, because its check reads `format_pct()` (3 of 3). Copies of the long `ValueError` message bury its failure line (3 of 3). Its fixtures sit in `conftest.py`, where the type checkers find 9 or 10 errors (3 of 3).
- **oxitest.** Strong: both type checkers are clean (3 of 3), and the assert messages state the intent (3 of 3). It keeps the reset after the test (3 of 3). Weak: its seed-1 line shows `value: False` and never the cause (3 of 3), and it passes seed 2 (3 of 3). `-vv` prints only dots (3 of 3). An assert with no message stops the run (3 of 3). The port dropped `length` from `_create_progress` (raters 1 and 2), and `length=4` then passed for the wrong reason (rater 2).

Both forms share the rest: a runner of about 3,600 lines (3 of 3), and each passing `raises` prints the whole message of loguru (3 of 3). Each case prints `⚠ reads the private name _create_progress` (raters 1 and 2). A copy of the original's `_create_progress` is refused when a caller gives it no keyword argument, as its loop runs no round (rater 3). A test whose act is empty, with the call inside the assert, passes (rater 3). A `raises` needs no `match=` when the test checks `caught.value` (raters 1 and 3).

## What this round chose

- **The port of "main" is the one its porter wrote,** and it passes seed 2. The person chose it over a port told to write a literal; "main" gets no score on criterion 8 for seed 2.
- **Both versions refuse a test with no case that compares to an input,** as `main` does.
- **The line of a refused type is this build's:** `the expected value computes \`type(other)\`, and isinstance takes a class by its name`, in the frame of the runner's line of a computed expected value. A case that gives the type a computed value gets `gives kind=…, the class of an isinstance, which computes …`.
- **A failed `isinstance` whose type holds an input shows the class by its `__qualname__`:** `kind=app.Order` shows `Order`.
- **loguru's `test_add_option_format.py` is that of [`../rating-1457/benchmark`](../rating-1457/benchmark), the same in both versions;** it holds no `isinstance`, `startswith` or `endswith`, so the seven criteria judge the two other files.
- **The test of click is click `e38188e9`'s, L216-L227, run on click 8.5.1.** The test of loguru is loguru `28349be`'s, L259-L266, run on loguru 0.8.0.

## Rough edges of this build

- **Every run command sets `PYTHONDONTWRITEBYTECODE=1`.** click imports `_termui_impl` inside a case, and the form's watch of the tree counts its `.pyc`. Without it, seed 2 failed both forms by `[file-left-in-tree]`, and not by a check. The notes of the "main" port said so in a section "The first run", which the build left out.
- **The port of "named-expected" checks the literal `"  0%"`** where the original reads `progress.format_pct()`; its porter says so in its notes.
- **`isinstance(order, 5)`:** "main" reports a `TypeError` of the act, and "named-expected" says `computes \`5\``. No port holds it.
- **`run.py` of "main" carried the comment `# any expression, as main has it`.** It was removed before the raters ran.
- **The path of the eval folder holds the issue's number,** and rater 2 named it in the first line of its report. No rater could read the issue: the prompt forbids the web and git.
- **The notes of the oxitest port** name `tests/__fixtures__.py` for the file at `tests/loguru/__fixtures__.py` (rater 3).

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of [the version "pieces" of the rating of `raises` and `warns`](../rating-1616/forms/pieces); [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the probes | [`probes/run.sh`](probes/run.sh), with [`probes/output.txt`](probes/output.txt) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, click 8.5.1 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | loguru's `test_add_option_format.py` from [`../rating-1457/benchmark/`](../rating-1457/benchmark), the same in both versions; the two other files from [`ports/`](ports), each written by a fresh context that read only its version's rules; each version passes 24 |
| the blind folders | [`ratings/build_blind.sh`](ratings/build_blind.sh); the draw of the letters is [`ratings/KEY.txt`](ratings/KEY.txt) |
| the seeds | [`ratings/seed.py`](ratings/seed.py) |
| the prompt | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md) |
| the scores | [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`ratings/rater2_scores.md`](ratings/rater2_scores.md), [`ratings/rater3_scores.md`](ratings/rater3_scores.md) |
