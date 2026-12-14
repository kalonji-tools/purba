# The prompt each rater got

The prompt of the rating of a value by position ([`RATER_PROMPT.md`](../../rating-1526/ratings/RATER_PROMPT.md)), with these changes:

- The files are loguru's `test_add_option_format.py` and flaskr's `test_blog.py`, as the rating of a test with cases that keeps no default ported them.
- Four seeds of a fixture that yields and of an undo that raises, in place of three seeds of a value by position. Each seed is scored alone on criterion 8, and criterion 9 is gone.
- Seeds 3 and 4 hand the rater a stock to paste, `PASTE_stock.py`, and the original a fixture to paste, `PASTE_fixture.py`.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and flaskr's `test_blog.py` (8 test functions, 12 items), have been ported into other Python test forms. This round scores no ported file. It scores what each version tells a tester when a fixture's setup or cleanup goes wrong. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, the fixtures they use from their project's conftest, and the flaskr app under `app/`.
- `PORT_K/`, `PORT_M/`, `PORT_Q/` and `PORT_T/` — four ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Three ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
- `PASTE_stock.py` and `PASTE_fixture.py` — code to paste for seeds 3 and 4.
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0 and flask 3.1.2 is at `<eval>/.venv/`; do not install anything). Run things; do not rate from reading alone.

**The four seeds.** In each version, in a copy of its folder, make each of these changes in `tests/flaskr/test_blog.py` (or the file where that version keeps the flaskr fixtures), each alone. Run it, and keep what the runner printed and its exit code.
1. Make the fixture of the flaskr app a plain function that yields the app, then closes and removes its database file after the `yield`, as `ORIGINAL_pytest/tests/flaskr/conftest.py` does. Each test and fixture that took the app takes that function.
2. Make the cleanup of the app's fixture remove the database file a second time, so that it raises `FileNotFoundError`.
3. Paste `PASTE_stock.py` (in a version whose fixtures can subclass `Checkpoints`) or `PASTE_fixture.py` (in the original) below the imports, and make `test_create` and `test_update` each take it as one more input, `users`. Run it: it passes. Then make its cleanup (`restore`, or the code after the `yield`) delete from `user` in place of `users`, a table that does not exist.
4. With the same paste, make `restore` set `self.restored = True`, and make `fingerprint` raise `RuntimeError("seeded")` when `self.restored` is set.
Where a version has no counterpart of a seed, say so, and run the nearest thing you find, and name it. Where a version runs a seed with no fault, say so: that seed gets no score for that version.

**Criterion — score each version 1–5 (5 = best) on each seed, each score with its evidence (a `file:line`, a quoted line, a measured number, or real output):**
8. **What the line tells** — for each seed: from the printed lines alone, what went wrong, which fixture or stock to change, and what to change? Score how well the lines tell it.

**Report** (your final answer, plain text, under ~1400 words):
1. A table: the five versions × seeds 1 to 4, each cell a score or "no fault".
2. For each version, the evidence of each score: one line per seed, the printed line (quoted, shortened) and what it told you.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
