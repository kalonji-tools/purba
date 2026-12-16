# The prompt each rater got

The prompt of the rating of a fixture's lines ([`RATER_PROMPT.md`](../../rating-1548/ratings/RATER_PROMPT.md)), with these changes:

- Six seeds of a raise that Python can explain, in place of six seeds of a fixture, a stock or a case that the runner refuses. Each seed is scored alone on criterion 8.
- Four ports in place of five.
- Each seed changes flaskr's files.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and flaskr's `test_blog.py` (8 test functions, 12 items), have been ported into other Python test forms. This round scores no ported file. It scores what each version tells a tester when a fixture, a test or a test file raises because of a mistake in it. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, the fixtures they use from their project's conftest, and the flaskr app under `app/`.
- `PORT_K/`, `PORT_M/`, `PORT_Q/` and `PORT_T/` — four ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Three ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with Python 3.12, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0 and flask 3.1.2 is at `<eval>/.venv/`; do not install anything). Run things; do not rate from reading alone.

**The six seeds.** In each version, in a copy of its folder, make each of these changes, each alone, in the flaskr files: `tests/flaskr/test_blog.py`, or the file where that version keeps the flaskr fixtures. Run it, and keep what the runner printed and its exit code.
1. Make the fixture `client` call `app.test_clint()` in place of `app.test_client()`.
2. In the build of the flaskr app (its `sample`, or its code before the `yield`), call `get_db().executscript(_data_sql)` in place of `get_db().executescript(_data_sql)`.
3. In `test_index`, write `clinet.get("/")` in place of the first `client.get("/")`.
4. In the file that imports `create_app` from `flaskr`, import `create_ap` in its place: `from flaskr import create_ap`.
5. In the build of the flaskr app, right after `create_app(…)`, read the path of the database, and add a note to the error when it fails:
       try:
           self.path = app.config["DATABSE"]
       except KeyError as error:
           error.add_note("create_app sets DATABASE from the test config")
           raise
   (In a plain function, write `path = …` in place of `self.path = …`.)
6. In `test_author_required`, write `client.fetch("/")` in place of `client.get("/")`, where the test reads the index page.
Where a version has no counterpart of a seed, say so, and run the nearest thing you find, and name it. Where a version runs a seed with no fault, say so: that seed gets no score for that version.

**Criterion — score each version 1–5 (5 = best) on each seed, each score with its evidence (a `file:line`, a quoted line, a measured number, or real output):**
8. **What the line tells** — for each seed: from the printed lines alone, what went wrong, which fixture, test or file to change, and what to change? Score how well the lines tell it.

**Report** (your final answer, plain text, under ~1600 words):
1. A table: the five versions × seeds 1 to 6, each cell a score or "no fault".
2. For each version, the evidence of each score: one line per seed, the printed line (quoted, shortened) and what it told you.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
