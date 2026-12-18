# The prompt each rater got

The prompt of [the rating of an input inside the expected value](https://github.com/kalonji-tools/purba/blob/9826be00/prototypes/1015-form/rating-1627/ratings/RATER_PROMPT.md), with these changes:

- The files: loguru's `test_not_formattable_message` and click's `test_progressbar_format_progress_line_with_show_func`, in place of click's `test_intrange_default_help_text`.
- The seven criteria judge the two files where the ports of the two forms differ, and leave out loguru's `test_add_option_format.py`.
- Criterion 8 scores two seeds, one in loguru's code and one in click's.
- Criteria 3 and 6 name the cases and the behaviours of [the spec](https://github.com/kalonji-tools/purba/issues/1633).

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Three real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items), one test of loguru's `test_formatting.py` (1 test function, 2 items) and one test of click's `test_termui.py` (1 test function, 2 items), have been ported into three other Python test forms. Score all four versions. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and the code under test, loguru and click, under `app/`.
- `PORT_K/`, `PORT_M/` and `PORT_T/` — the three ports. Each version is one project that holds the three files under `tests/`, and the code under test under `app/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Two ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command and the type checkers' commands (a shared venv with pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0 and click 8.5.1 is at `<eval>/.venv/`; do not install anything). Run things; do not rate from reading alone.

**Which files each criterion judges.** Criteria 1 to 7 judge two files in each version: loguru's `tests/loguru/test_formatting.py` and click's `tests/click/test_termui.py`, with any fixture file each one uses. Read loguru's `test_add_option_format.py` too, but do not score it.

**The two seeds.** In each version, in a copy of its folder, make each of these changes in the code under test, under `app/`, each alone. Run it, and keep what the runner printed and its exit code. Each seed has a note: the verdict that the tester meant.
1. In `app/loguru/_logger.py`, replace `with try_formatting(KeyError, IndexError, AttributeError, ValueError):` with `with try_formatting(TypeError, KeyError, IndexError, AttributeError, ValueError):`, and in the line below it replace `message.format(*args, **kwargs)` with `str.format(message, *args, **kwargs)`. A message that is no string then gives the cause `TypeError` without colors, where it meant `AttributeError`.
2. In `app/click/_termui_impl.py`, replace `return f"{int(self.pct * 100): 4}%"[1:]` with `return f"{int(self.pct * 100): 4}"[1:]`. A bar's line then ends with `"  0"`, where it meant `"  0%"`.
Note, for each seed: the code changed, and the tester meant the run to fail.
Where a seed's run passes, say so: that seed gets no score on criterion 8 for that version.

**Criteria — score each version 1–5 (5 = best; on criteria 4 and 5, 5 = simplest). Give each score its evidence: a `file:line`, a quoted line, a measured number, or real output.**
3. **Ease of use** (first) — how easily you add the cases below and a test that you pick, what the type checkers report, and how much the framework's errors help. Do this for real in each version:
   - in loguru's file: the message `None`, with and without colors. Its cause is a `TypeError` with colors, and an `AttributeError` without.
   - in click's file: a bar of 4 items with one done. Its line ends with `" 25%"`.
   Then add one new test of your own choosing to one of the two files.
8. **What the line tells** — for each seed: from the printed lines alone, what went wrong, and what to change? Score how well the lines tell it, one score per seed.
1. **Readability** — how easily a Python developer who is new to the form scans the two ported test files and follows them.
2. **Clarity** — how clearly the code alone shows the intent of each test: what it puts in, what it checks and expects, and what a failure on the screen means.
4. **Complexity for the tester** — the concepts, the rules and the special names that a tester must learn to write the two ported test files.
5. **Complexity of the implementation** — what the framework must hold: its runner code where the folder holds it, else what its published API demands and what the port works around.
6. **Minimum working test** — write, in each version, the smallest test that passes for each behaviour below. Save each under `_review/`, run it, and report its non-blank lines, its imports, and the names that a tester must know.
   - loguru: the message `"{"` with an argument raises a `ValueError`, whose cause is a `ValueError`.
   - click: a bar of 10 items with none done shows a line that ends with `"0%"`.
7. **Fidelity** (ports only; the original is the reference) — how much each port still tests what the original tests, and what it checks less, more or in another way.

**Report** (your final answer, plain text, under ~1800 words):
1. A table: the four versions × criterion 3, criterion 8 on seeds 1 and 2, then criteria 1, 2, 4, 5, 6 and 7, each cell a score (or "passes").
2. For each version, the evidence of criterion 3. Then the evidence of each score of criterion 8: one line per seed, the printed line (quoted, shortened) or the exit code, and what it told you. Then the evidence of each of the other criteria.
3. Per version, 3–5 lines: its strong and its weak points, each with evidence.
4. The minimum-working-test counts.
5. Any bug or rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
