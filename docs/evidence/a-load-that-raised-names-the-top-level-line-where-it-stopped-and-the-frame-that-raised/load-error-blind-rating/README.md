# The blind rating of the lines that name where a module raised as it loaded. Never merge.

Three raters, each in a fresh context, scored four forms beside pytest and oxitest.
The four forms run one port, and differ only in the lines under the project error of a test file whose import raised:

- **none:** no line, as on `main`.
- **innermost:** `raised in f() at path:N`, the innermost frame outside Python's standard library, as under a `raised` line of a test.
- **module:** `at path:N`, the line at the top of the file that ran when the raise came.
- **both:** the line of "module", then the line of "innermost" when it names another frame.

Each rater ran each version with three seeds, one at a time, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
[The spec](https://github.com/kalonji-tools/purba/issues/1517) names criterion 8 alone.

| 8. what the line tells | pytest | oxitest | none | innermost | module | both |
|---|--:|--:|--:|--:|--:|--:|
| 8a. `reset_logger` raises | 5.00 (5 · 5 · 5) | 2.67 (3 · 2 · 3) | 2.00 (2 · 2 · 2) | 5.00 (5 · 5 · 5) | 3.67 (4 · 3 · 4) | 5.00 (5 · 5 · 5) |
| 8b. `remove(12345)` raises inside loguru | 4.00 (4 · 4 · 4) | 2.67 (3 · 2 · 3) | 2.00 (2 · 2 · 2) | 3.00 (3 · 3 · 3) | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) |
| 8c. a module that the file imports raises | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 1.67 (2 · 1 · 2) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |

Each rater gave "both" a score at least as high as each other form on each seed.
On 8b, no form names the tester's line that called `remove(12345)`, and pytest does (3 of 3).

## The seeded breaches

A ✓ marks a line that a fresh probe confirmed, in fresh copies of the ports ([`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/seed.py`](ratings/seed.py)).

| the seed | pytest | oxitest | none | innermost | module | both |
|---|---|---|---|---|---|---|
| (a) | `ERROR at setup of …` ×20, `> raise RuntimeError("seeded")` at `conftest.py:9`, exit 1 ✓ | `Error in fixture 'reset_logger': seeded` ×20, with no type and no line, exit 1 ✓ | `project error: RuntimeError: seeded`, exit 1 ✓ | `raised in reset_logger() at …test_add_option_format.py:11`, exit 1 ✓ | `at …test_add_option_format.py:19`, the call at the top, exit 1 ✓ | `at …:19`, then `raised in reset_logger() at …:11`, exit 1 ✓ |
| (b) | `> loguru.logger.remove(12345)` at `conftest.py:9`, then loguru's `remove()` source, ×20, about 970 lines; exit 1 ✓ | `Error in fixture 'reset_logger': There is no existing handler with id 12345` ×20, exit 1 ✓ | `project error: ValueError: There is no existing handler with id 12345`, exit 1 ✓ | `raised in remove() at <venv>/lib/python3.12/site-packages/loguru/_logger.py:1109`, exit 1 ✓ | `at …:19`, exit 1 ✓ | `at …:19`, then `raised in remove() at <venv>/…/_logger.py:1109`, exit 1 ✓ |
| (c) | `ERROR collecting …`, `test_configure.py:1` then `seeded.py:1`; the run stops, exit 2 ✓ | beside the file: `ModuleNotFoundError`; at the root: a traceback from oxitest's loader through `import seeded` to `seeded.py`, `collected 0 items`, exit 3 ✓ | `project error: RuntimeError: seeded`, exit 1 ✓ | `raised in <module>() at tests/freezegun/seeded.py:1`, exit 1 ✓ | `at tests/freezegun/test_configure.py:N`, the import, exit 1 ✓ | `at …test_configure.py:N`, then `raised in <module>() at tests/freezegun/seeded.py:1`, exit 1 ✓ |

Each form also prints `file::test blocked: file did not load` for each test of the file ✓.

## The strong and the weak points

As the raters wrote them, with the number of raters who named each.

- **both**
  - strong: two short lines name the line of the tester's file and the frame that raised (3 of 3)
  - weak: in (b), neither line names the tester's line 11 that called `remove(12345)` (3 of 3)
- **innermost**
  - strong: the exact line of a raise in the tester's code: `reset_logger() at …:11`, `seeded.py:1` (3 of 3)
  - weak: in (b), it names only loguru's frame, at an absolute path in site-packages, and no line of the tester's file (3 of 3)
  - weak: in (c), it does not name the line that imports `seeded` (3 of 3)
- **module**
  - strong: its line is always in the tester's file, even when a library raised (3 of 3)
  - weak: it never names the line that raised; in (a) and (b) the tester opens `reset_logger` to find it, and in (c) it does not name `seeded.py` (3 of 3)
- **none**
  - strong: the type and the message (3 of 3), and each test as blocked (raters 1 and 3)
  - weak: no place at all; in (c), nothing points to `seeded.py` (3 of 3)
- **pytest**
  - strong: the source line and `file:line` of each raise, and the chain of the import in (c) (3 of 3)
  - weak: the block repeats for each of the 20 items, and in (b) each block holds loguru's `remove()` source, about 970 lines (3 of 3)
  - weak: in (c), the whole run stops, and no loguru test runs (raters 2 and 3)
- **oxitest**
  - strong: it names the fixture (3 of 3), and that it raised in setup (raters 1 and 3)
  - weak: a fixture that raises prints no type, no file and no line, and the hint names "the exception above", which never prints (3 of 3)

## Faults of this runner and this kit, not of a form

- **The count contradicts the blocked lines.** It says `0 blocked · 1 file refused` under the blocked lines, and the cases of the file leave the count (3 of 3). The spec kept the count of the runner.
- **"file refused" clashes with `FORM.md`,** where a refusal is the test's fault (3 of 3).
- **The blocked lines name the tests, not the cases:** 8 lines for loguru's 20 cases (3 of 3).
- **The four forms share one runner.** Rater 2 read `run.py` and saw that the forms differ only in `load_lines()`. Rater 3 saw that their `FORM.md` differ in one item.
- **oxitest imports no module beside a test file.** Each rater moved `seeded.py` to the root, as the prompt says, and scored that run (3 of 3).
- **The oxitest wheel is an editable install.** Its traceback names oxitest's loader in a source checkout outside the venv (3 of 3).

## How it ran

| what | where |
|---|---|
| the forms | `run.py` of this folder's parent, at the commit of this folder, which prints the project error of a file whose import raised, then the lines of the form, then a blocked line for each test. [`rules/derive.py`](rules/derive.py) puts `rules/load_<form>.py` in place of `load_lines()`, so the runner of a form holds that form alone, and writes [`rules/FORM_<form>.md`](rules/FORM_both.md): [`../rating-1493/rules/FORM_top.md`](../rating-1493/rules/FORM_top.md) with one item on that report. `cases.py` is [that of the rating of a test with cases that keeps no default](../rating-1457/rules/cases_none.py) |
| the venv | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, freezegun 1.5.5 ([`../rating-1493/ratings/mkvenv.sh`](../rating-1493/ratings/mkvenv.sh)) |
| the ports | those of the rating of a reset at the top of the module, as they are: [`pytest`](../rating-1493/benchmark/pytest), [`top`](../rating-1493/benchmark/top) for the four forms, and [`oxitest`](../rating-1493/benchmark/oxitest). Each version passes 25 of 25 with no seed. The raters got no `NOTES.md` and no output of a type checker |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`ratings/redteam.sh`](ratings/redteam.sh), in fresh copies of the ports ([`ratings/redteam.txt`](ratings/redteam.txt)) |
