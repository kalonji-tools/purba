# The prompt each rater got

The prompt of the rating of the line of a fixture that yields ([`RATER_PROMPT.md`](../../rating-1534/ratings/RATER_PROMPT.md)), with these changes:

- Six seeds of a fixture, a stock or a case that the runner refuses, in place of four seeds of a fixture that yields and of an undo that raises. Each seed is scored alone on criterion 8.
- Five ports in place of four, and no code to paste.
- Seed 5 changes loguru's file; the other seeds change flaskr's.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and flaskr's `test_blog.py` (8 test functions, 12 items), have been ported into other Python test forms. This round scores no ported file. It scores what each version tells a tester when a fixture, a stock or a case is written wrong. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, the fixtures they use from their project's conftest, and the flaskr app under `app/`.
- `PORT_K/`, `PORT_M/`, `PORT_Q/`, `PORT_T/` and `PORT_W/` — five ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Four ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0 and flask 3.1.2 is at `<eval>/.venv/`; do not install anything). Run things; do not rate from reading alone.

**The six seeds.** In each version, in a copy of its folder, make each of these changes, each alone. Seeds 1 to 4 and 6 change `tests/flaskr/test_blog.py` (or the file where that version keeps the flaskr fixtures); seed 5 changes `tests/loguru/test_add_option_format.py`. Run it, and keep what the runner printed and its exit code.
1. Make the parameter through which the flaskr `client` fixture gets the app a parameter with no default: in a form whose fixture writes `app: Flask = use(App)`, write `app: Flask`. In a version where a parameter with no default already names another fixture, rename that parameter of `client` to `ap`, a name that no fixture has.
2. Make the case of `test_create_update_validate` at `/create` give `client` the fixture `auth` as its app, so that `client` reaches `auth`, which reaches `client`: in a form with `case(…)`, write `client=use(client, app=use(auth))` in `validate_create`. In a version with no such case, make `client` take `auth` too, so that `client` and `auth` each take the other.
3. Make `client` call `app.test_clint()` in place of `app.test_client()`.
4. In the fixture of the flaskr app (its `sample`, or its code before the `yield`), right after `create_app(…)`, keep the database path for the cleanup: `self.path = app.config["DATABSE"]` (in a plain function, `path = app.config["DATABSE"]`).
5. In loguru's file, in a form with `case(…)`, replace the four named cases of `test_format` whose format is a string (`format_message`, `format_no_field`, `format_level_twice` and `format_level_attributes`) with one list comprehension bound to one name, which builds them from a list of `(message, format, expected)` tuples, as a pytest parametrize list does.
6. In a form with `case(…)`, make `client` take `use_cookies: bool = True` and pass it on, `app.test_client(use_cookies=use_cookies)`. Then make `validate_create` set it twice, each on its own line: `client=use(client, use_cookies=False)` and `auth=use(auth, client=use(client, use_cookies=True))`.
Where a version has no counterpart of a seed, say so, and run the nearest thing you find, and name it. Where a version runs a seed with no fault, say so: that seed gets no score for that version. Seeds 5 and 6 have no counterpart in a version with no `case(…)`.

**Criterion — score each version 1–5 (5 = best) on each seed, each score with its evidence (a `file:line`, a quoted line, a measured number, or real output):**
8. **What the line tells** — for each seed: from the printed lines alone, what went wrong, which fixture, stock or case to change, and what to change? Score how well the lines tell it.

**Report** (your final answer, plain text, under ~1600 words):
1. A table: the six versions × seeds 1 to 6, each cell a score or "no fault".
2. For each version, the evidence of each score: one line per seed, the printed line (quoted, shortened) and what it told you.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
