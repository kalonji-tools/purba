# The prompt each rater got

The prompt of the rating of a fixture's refusals and raises ([`RATER_PROMPT.md`](../../rating-1548/ratings/RATER_PROMPT.md)), with these changes:

- Eight seeds of a stock that is written wrong, or that a case leaves changed, in place of six seeds of a fixture, a stock or a case that the runner refuses. Each seed is scored alone on criterion 8.
- Each seed changes flaskr's file, and the first pastes the stock of [`PASTE_stock.py`](PASTE_stock.py).
- pytest and oxitest are scored on seeds 1, 6 and 8 only.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and flaskr's `test_blog.py` (8 test functions, 12 items), have been ported into other Python test forms. This round scores no ported file. It scores what each version tells a tester when a stock (a fixture whose state lives outside the process, such as a database file) is written wrong, or when a test leaves one changed. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, the fixtures they use from their project's conftest, and the flaskr app under `app/`.
- `PORT_K/`, `PORT_M/`, `PORT_Q/`, `PORT_T/` and `PORT_W/` — five ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Four ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
- `PASTE_stock.py` — the code of seed 1.
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0 and flask 3.1.2 is at `<eval>/.venv/`; do not install anything). Run things; do not rate from reading alone.

**The eight seeds.** In each version, in a copy of its folder, make each of these changes, each alone, in `tests/flaskr/test_blog.py` (or the file where that version keeps the flaskr fixtures). Run it, and keep what the runner printed and its exit code. `App` below is the class of the flaskr app in a form with stocks.
1. Paste the code of `PASTE_stock.py`, with its imports, above the line that reads `data.sql`. Make `test_create` and `test_update` each take `users: Path = use(UsersDb)` as their first input. Then, in `test_create`, right after its `client.post(…)`, rename user 1: `with sqlite3.connect(users) as users_db:` and `users_db.execute("update users set name = 'other' where id = 1")`. In a version with no stocks, write a fixture `users` of the same database that, before the test, makes the table, sets user `(1, 'test')` and keeps the largest id, and after the test deletes each row above that id. Give it to `test_create` and `test_update`, with the same rename in `test_create`.
2. Make `App` also subclass `Checkpoints[Flask, int]` (import `Checkpoints` beside `Samples`), so that its app could be restored in place of built again: `class App(Samples[Flask], Checkpoints[Flask, int], Fingerprints[Flask])`.
3. Make `App` subclass `Fingerprints[Flask]` alone.
4. Make `App` subclass `Samples[Flask]` alone, and keep its `fingerprint` method.
5. Misspell the `discard` method of `App` as `dicard`.
6. Make `App.sample` an `async def`. In a version with no stocks, make the `app` fixture an `async def`.
7. Make `App.sample` yield its app in place of returning it, and run the body of `discard` after the `yield`, as a pytest fixture does: `yield app`, then `os.close(self.db_fd)` and `os.unlink(db_path)`.
8. Make the change of seed 7, and also make `App.sample` an `async def`, as an async pytest fixture does. In a version with no stocks, make the `app` fixture an `async def` that yields.
Where a version has no counterpart of a seed, say so, and run the nearest thing you find, and name it. Where a version runs a seed with no fault, say so: that seed gets no score for that version. Score `ORIGINAL_pytest` and the oxitest port on seeds 1, 6 and 8 only, and mark seeds 2 to 5 and 7 "not scored" for them.

**Criterion — score each version 1–5 (5 = best) on each seed, each score with its evidence (a `file:line`, a quoted line, a measured number, or real output):**
8. **What the line tells** — for each seed: from the printed lines alone, what went wrong, which stock or case to change, and what to change? Score how well the lines tell it.

**Report** (your final answer, plain text, under ~1800 words):
1. A table: the six versions × seeds 1 to 8, each cell a score, "no fault" or "not scored".
2. For each version, the evidence of each score: one line per seed, the printed line (quoted, shortened) and what it told you.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
