# The prompt each rater got

The prompt of the rating of a value by position ([`RATER_PROMPT.md`](../../rating-1526/ratings/RATER_PROMPT.md)), with these changes:

- Five ports in place of four: the form in each of its four versions, and oxitest. The four ports of the form hold the same files.
- Three seeds of three kinds, in place of three values by position: a case that gives its inputs by position, a test that leaves a file, and a case with no name. Criterion 9 lets seed 1 run.
- Criterion 9 comes before criterion 8.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files from loguru, `test_add_option_format.py` (8 test functions, 20 items) and `test_activation.py` (10 test functions, 33 items), have been ported into other Python test forms. This round scores no ported file. It scores what each version tells a tester when a test breaks a rule of its form, and how a tester lets one such case run on purpose. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and the fixtures they use from their project's conftest.
- `PORT_K/`, `PORT_M/`, `PORT_Q/`, `PORT_T/` and `PORT_W/` — five ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Four ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0 and loguru 0.8.0 is at `<eval>/.venv/`; do not install anything). ty via `uvx ty check --python <eval>/.venv/bin/python …`; pyright via `uvx pyright -p .`, using each folder's `pyrightconfig.json`. Run things; do not rate from reading alone.

**The three seeds.** In each version, in a copy of its folder, make each of these changes, each alone. Run it, and keep what the runner printed and its exit code.
1. In `test_activation.py`, make the case `enable_no_frame_available` give every input of its test by position, in the order of the test's parameters.
2. In `test_add_option_format.py`, add `import pathlib` at the top, and make `pathlib.Path("seeded.txt").write_text("x")` the first line of the body of `test_format`.
3. In `test_activation.py`, take the name away from one case of `test_disable`, so that its line holds the case alone, with nothing bound to it.
Where a version already gives such values by position (for example, a tuple of `parametrize`), seed 1 instead swaps two values by position in one case of that test. Where a version has no counterpart of a seed, say so, and run the nearest thing.
Then, in each version that offers a way, let seed 1 run on purpose, with a written reason, and run it again.

**Criteria — score each version 1–5 (5 = best), each score with its evidence (a `file:line`, a quoted line, a measured number, or real output):**
9. **Letting a case run on purpose** — how easily you wrote what lets seed 1 run with a reason, starting from the printed lines alone, and how clearly that text tells a reader of the test file what it lets pass. Where a version has no such way, say so, and score what a tester has instead.
8. **What the line tells** — for each of the three seeds: from the printed lines alone, and the name in brackets where a line has one, what went wrong and what must change? Score how well the lines tell it, across the three.

**Report** (your final answer, plain text, under ~1400 words):
1. A table: the six versions × criteria 9 and 8, each cell a score.
2. For each version, the evidence of each score. For criterion 8, one line per seed: the printed line (quoted, shortened) and what it told you.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
