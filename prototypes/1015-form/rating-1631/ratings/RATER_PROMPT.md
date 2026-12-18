# The prompt each rater got

The prompt of the rating of `raises` and `warns` ([`RATER_PROMPT.md`](../../rating-1616/ratings/RATER_PROMPT.md)), with these changes:

- The files: two tests of click's `test_testing.py` in place of one test of click's `test_options.py`. The original runs under click's and loguru's own pytest setting, `filterwarnings = ["error"]`.
- Two seeds, each in click's `isolated_filesystem`. Each note says what the seed changed in click, and not the verdict that the tester meant.
- Criterion 8 scores the printed lines of each seed, whatever the exit code; a seed that passes keeps its score.
- Criteria 3 and 6 name the case and the behaviour of [the spec](https://github.com/kalonji-tools/purba/issues/1631) for click's file.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and two tests of click's `test_testing.py` (2 test functions, 2 items), have been ported into three other Python test forms. Score all four versions. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, the fixtures they use from their projects' conftests, the pytest setting of both projects (`pyproject.toml`), and the code under test, loguru and click, under `app/`.
- `PORT_K/`, `PORT_M/` and `PORT_T/` — the three ports. Each version is one project that holds both files under `tests/`, and the code under test under `app/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Two ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command and the type checkers' commands (a shared venv with pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0 and click 8.5.1 is at `<eval>/.venv/`; do not install anything). Run things; do not rate from reading alone.

**The two seeds.** In each version, in a copy of its folder, make each of these changes in the code under test, in `app/click/testing.py`, each alone. Run it, and keep what the run printed, on stdout and on stderr, and its exit code. In the method `isolated_filesystem`, put the lines of each seed directly after the `warnings.warn(…)` call that is already there, and before `cwd = os.getcwd()`.
1. Add:
       if temp_dir is not None:
           warnings.warn("'temp_dir' is deprecated", DeprecationWarning, stacklevel=3)
   Note: click now also deprecates the `temp_dir` argument of `isolated_filesystem`.
2. Add:
       warnings.warn(
           "'isolated_filesystem' changes the working directory of every thread",
           RuntimeWarning,
           stacklevel=3,
       )
   Note: each call of `isolated_filesystem` now also warns that it changes the working directory of every thread.
Where a version has no counterpart of a seed, say so, and run the nearest thing you find, and name it.

**Criteria — score each version 1–5 (5 = best; on criteria 4 and 5, 5 = simplest). Give each score its evidence: a `file:line`, a quoted line, a measured number, or real output.**
8. **What the line tells** (first) — for each seed: from the printed lines alone, what happened, and what to change? Score how well the lines tell it, one score per seed, whatever the exit code.
1. **Readability** — how easily a Python developer who is new to the form scans each ported test file and follows it.
2. **Clarity** — how clearly the code alone shows the intent of each test: what it puts in, what it checks and expects, and what a failure on the screen means.
3. **Ease of use** — how easily you add the case below and a test that you pick, what the type checkers report, and how much the framework's errors help. Do this for real in each version, in both files:
   - loguru: add one new case to the `test_invalid_format` cases: format `None`. loguru raises `TypeError`, whose message names `NoneType`.
   - click: add one new test beside the originals: it writes a file inside `runner.isolated_filesystem()`, and checks that the file is gone after the block ends.
   Then add one new test of your own choosing to each file.
4. **Complexity for the tester** — the concepts, the rules and the special names that a tester must learn to write the ported test files.
5. **Complexity of the implementation** — what the framework must hold: its runner code where the folder holds it, else what its published API demands and what the port works around.
6. **Minimum working test** — write, in each version, the smallest test that passes for each behaviour below. Save each under `_review/`, run it, and report its non-blank lines, its imports, and the names that a tester must know.
   - loguru: `logger.add(writer, filter=filter)`, with the built-in `filter()`, raises `ValueError`, whose message says "most likely a mistake".
   - click: `runner.isolated_filesystem()` makes its directory the working directory inside the block.
7. **Fidelity** (ports only; the original is the reference) — how much each port still tests what each original test tests, and what it checks less, more or in another way.

**Report** (your final answer, plain text, under ~1800 words):
1. A table: the four versions × criterion 8 on seeds 1 and 2, then criteria 1 to 7, each cell a score (or "no counterpart").
2. For each version, the evidence of each score of criterion 8: one line per seed, the printed line (quoted, shortened), the exit code, and what it told you. Then the evidence of each of criteria 1 to 7.
3. Per version, 3–5 lines: its strong and its weak points, each with evidence.
4. The minimum-working-test counts.
5. Any bug or rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
