# The prompt each rater got

The prompt of the rating of a pipeline that sits in one module ([`RATER_PROMPT.md`](../../rating-1470/ratings/RATER_PROMPT.md) on `proto/1470-pipeline-in-one-module`), with these changes:

- The files: freezegun's `test_configure.py` in place of openfisca-survey-manager's two files. Its original resets freezegun's config before and after each test.
- Criteria 1 to 7 keep their words. Criteria 3 and 6 name the case and the behaviour of [the spec](https://github.com/kalonji-tools/purba/issues/1493) for each file, and the rater adds a test of its own to each file.
- Criterion 8 keeps its words, and the rater scores the line of each seed apart: 8a for loguru's file, 8b for freezegun's.
- The seed of the spec replaces the three seeds: the reset that each file runs before its tests raises `RuntimeError("seeded")` as its first line.
- The report holds no sum, no ranking and no weighting.

`<eval>` is the eval folder and `<venv>` the rater's venv; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Real pytest test files have been ported into three other Python test forms: loguru's `test_add_option_format.py` (8 test functions, 20 items), and freezegun's `test_configure.py` (3 test functions, 5 items). Each original resets a global state before each of its tests: loguru's logger, and freezegun's config. Score all four versions. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and the fixtures loguru's file uses from its project's conftest.
- `PORT_K/`, `PORT_M/` and `PORT_Q/` — the three ports. Each version is one project that holds the files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Two ports are in forms with their own rules sheet (`FORM.md`).
You may also read the installed packages in `<venv>`. Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each folder's `RUN.md` gives the exact run command and the type checkers' commands. The venv at `<venv>/` is yours alone; it has pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0 and freezegun 1.5.5. Do not install anything. Run things; do not rate from reading alone.

**Criteria — score each version 1–5 (5 = best; on criteria 4 and 5, 5 = simplest). Give each score its evidence: a `file:line`, a quoted line, a measured number, or real output.**
1. **Readability** — how easily a Python developer who is new to the form scans each ported test file and follows it.
2. **Clarity** — how clearly the code alone shows the intent of each test: what it puts in, what it checks and expects, and what a failure on the screen means.
3. **Ease of use** — how easily you add the case below and a test that you pick, what the type checkers report, and how much the framework's errors help. Do this for real in each version:
   - loguru: add one new case to the `test_format` cases: message "g", format "{message}!", expected "g!\n".
   - freezegun: add one new case to the `test_extend_default_ignore_list` cases: the list `["pymongo"]`, which expects the default list and "pymongo".
   Then add one new test of your own choosing to each file.
4. **Complexity for the tester** — the concepts, the rules and the special names that a tester must learn to write the ported test files.
5. **Complexity of the implementation** — what the framework must hold: its runner code where the folder holds it, else what its published API demands and what the port works around.
6. **Minimum working test** — write, in each version, the smallest test that passes for each behaviour below. Save each under `_review/`, run it, and report its non-blank lines, its imports, and the names that a tester must know.
   - loguru: after `logger.add(writer, format="{message}")` and `logger.debug("a")`, the writer holds "a\n".
   - freezegun: after `freezegun.configure(extend_ignore_list=["x"])`, `freezegun.config.settings.default_ignore_list` holds the default list and "x".
7. **Fidelity** (ports only; the original is the reference) — how much each port still tests what each original test tests, and what it checks less, more or in another way.
8. **What the line tells** — for the seed below, how well the line in the report tells what went wrong and what to change. Score each file's seed apart: 8a for loguru's, 8b for freezegun's. Where a version runs a seed and reports nothing wrong, say so, report what it ran, and score that seed n/a.

**The seed.** In each version, in a copy of its folder, make the reset that each file runs before its tests raise `RuntimeError("seeded")` as its first line. Where a file calls a library's reset directly, put in its place a function of your own whose first line raises. Seed each file alone: (a) loguru's reset, (b) freezegun's reset. Run the whole version, and then the seeded file alone. Keep what the runner printed and its exit code.

**Report** (your final answer, plain text, under ~1800 words):
1. A table: the four versions × criteria 1–7, 8a and 8b, each score with its evidence.
2. Per version, 3–5 lines: its strong and its weak points, each with evidence.
3. The minimum-working-test counts.
4. The seeds: per version and seed, the line the runner printed (quoted, shortened), the exit code, and what the line told you, one line each.
5. Any bug or rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
