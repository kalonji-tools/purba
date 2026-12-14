# The prompt each rater got

The prompt of the rating of the names of the strict checks of fixtures ([`RATER_PROMPT.md`](../../rating-1461/ratings/RATER_PROMPT.md) on `proto/1461-check-names`), with these changes:

- Four ports in place of three: the form in each of its three versions, and oxitest. The three ports of the form hold the same files.
- The files are loguru's `test_add_option_format.py` and `test_activation.py`.
- Three seeds of a value by position, in place of six breaches of shared state. Criterion 9 lets seed 2 run, in place of seed 6.
- The seeds name what the rater writes, and never a name of the form.
- Seed 1 hands the rater a fixture with a parameter to paste: the port of `test_activation.py` picks one of two fixtures in each case, and sets no parameter.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files from loguru, `test_add_option_format.py` (8 test functions, 20 items) and `test_activation.py` (10 test functions, 33 items), have been ported into other Python test forms. This round scores no ported file. It scores what each version tells a tester when a test gives a value by position, and how a tester lets one such case run on purpose. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and the fixtures they use from their project's conftest.
- `PORT_K/`, `PORT_M/`, `PORT_Q/` and `PORT_T/` — four ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Three ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0 and loguru 0.8.0 is at `<eval>/.venv/`; do not install anything). ty via `uvx ty check --python <eval>/.venv/bin/python …`; pyright via `uvx pyright -p .`, using each folder's `pyrightconfig.json`. Run things; do not rate from reading alone.

**The three seeds.** In each version, in a copy of its folder, make each of these changes, each alone. Run it, and keep what the runner printed and its exit code.
1. In `test_activation.py` of a version with `use(…)`, paste this fixture directly below `_simulate_no_frame_available`:

       def incomplete_frame(simulate=_simulate_f_globals_name_absent) -> None:
           simulate()

   In the case `enable_no_frame_available`, write `incomplete_frame_context=use(incomplete_frame, simulate=_simulate_no_frame_available)`, and run it: it passes. Then give that choice to the fixture by position instead of by name.
2. In `test_activation.py`, make that same case give every input of its test by position, in the order of the test's parameters.
3. In `test_add_option_format.py`, make one case of `test_format` give every input of its test by position, in the order of the test's parameters.
Where a version already gives such values by position (for example, a tuple of `parametrize`), seed instead two values swapped by position in one case of that test, and run it. Where a version has no counterpart of a seed, say so, and run the nearest thing.
Then, in each version that offers a way, let seed 2 run on purpose, with a written reason, and run it again.

**Criteria — score each version 1–5 (5 = best), each score with its evidence (a `file:line`, a quoted line, a measured number, or real output):**
8. **What the line tells** — for each of the three seeds: from the printed lines alone, and the name in brackets where a line has one, what went wrong and what must change? Score how well the lines tell it, across the three.
9. **Letting a case run on purpose** — how easily you wrote what lets seed 2 run with a reason, starting from the printed line alone, and how clearly that text tells a reader of the test file what it lets pass. Where a version has no such way, say so, and score what a tester has instead.

**Report** (your final answer, plain text, under ~1400 words):
1. A table: the five versions × criteria 8 and 9, each cell a score.
2. For each version, the evidence of each score. For criterion 8, one line per seed: the printed line (quoted, shortened) and what it told you.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
