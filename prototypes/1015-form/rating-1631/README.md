# The blind rating of a refusal of a warning that the test does not expect, beside a run that lets it pass. Never merge.

Three raters, each in a fresh context, scored the form in each of two versions, beside pytest and oxitest.
The two versions run one runner, and differ in what a warning that the test does not expect does.
[`rules/derive.py`](rules/derive.py) writes each version's `run.py`, `cases.py` and `FORM.md` into [`forms/`](forms).
Each rater seeded two changes of the code under test, each alone, as [the prompt](ratings/RATER_PROMPT.md) says, and scored the seven criteria.

**A round compares only with itself.**

## The versions

| | "main" | "unexpected-warning" |
|---|---|---|
| the filters | Python's default filters: a `DeprecationWarning` does not show | every category shows |
| a warning that the test does not expect | Python's own lines on stderr, above the lines of its case; the case keeps its outcome | a project error of its case, `[unexpected-warning]`, that names each distinct warning, the line of the test that led to it, and the place that warned |
| where it counts | | as a fixture builds, in the act, in a reading, and inside a `warns` that it does not match; a raise that ends the act outranks it; a warning as the file loads is a project error of the file |
| the way out | | `# purba: suppress[unexpected-warning] <reason>` above the test's `def` |

Before the rating, [`probes/`](probes) ran each rule of each version; [`probes/output.txt`](probes/output.txt) holds what each printed.

## The seeds

The lines are those of [`ratings/seed.py`](ratings/seed.py), which edits click's `isolated_filesystem` under `app/` and never a test.
Click deprecates `isolated_filesystem` itself, so the port of "unexpected-warning" suppresses the check on both tests, and the suppression covers each seed's warning too.

| seed | pytest | oxitest | "main" | "unexpected-warning" |
|---|---|---|---|---|
| 1, a `temp_dir` also gives a `DeprecationWarning` | exit 1, `E DeprecationWarning: 'temp_dir' is deprecated` | exit 1, `└ DeprecationWarning: 'temp_dir' is deprecated` | exit 0, nothing printed | exit 0, `⚠ suppressed [unexpected-warning] line 28 gave DeprecationWarning: 'isolated_filesystem' is deprecated …; line 28 gave DeprecationWarning: 'temp_dir' is deprecated (…:28)` |
| 2, each call also gives a `RuntimeWarning` | exit 1, both tests | exit 1, both tests | exit 0, `tests/click/test_testing.py:21: RuntimeWarning: 'isolated_filesystem' changes the working directory of every thread` on stderr, above each case | exit 0, the same `⚠ suppressed` line, with `line 19 gave RuntimeWarning: …` |

## The scores

Criterion 8, what the line tells, comes first, scored on each seed whatever the exit code. 5 is best; on criteria 4 and 5, 5 is simplest.
Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| criterion | pytest | oxitest | main | unexpected-warning |
|---|--:|--:|--:|--:|
| 8, seed 1 | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 1.00 (1 · 1 · 1) | 2.33 (2 · 3 · 2) |
| 8, seed 2 | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 2.67 (3 · 2 · 3) | 2.33 (2 · 3 · 2) |
| 1, readability | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |
| 2, clarity | 3.67 (3 · 4 · 4) | 5.00 (5 · 5 · 5) | 3.67 (4 · 4 · 3) | 3.67 (4 · 4 · 3) |
| 3, ease of use | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.67 (3 · 3 · 2) |
| 4, complexity for the tester | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 5, complexity of the implementation | 3.33 (4 · 3 · 3) | 2.67 (3 · 3 · 2) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 6, minimum working test | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.67 (4 · 3 · 4) | 3.00 (3 · 3 · 3) |
| 7, fidelity | the reference | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |

## Strong and weak points

