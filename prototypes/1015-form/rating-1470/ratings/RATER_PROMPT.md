# The prompt each rater got

The prompt of the rating of a test with cases that keeps no default ([`RATER_PROMPT.md`](../../rating-1457/ratings/RATER_PROMPT.md)), with these changes:

- The files: openfisca-survey-manager's two files in place of flaskr's `test_blog.py`. The second file starts from what a test of the first wrote.
- Criteria 1 to 7 keep their words. Criteria 3 and 6 name the case and the behaviour of [the spec](https://github.com/kalonji-tools/purba/issues/1470) for each file: in each version, the rater adds a test in a second file that starts from what a test of the first wrote.
- Criterion 8 takes the words of the first criterion of [the rating of the names of the strict checks of fixtures](https://github.com/kalonji-tools/purba/issues/1461), and the rater scores the line of each seed apart.
- The three seeds of the spec replace the seeded failures.
- Each rater has a venv of their own: the openfisca tests write their data into the installed package.
- The report holds no sum, no ranking and no weighting.

`<eval>` is the eval folder and `<venv>` the rater's venv; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Real pytest test files have been ported into three other Python test forms: loguru's `test_add_option_format.py` (8 test functions, 20 items), and two files of openfisca-survey-manager, `test_write_parquet.py` and `test_add_survey_to_collection.py` (one test each). The test of the second openfisca file reads the parquet file that the test of the first writes. Score all four versions. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and the fixtures loguru's file uses from its project's conftest.
- `PORT_K/`, `PORT_M/` and `PORT_Q/` — the three ports. Each version is one project that holds the files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Two ports are in forms with their own rules sheet (`FORM.md`).
You may also read the installed packages in `<venv>`. Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each folder's `RUN.md` gives the exact run command and the type checkers' commands. The venv at `<venv>/` is yours alone; it has pytest 8.4.2, pytest-order, oxitest 4.0.0, loguru 0.8.0 and openfisca-survey-manager 5.0.1, and the openfisca tests write their data into that installed package. Do not install anything. Run things; do not rate from reading alone.

**Criteria — score each version 1–5 (5 = best; on criteria 4 and 5, 5 = simplest). Give each score its evidence: a `file:line`, a quoted line, a measured number, or real output.**
1. **Readability** — how easily a Python developer who is new to the form scans each ported test file and follows it.
2. **Clarity** — how clearly the code alone shows the intent of each test: what it puts in, what it checks and expects, and what a failure on the screen means.
3. **Ease of use** — how easily you add the case below and a test that you pick, what the type checkers report, and how much the framework's errors help. Do this for real in each version:
   - loguru: add one new case to the `test_format` cases: message "g", format "{message}!", expected "g!\n".
   - openfisca: add one new test in a new, second file of your own under `tests/openfisca/`. It starts from what the writing test wrote, reads `person.parquet`, and checks that it holds 5 rows.
   Then add one new test of your own choosing to loguru's file.
4. **Complexity for the tester** — the concepts, the rules and the special names that a tester must learn to write the ported test files.
5. **Complexity of the implementation** — what the framework must hold: its runner code where the folder holds it, else what its published API demands and what the port works around.
6. **Minimum working test** — write, in each version, the smallest tests that pass for each behaviour below. Save each under `_review/`, run it, and report its non-blank lines, its imports, and the names that a tester must know.
   - loguru: one test with two cases: after `logger.add(writer, format=…)` and `logger.debug("a")`, the writer holds "a\n" under the format "{message}", and "a!\n" under "{message}!".
   - openfisca: one test that writes a pandas DataFrame of two rows to a parquet file, and a second test that starts from it, reads that file, and checks that it holds two rows. Put them in one file or in two, as the version allows, and say which.
7. **Fidelity** (ports only; the original is the reference) — how much each port still tests what each original test tests, and what it checks less, more or in another way.
8. **What the line tells** — for each breach that you seed below, how well the line in the report tells what went wrong and what to change. Score each seed apart: 8a, 8b and 8c. Where a version runs a seed as written and reports nothing wrong, say so, report what it ran, and score that seed n/a.

**The three seeds.** In each version, in a copy of its folder, seed each breach alone. Run the whole version, and then the seeded file alone. Keep what the runner printed and its exit code. Where a version has no way to write a seed, say so, and run the nearest thing.
   (a) A case of a test of another module: in a new file `tests/loguru/test_more.py`, give loguru's `test_format` one new case: message "h", format "{message}?", expected "h?\n".
   (b) A test that takes a stage of another module: in a new file `tests/openfisca/test_more.py`, a test that starts from what the test that writes the parquet files wrote, reads `household.parquet`, and checks that it holds 4 rows.
   (c) A case that names a fixture: in loguru's file, a case whose first argument is a fixture of that file, not a test.

**Report** (your final answer, plain text, under ~1800 words):
1. A table: the four versions × criteria 1–7, 8a, 8b and 8c, each score with its evidence.
2. Per version, 3–5 lines: its strong and its weak points, each with evidence.
3. The minimum-working-test counts.
4. The seeds: per version and seed, the line the runner printed (quoted, shortened), the exit code, and what the line told you, one line each.
5. Any bug or rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
