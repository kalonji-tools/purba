# The prompt each rater got

The prompt of the 1438 rating ([`RATER_PROMPT.md`](../../rating-1438/ratings/RATER_PROMPT.md)), with these changes:

- Three ports in place of two: the form with each of its two sets of names, and oxitest. The two ports of the form hold the same files.
- Criteria 1 to 7 are gone, because the ports of the form hold the same files.
- Criteria 8 and 9 are new, in place of 1438's. Criterion 8 is what a tester reads: the lines of six seeded breaches. Criterion 9 is what a tester writes: the text that lets one breach pass with a reason.
- The six seeds name each breach by what it does, and never by a name of the form.
- The rater reports no sum, no ranking and no weighting.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and dogpile.cache's `test_dbm_backend.py` cut to four test classes and two of their tests (8 items, all of which share one dbm file), have been ported into other Python test forms. This round scores no ported file. It scores what each version tells a tester when a test breaks one of six rules about shared state, and how a tester lets one such breach pass on purpose. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and the fixtures they use from their projects' conftests.
- `PORT_K/`, `PORT_M/` and `PORT_Q/` — three ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the person who ported it (treat the notes as their claims: verify what matters). Two ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, pytest-mock, oxitest 4.0.0, loguru 0.8.0 and dogpile.cache is at `<eval>/.venv/`; do not install anything). ty via `uvx ty check --python <eval>/.venv/bin/python …`; pyright via `uvx pyright -p .`, using each folder's `pyrightconfig.json`. Run things; do not rate from reading alone.

**The six seeds.** In each version, in a copy of its folder, seed each of these six breaches, each alone, in the dbm file's tests unless it says otherwise. Run it, and keep what the runner printed and its exit code. Where a version has no counterpart of a seed (for example, nothing to remove in seed 1), say so, and run the nearest thing.
1. Remove the one thing that lets the version tell whether the undo of the shared dbm file put it back.
2. Make the expression of a check itself write a key to the dbm file, as in `assert write_and_read(db) == …`.
3. Make a test overwrite a key that the undo does not put back.
4. Give the fixture of the shared dbm file a parameter with a default, and make one case of a test set it.
5. Make a test create, inside its temporary directory, a folder that cannot be removed: a folder that holds a file, with mode `0o500`.
6. Make a loguru test write a file into the folder where the run starts.
Then, in each version that offers a way, let seed 6 pass on purpose, with a written reason, and run it again.

**Criteria — score each version 1–5 (5 = best), each score with its evidence (a `file:line`, a quoted line, a measured number, or real output):**
8. **What the line tells** — for each of the six seeds: from the printed lines alone, and the name in brackets where a line has one, what went wrong and what must change? Score how well the lines tell it, across the six.
9. **Letting a breach pass** — how easily you wrote what lets seed 6 pass with a reason, starting from the printed line alone, and how clearly that text tells a reader of the test file what it lets pass. Where a version has no such way, say so, and score what a tester has instead.

**Report** (your final answer, plain text, under ~1400 words):
1. A table: the four versions × criteria 8 and 9, each cell a score.
2. For each version, the evidence of each score. For criterion 8, one line per seed: the printed line (quoted, shortened) and what it told you.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