- **unexpected-warning.** Strong: every warning shows, with the line of the test that led to it (3 of 3). A new click test with no suppression is refused with a line that names its fix (3 of 3). loguru's file fails on any warning with no setting (3 of 3). Weak: one suppression covers every warning of the test, so both seeds pass with exit 0 and the counts of a run with no seed, under a reason written for the old warning (3 of 3). The test now needs click's warning: when click stops warning, the suppression is a project error, where the original passes (3 of 3). "and a test expects a warning by `warns`" reads as if a test expects it (rater 2).
- **main.** Strong: named cases with keyword inputs, and a failure's `expected`, `reading` and `why` (3 of 3). `runner` is typed `CliRunner`, so a checker sees a misspelled method (raters 1 and 2). Weak: seed 1 prints nothing (3 of 3). Seed 2 prints Python's line on stderr with exit 0, and says nothing of what to change (3 of 3). Both files lose the projects' `filterwarnings = ["error"]` (3 of 3).
- **pytest.** Strong: the shortest files; both seeds fail and show the ignore mark that the new message escapes (3 of 3). Weak: the fixtures are out of sight of the test files (3 of 3), and so is the warning setting (raters 1 and 2); each seed's trace prints the docstring of `isolated_filesystem` (3 of 3).
- **oxitest.** Strong: the most faithful port; both seeds fail; each assert states its intent; neither checker finds anything (3 of 3). Weak: `fx.click.runner` is `Any` to both checkers (3 of 3); with no warnings setting, the port carries a decorator of its own, and loguru's file passes a warning with exit 0 (3 of 3).

Both forms share the rest: a rules sheet of 247 lines, a check that compares with a computed value is refused so `x is True` stands in for it, and `writer=use(writer)` in each loguru case (3 of 3).

## What this round chose

- **pytest carries click's and loguru's own `filterwarnings = ["error"]`** ([`ports/pytest/pyproject.toml`](ports/pytest/pyproject.toml)); the person picked it before the raters ran.
- **The click tests are click `e38188e9`'s, L572-L586,** run on click 8.5.1. The rating issue cited L572-L585, which leaves out the last line, `os.rmdir(d)`.
- **"main" prints Python's lines above the lines of the case.** The runner prints each case after every case ran, so the case's process hands its warnings to the report, which writes them on stderr.
- **In "unexpected-warning", a raise that ends the act outranks the warning,** and its warnings are dropped, as a case's line takes the first of the rows that it meets.
- **No port gives a warning as its file loads,** so `suppress-module[…]` was not built.

## Rough edges of this build

- **A check under a `with` whose undo deletes files fails as "the act raised FileNotFoundError"** in both forms (3 of 3). The fork that reads a later check alone runs the undo first, on the disk that both processes share. Each form's port moved the check out of the `with`; with `FORM_ALONE=off` it passes.
- **Both forms drop `os.rmdir(d)`:** the act ends at the first check.
- **In "unexpected-warning", after a raise that ends the act, a suppression of the warning is a project error that "suppresses nothing"** (rater 3), since the build drops the warning.
- **The notes of both forms say the checkers find nothing,** which holds for the click file alone; loguru's file has 11 findings of pyright (3 of 3).
- **The probes alone:** a warning that `warns` sends on names the line of the `with`, and a refused file leaves `sys:1: ResourceWarning` at exit.

## How it ran

| what | where |
|---|---|
| the form | `run.py` and `cases.py` of [the version "pieces" of the rating of `raises` and `warns`](../rating-1616/forms/pieces); [`rules/derive.py`](rules/derive.py) writes each version into [`forms/`](forms) |
| the probes | [`probes/run.sh`](probes/run.sh), with [`probes/output.txt`](probes/output.txt) |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, click 8.5.1 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the ports | loguru's `test_add_option_format.py` from [`../rating-1457/benchmark/`](../rating-1457/benchmark), the forms' from its `none/`; click's two tests from [`ports/`](ports), each written by a fresh context that read only its version's rules; each version passes 22 |
| the blind folders | [`ratings/build_blind.sh`](ratings/build_blind.sh); the draw of the letters is [`ratings/KEY.txt`](ratings/KEY.txt) |
| the seeds | [`ratings/seed.py`](ratings/seed.py) |
| the prompt | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md) |
| the scores | [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`ratings/rater2_scores.md`](ratings/rater2_scores.md), [`ratings/rater3_scores.md`](ratings/rater3_scores.md) |
