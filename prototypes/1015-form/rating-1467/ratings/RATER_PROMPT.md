# The prompt each rater got

The prompt of the 1461 rating ([`RATER_PROMPT.md`](../../rating-1461/ratings/RATER_PROMPT.md)), with these changes:

- The ports are those of the 1457 rating ([`benchmark`](../../rating-1457/benchmark)): loguru's `test_add_option_format.py` and flaskr's `test_blog.py`, the form's in its form with no default. The two ports of the form hold the same files.
- Three seeds in place of six. Seeds 1 and 2 break the rule that a test with cases has no default; seed 3 copies a case.
- The rater scores the line of a default and the line of a copied case apart, on criteria 8 and 9.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and flaskr's `test_blog.py` (8 test functions, 12 items), have been ported into other Python test forms. This round scores no ported file. It scores what each version tells a tester when a test with several cases holds one of three seeded faults, and how a tester lets such a fault pass on purpose. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and the fixtures they use from their projects' conftests.
- `PORT_K/`, `PORT_M/` and `PORT_Q/` — three ports. Each version is one project that holds both files under `tests/`, and the flaskr app under `app/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the person who ported it (treat the notes as their claims: verify what matters). Two ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each folder's `RUN.md` gives the exact run command and the type checkers' commands (a shared venv with pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0 and flask 3.1.2 is at `<eval>/.venv/`; do not install anything). Run things; do not rate from reading alone.

**The three seeds.** In each version, in a copy of its folder, seed each of these three faults, each alone. Run it, and keep what the runner printed and its exit code. Where a version has no counterpart of a seed, say so, and run the nearest thing.
1. In loguru's `test_format`, give the parameter `writer` a default that builds the writer the test uses, where the version can, and leave `writer` out of one of its cases.
2. In flaskr's `test_login_required`, give the parameter `path` the default `"/create"`, and keep every case as it is.
3. In flaskr's `test_login_required`, copy the case that posts to `/create` under a new name, and change nothing else.
Then, in each version that offers a way, let seed 3 and one of seeds 1 and 2, your pick, pass on purpose, each with a written reason, and run each again.

**Criteria — score each version 1–5 (5 = best), each score with its evidence (a `file:line`, a quoted line, a measured number, or real output). Score the line of seeds 1 and 2 (a default on a test with cases) and the line of seed 3 (a copied case) apart, on each criterion:**
8. **What the line tells** — from the printed lines alone, and the name in brackets where a line has one, what went wrong and what must change? Score how well the lines tell it.
9. **Letting a breach pass** — how easily you wrote what lets the fault pass with a reason, starting from the printed line alone, and how clearly that text tells a reader of the test file what it lets pass. Where a version has no such way, say so, and score what a tester has instead.

**Report** (your final answer, plain text, under ~1400 words):
1. A table: the four versions × four columns (criterion 8 for a default, criterion 8 for a copied case, criterion 9 for a default, criterion 9 for a copied case), each cell a score.
2. For each version, the evidence of each score. For criterion 8, one line per seed: the printed line (quoted, shortened) and what it told you.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
