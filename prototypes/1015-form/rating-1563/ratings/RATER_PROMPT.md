# The prompt each rater got

The prompt of the rating of the lines of a stock ([`RATER_PROMPT.md`](../../rating-1551/ratings/RATER_PROMPT.md)), with these changes:

- Five seeds of a stock that is written wrong, in place of eight seeds of a stock that is written wrong or that a case leaves changed. Each seed is scored alone on criterion 8.
- No seed pastes a stock.
- pytest and oxitest are scored on no seed, because no seed is a fault in them.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and flaskr's `test_blog.py` (8 test functions, 12 items), have been ported into other Python test forms. This round scores no ported file. It scores what each version tells a tester when a stock (a fixture whose state lives outside the process, such as a database file) is written wrong. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, the fixtures they use from their project's conftest, and the flaskr app under `app/`.
- `PORT_K/`, `PORT_M/`, `PORT_Q/`, `PORT_T/` and `PORT_W/` — five ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Four ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0 and flask 3.1.2 is at `<eval>/.venv/`; do not install anything). Run things; do not rate from reading alone.

**The five seeds.** In each of the four versions in the form with stocks, in a copy of its folder, make each of these changes, each alone, in `tests/flaskr/test_blog.py`. Run it, and keep what the runner printed and its exit code. `App` below is the class of the flaskr app.
1. Make `App` also subclass `Checkpoints[Flask, int]` (import `Checkpoints` beside `Samples`): `class App(Samples[Flask], Checkpoints[Flask, int], Fingerprints[Flask])`.
2. Make `App` subclass `Samples[Flask]` alone, and keep its `fingerprint` method.
3. Misspell the `discard` method of `App` as `dicard`.
4. Write `App` as pytest's fixture `app` is written: make `App.sample` yield its app in place of returning it, and run the body of `discard` after the `yield` (`yield app`, then `os.close(self.db_fd)` and `os.unlink(db_path)`). Then delete the `discard` method of `App`.
5. Make the changes of seeds 2 and 3 together.
Where a version runs a seed with no fault, say so: that seed gets no score for that version. No seed is a fault in `ORIGINAL_pytest` or in the oxitest port: mark each of their cells "not scored".

**Criterion — score each version 1–5 (5 = best) on each seed, each score with its evidence (a `file:line`, a quoted line, a measured number, or real output):**
8. **What the line tells** — for each seed: from the printed lines alone, what went wrong, which stock to change, and what to change? Score how well the lines tell it.

**Report** (your final answer, plain text, under ~1800 words):
1. A table: the six versions × seeds 1 to 5, each cell a score, "no fault" or "not scored".
2. For each version, the evidence of each score: one line per seed, the printed line (quoted, shortened) and what it told you.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
