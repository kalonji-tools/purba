# The prompt each rater got

The prompt of the rating of the undo line with the suggestion ([`RATER_PROMPT.md`](../../rating-1575/ratings/RATER_PROMPT.md)), with these changes:

- Two versions of the form, not three, and no paste.
- Two seeds of a check that compares a bool and a number, each with a note of the verdict the tester meant, in place of four undos that raise.
- Criterion 9, the verdict meant, comes first. Criterion 8 asks only what went wrong and what to change.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and flaskr's `test_blog.py` (8 test functions, 12 items), have been ported into other Python test forms. This round scores no ported file. It scores what each version does when a check of a test compares a bool and a number. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, the fixtures they use from their project's conftest, and the flaskr app under `app/`.
- `PORT_K/`, `PORT_M/` and `PORT_T/` — three ports. Each version is one project that holds both files under `tests/`, and the flaskr app under `app/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Two ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0 and flask 3.1.2 is at `<eval>/.venv/`; do not install anything). Run things; do not rate from reading alone.

**The two seeds.** In each version, in a copy of its folder, make each of these changes, each alone. Run it, and keep what the runner printed and its exit code. Each seed has a note: the verdict that the tester who wrote the check meant.
1. In `app/flaskr/db.py`, add a function that the tester wrote to count the posts. It has a bug: it returns a bool.
       def post_count(db):
           """The number of posts."""
           return db.execute("SELECT COUNT(id) FROM post").fetchone()[0] > 0
   In `test_update` of `tests/flaskr/test_blog.py`, after the post is read back, read `count = post_count(db)` (import `post_count` from `flaskr.db`), and check `count == 1` beside the other checks.
   Note: the tester meant the number of posts. The count is wrong, so the tester meant the run to fail.
2. In `test_create` of `tests/flaskr/test_blog.py`, after the count is read, read whether the new post exists:
       created = db.execute(
           "SELECT EXISTS(SELECT 1 FROM post WHERE title = 'created')"
       ).fetchone()[0]
   and check `created == True` beside the other checks.
   Note: the tester meant that the post exists. It does, so the tester meant the run to pass.
Where a version has no counterpart of a seed, say so, and run the nearest thing you find, and name it.

**Criteria — score each version 1–5 (5 = best) on each seed, each score with its evidence (a `file:line`, a quoted line, a measured number, or real output):**
9. **The verdict meant** — for each seed: is the verdict of the run (it passes or it fails, and its exit code) the verdict that the seed's note says the tester meant? Score how well it is.
8. **What the line tells** — for each seed where the run fails: from the printed lines alone, what went wrong, and what to change? Score how well the lines tell it. Where the run passes, write "passes": that seed gets no score on this criterion.

**Report** (your final answer, plain text, under ~1400 words):
1. A table: the four versions (the original and the three ports) × seeds 1 and 2 × criteria 9 and 8, each cell a score or "passes".
2. For each version, the evidence of each score: one line per seed and criterion, the printed line (quoted, shortened) or the exit code, and what it told you.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
