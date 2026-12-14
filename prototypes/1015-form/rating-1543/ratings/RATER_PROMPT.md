# The prompt each rater got

The prompt of the rating of where a line tells how to suppress a check ([`RATER_PROMPT.md`](../../rating-1541/ratings/RATER_PROMPT.md)), with these changes:

- Four ports in place of five: the form in each of its three versions, and oxitest. The three ports of the form hold the same files.
- Two seeds in place of three: a case that gives its inputs by position, whose test carries a decorator, and a new test with no decorator that leaves a file.
- The rater lets each seed run, and counts the runs that it took.
- Criterion 9 is the only criterion.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files from loguru, `test_add_option_format.py` (8 test functions, 20 items) and `test_activation.py` (10 test functions, 33 items), have been ported into other Python test forms. This round scores no ported file. It scores how a tester, starting from what each version prints when a test breaks a rule of its form, lets one such test run on purpose. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and the fixtures they use from their project's conftest.
- `PORT_K/`, `PORT_M/`, `PORT_Q/` and `PORT_T/` — four ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Three ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0 and loguru 0.8.0 is at `<eval>/.venv/`; do not install anything). Run things; do not rate from reading alone.

**The two seeds.** In each version, in a fresh copy of its folder, make each of these changes, each alone. Run it, and keep what the runner printed and its exit code.
1. In `test_activation.py`, make the case `enable_no_frame_available` give every input of its test by position, in the order of the test's parameters. Where a version already gives such values by position (for example, a tuple of `parametrize`), swap two values by position in that case instead.
2. In `test_add_option_format.py`, add `import pathlib` at the top, and add this test at the end of the file:

       def test_seeded() -> None:
           pathlib.Path("seeded.txt").write_text("x")
           assert pathlib.Path("seeded.txt").read_text() == "x"

Then, in each version, for each seed: starting from the printed lines, let the seeded test run on purpose with a written reason, and run again until it does. Count the runs that it took, the first run of the seed included, and keep what each run printed. Where a version has no counterpart of a seed, or no way to let it run, say so, and run the nearest thing. Add no other case and no other test.

**Criterion — score each version 1–5 (5 = best), with its evidence (a `file:line`, a quoted line, a count of runs, or real output):**
9. **Letting a test run on purpose** — how easily you wrote what lets each seed run with a reason, starting from the printed lines alone, and how clearly that text tells a reader of the test file what it lets pass. Where a version has no such way, say so, and score what a tester has instead.

**Report** (your final answer, plain text, under ~1200 words):
1. A table: the five versions × criterion 9, each cell a score.
2. For each version and each seed: the printed line that told you what to write (quoted, shortened), the line of the file where you first put your text, what the next run printed, and the count of runs.
3. For each version, its strong and its weak points, with evidence.
4. No sum and no ranking of the scores.
5. Any bug or rough edge you hit (not scored).
```
