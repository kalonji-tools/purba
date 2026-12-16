# The prompt each rater got

The prompt of the rating of the line of a key given to a test that takes no input ([`RATER_PROMPT.md`](../../rating-1566/ratings/RATER_PROMPT.md)), with these changes:

- Five versions in the form, in place of three.
- In oxitest, each seed is a `parametrize` with two cases, since strict mode stops a `parametrize` with one case before it reads its fields.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Three real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items), flaskr's `test_blog.py` (8 test functions, 12 items) and flaskr's `test_factory.py` (2 test functions, 2 items), have been ported into other Python test forms. This round scores no ported file. It scores what each version tells a tester when a case (one set of inputs that a test runs with) is written wrong. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, the fixtures they use from their project's conftest, and the flaskr app under `app/`.
- `PORT_K/`, `PORT_M/`, `PORT_Q/`, `PORT_R/`, `PORT_T/` and `PORT_W/` — six ports. Each version is one project that holds the three files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Five ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0 and flask 3.1.2 is at `<eval>/.venv/`; do not install anything). Run things; do not rate from reading alone.

**The three seeds.** In each version, in a copy of its folder, make each of these changes in `tests/flaskr/test_factory.py`, each alone. Run it, and keep what the runner printed and its exit code. In the five ports in a form with `case`, write the case on one line directly under `test_config`, and import `case` if the file does not import it.
1. A case of `test_config` that gives it `testing=True`: `testing_on = case(test_config, testing=True)`.
2. A case of `test_config` that gives it `testing=True` and `expected=True`: `testing_on = case(test_config, testing=True, expected=True)`.
3. `test_config` takes `**config`, and a case gives it `TESTING=True`: `def test_config(**config)`, and `testing_on = case(test_config, TESTING=True)`.

In `ORIGINAL_pytest`, each seed is a `@pytest.mark.parametrize` on `test_config` with the same names and values: `parametrize("testing", [True])`, `parametrize(("testing", "expected"), [(True, True)])`, and, with `def test_config(**config)`, `parametrize("TESTING", [True])`. In the oxitest port, each seed is an `@oxi.parametrize` on `test_config` with two cases, `testing_on` with the seed's names and values and `testing_off` with each `True` made `False`, each an instance of a frozen dataclass whose fields are the seed's names. Where a version runs a seed with no fault, say so: that seed gets no score for that version.

**Criterion — score each version 1–5 (5 = best) on each seed, each score with its evidence (a `file:line`, a quoted line, a measured number, or real output):**
8. **What the line tells** — for each seed: from the printed lines alone, what went wrong, which case or test to change, and what to change? Score how well the lines tell it.

**Report** (your final answer, plain text, under ~1800 words):
1. A table: the seven versions × seeds 1 to 3, each cell a score or "no fault".
2. For each version, the evidence of each score: one line per seed, the printed line (quoted, shortened) and what it told you.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
