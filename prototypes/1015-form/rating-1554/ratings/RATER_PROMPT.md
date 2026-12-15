# The prompt each rater got

The prompt of the rating of a stock's lines ([`RATER_PROMPT.md`](../../rating-1551/ratings/RATER_PROMPT.md)), with these changes:

- Seven seeds of a case that is written wrong, in place of eight seeds of a stock. Each seed is scored alone on criterion 8.
- The seeds change loguru's file or flaskr's file, and the last adds a module. No seed pastes code from a file of its own.
- pytest and oxitest are scored on seeds 1, 3 and 4 only.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and flaskr's `test_blog.py` (8 test functions, 12 items), have been ported into other Python test forms. This round scores no ported file. It scores what each version tells a tester when a case (one set of inputs that a test runs with) is written wrong. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, the fixtures they use from their project's conftest, and the flaskr app under `app/`.
- `PORT_K/`, `PORT_M/`, `PORT_Q/`, `PORT_T/` and `PORT_W/` — five ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Four ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0 and flask 3.1.2 is at `<eval>/.venv/`; do not install anything). Run things; do not rate from reading alone.

**The seven seeds.** In each version, in a copy of its folder, make each of these changes, each alone. Run it, and keep what the runner printed and its exit code. The names below are those of the four ports in a form with `case`.
1. In `tests/flaskr/test_blog.py`, drop `path="/1/delete"` from the case `login_required_delete`, so that it leaves out the input `path`.
2. In `tests/loguru/test_add_option_format.py`, give the case `format_level_twice` its inputs through a dict. On the line above it, bind `level_twice = {"message": "c", "format": "{level} {message} {level}", "expected": "DEBUG c DEBUG\n", "writer": use(writer)}`, and write `format_level_twice = case(test_format, **level_twice)`.
3. In `tests/flaskr/test_blog.py`, in the case `exists_required_update`, write the key `pth="/2/update"` in place of `path="/2/update"`.
4. In `tests/loguru/test_add_option_format.py`, add `level="DEBUG"` to the case `format_no_field`.
5. In `tests/loguru/test_add_option_format.py`, in the case `format_message`, write `expected="Message: {}\n".format("a")` in place of `expected="Message: a\n"`.
6. In `tests/loguru/test_add_option_format.py`, give the input `writer` of `test_format` the default `= use(writer)`.
7. Add `tests/loguru/test_more.py`, a module that holds a case of `test_format`:

       from cases import case, use
       from test_add_option_format import test_format, writer

       format_question = case(
           test_format, message="g", format="{message}?", expected="g?\n", writer=use(writer)
       )

Where a version has no counterpart of a seed, say so, and run the nearest thing you find, and name it. Where a version runs a seed with no fault, say so: that seed gets no score for that version. Score `ORIGINAL_pytest` and the oxitest port on seeds 1, 3 and 4 only, and mark seeds 2 and 5 to 7 "not scored" for them.

**Criterion — score each version 1–5 (5 = best) on each seed, each score with its evidence (a `file:line`, a quoted line, a measured number, or real output):**
8. **What the line tells** — for each seed: from the printed lines alone, what went wrong, which case, test or module to change, and what to change? Score how well the lines tell it.

**Report** (your final answer, plain text, under ~1800 words):
1. A table: the six versions × seeds 1 to 7, each cell a score, "no fault" or "not scored".
2. For each version, the evidence of each score: one line per seed, the printed line (quoted, shortened) and what it told you.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
