# The prompt each rater got

The prompt of the rating of the lines of a leak ([`RATER_PROMPT.md`](../../rating-1438/ratings/RATER_PROMPT.md)), with these changes:

- The files: flaskr's `test_blog.py` in place of dogpile.cache's test, and three ports in place of two: one in each form, and one in oxitest.
- Criteria 1 to 7 take the words of [the table of what a blind rating shows](https://github.com/kalonji-tools/purba/blob/06210fe5/docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md#decision-outcome). Criteria 3 and 6 name the case and the behaviour of [the spec](https://github.com/kalonji-tools/purba/issues/1457), for each file.
- No criterion 8 or 9. The seeded failures are a task, not a criterion.
- The report holds no sum, no ranking and no weighting.

`<eval>` is the eval folder and `<venv>` the shared venv; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and flaskr's `test_blog.py` (8 test functions, 12 items), have been ported into three other Python test forms. Score all four versions. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and the fixtures they use from their projects' conftests.
- `PORT_K/`, `PORT_M/` and `PORT_Q/` — the three ports. Each version is one project that holds both files under `tests/`, and the flaskr app under `app/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the person who ported it (treat the notes as their claims: verify what matters). Two ports are in forms with their own rules sheet (`FORM.md`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each folder's `RUN.md` gives the exact run command and the type checkers' commands (a shared venv with pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0 and flask 3.1.2 is at `<venv>/`; do not install anything). Run things; do not rate from reading alone.

**Criteria — score each version 1–5 (5 = best; on criteria 4 and 5, 5 = simplest). Give each score its evidence: a `file:line`, a quoted line, a measured number, or real output.**
1. **Readability** — how easily a Python developer who is new to the form scans each ported test file and follows it.
2. **Clarity** — how clearly the code alone shows the intent of each test: what it puts in, what it checks and expects, and what a failure on the screen means.
3. **Ease of use** — how easily you add the case below and a test that you pick, what the type checkers report, and how much the framework's errors help. Do this for real in each version, in both files:
   - loguru: add one new case to the `test_format` cases: message "g", format "{message}!", expected "g!\n".
   - flaskr: add one new case to the `test_exists_required` cases: path "/3/update".
   Then add one new test of your own choosing to each file.
4. **Complexity for the tester** — the concepts, the rules and the special names that a tester must learn to write the ported test files.
5. **Complexity of the implementation** — what the framework must hold: its runner code where the folder holds it, else what its published API demands and what the port works around.
6. **Minimum working test** — write, in each version, the smallest test that passes for each behaviour below. Save each under `_review/`, run it, and report its non-blank lines, its imports, and the names that a tester must know.
   - loguru: one test with two cases: after `logger.add(writer, format=…)` and `logger.debug("a")`, the writer holds "a\n" under the format "{message}", and "a!\n" under "{message}!".
   - flaskr: one test with two cases: an anonymous `GET /` and an anonymous `GET /auth/login`, with the test database loaded, each return a page that holds b"Log In".
7. **Fidelity** (ports only; the original is the reference) — how much each port still tests what each original test tests, and what it checks less, more or in another way.

**Seeded failures** — in each version, in a copy of your criterion-3 work, make one case of a test with cases leave out an input, run it, and run both type checkers. Do it twice, each alone:
   (a) an input that a fixture fills: in loguru's `test_format`, the writer; in flaskr's `test_exists_required`, the client.
   (b) an input that a plain value fills: in loguru's `test_format`, `expected`.
   Report what the runner and each type checker printed, and the exit code. Where a version has no way to write such a case, say so. Use what you see as evidence for any criterion.

**Report** (your final answer, plain text, under ~1600 words):
1. A table: the four versions × the seven criteria, each score with its evidence.
2. Per version, 3–5 lines: its strong and its weak points, each with evidence.
3. The minimum-working-test counts.
4. The seeded failures: per version, what the runner and the checkers printed, one line each.
5. Any bug or rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
