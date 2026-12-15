# The prompt each rater got

The prompt of the rating of the lines of a case ([`RATER_PROMPT.md`](../../rating-1554/ratings/RATER_PROMPT.md)), with these changes:

- Nine seeds of a fixture, a stock or a `use(…)` that is written wrong, in place of seven seeds of a case. Each seed is scored alone on criterion 8.
- Each seed changes flaskr's file, and the last adds a module. No seed pastes code from a file of its own.
- pytest and oxitest are scored on seeds 1 to 5 only, and the rater seeds the nearest fault that it finds where the prompt names none.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and flaskr's `test_blog.py` (8 test functions, 12 items), have been ported into other Python test forms. This round scores no ported file. It scores what each version tells a tester when a fixture (a function or a class that builds an input of a test) is written wrong. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, the fixtures they use from their project's conftest, and the flaskr app under `app/`.
- `PORT_K/`, `PORT_M/`, `PORT_Q/`, `PORT_T/` and `PORT_W/` — five ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Four ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0 and flask 3.1.2 is at `<eval>/.venv/`; do not install anything). Run things; do not rate from reading alone.

**The nine seeds.** In each version, in a copy of its folder, make each of these changes, each alone. Run it, and keep what the runner printed and its exit code. The names below are those of `tests/flaskr/test_blog.py` in the four ports in a form with `use`.
1. Make the fixture `client` an `async def`.
2. Above `client`, add `async def open_client(app: Flask) -> FlaskClient:`, whose body is `return app.test_client()`, and make `client` return `open_client(app)`.
3. Move the block of `App.sample` that creates the database and loads the test data (`with app.app_context(): …`) into a module function `async def load_data(app: Flask) -> Flask` that ends `return app`, and make `sample` end `return load_data(app)`.
4. Move the two lines of `App.discard` into a module function `async def close_database(db_fd: int, app: Flask) -> None` (`os.close(db_fd)` and `os.unlink(app.config["DATABASE"])`), and make the body of `discard` `return close_database(self.db_fd, value)`.
5. In the case `login_required_create`, write `client=use(client, ap=use(App))` in place of `client=use(client)`.
6. Give `App` the method `def __init__(self, config: dict[str, object] | None = None) -> None:`, whose body is `self.config = config or {}`, add `**self.config` to the dict that `sample` gives `create_app`, and in `test_create` write `app: Flask = use(App, config={"SECRET_KEY": "other"})` in place of `app: Flask = use(App)`.
7. Seed 6, with `use(App, {"SECRET_KEY": "other"})` in place of `use(App, config={"SECRET_KEY": "other"})`.
8. Above `App`, add a fixture `def database() -> str:` that runs `db_fd, db_path = tempfile.mkstemp()`, then `yield db_path`, then `os.close(db_fd)` and `os.unlink(db_path)`, and give `App` the method `def __init__(self, db_path: str = use(database)) -> None:`, whose body is `self.db_path = db_path`.
9. Move `App`, `client`, `AuthActions` and `auth`, with the imports and the SQL that they need, into a new module `tests/flaskr/fixtures.py`. In `test_blog.py`, import them with `from fixtures import App, AuthActions, auth, client`. In `fixtures.py`, write the default of the input of `auth` as `use(client, use(App))`.

In `ORIGINAL_pytest/`, the fixtures sit in `tests/flaskr/conftest.py`: seed 1 makes its `client` an `async def` (no async plugin is installed); seed 2 is the same as above; seed 3 moves the block of the fixture `app` that creates the database and loads the test data into `async def load_data(app)`, which ends `return app`, and writes `yield load_data(app)` in place of `yield app`; seed 4 moves the two lines after its `yield` into `async def close_database(db_fd, db_path)`, and calls `close_database(db_fd, db_path)` after the `yield`, with no `await`. For seed 5 in pytest, and for seeds 1 to 5 in the oxitest port, seed the nearest fault that you find, and name it. Where a version runs a seed with no fault, say so: that seed gets no score for that version. Score `ORIGINAL_pytest` and the oxitest port on seeds 1 to 5 only, and mark seeds 6 to 9 "not scored" for them. Add no case and no test of your own.

**Criterion — score each version 1–5 (5 = best) on each seed, each score with its evidence (a `file:line`, a quoted line, a measured number, or real output):**
8. **What the line tells** — for each seed: from the printed lines alone, what went wrong, which fixture, stock or `use(…)` to change, and what to change? Score how well the lines tell it.

**Report** (your final answer, plain text, under ~2000 words):
1. A table: the six versions × seeds 1 to 9, each cell a score, "no fault" or "not scored".
2. For each version, the evidence of each score: one line per seed, the printed line (quoted, shortened) and what it told you.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
