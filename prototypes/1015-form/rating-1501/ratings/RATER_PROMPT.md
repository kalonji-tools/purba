# The prompt each rater got

The prompt of the rating of a reset at the top of the module ([`RATER_PROMPT.md`](../../rating-1493/ratings/RATER_PROMPT.md)), with these changes:

- The files: dogpile.cache's `test_dbm_backend.py` in place of freezegun's `test_configure.py`.
- Criteria 1 to 7 keep their words, and the rater scores them on dogpile.cache's file alone: the two forms hold one loguru file. Criteria 3 and 6 name the case and the behaviour of [the spec](https://github.com/kalonji-tools/purba/issues/1501).
- Criterion 8 is the one of the spec, what the run tells, and the rater scores each seed apart: 8a and 8b.
- The two seeds of the spec replace the seed of the reset.
- Each run command sets a `TMPDIR` under the rater's `_review/`, so that no two raters reach one dbm file.

`<eval>` is the eval folder and `<venv>` the rater's venv; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Real pytest test files have been ported into three other Python test forms: loguru's `test_add_option_format.py` (8 test functions, 20 items), and dogpile.cache's `test_dbm_backend.py` (2 test functions, run in 4 classes, 8 items). Score all four versions. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and the fixtures loguru's file uses from its project's conftest.
- `PORT_K/`, `PORT_M/` and `PORT_Q/` — the three ports. Each version is one project that holds the files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Two ports are in forms with their own rules sheet (`FORM.md`).
You may also read the installed packages in `<venv>`. Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Keep the `TMPDIR` that each `RUN.md` sets.

**Tools:** each folder's `RUN.md` gives the exact run command and the type checkers' commands. The venv at `<venv>/` is yours alone; it has pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0 and dogpile.cache 1.5.1. Do not install anything. Run things; do not rate from reading alone.

**Criteria — score each version 1–5 (5 = best; on criteria 4 and 5, 5 = simplest). Give each score its evidence: a `file:line`, a quoted line, a measured number, or real output. Score criteria 1 to 7 on dogpile.cache's file alone.**
1. **Readability** — how easily a Python developer who is new to the form scans each ported test file and follows it.
2. **Clarity** — how clearly the code alone shows the intent of each test: what it puts in, what it checks and expects, and what a failure on the screen means.
3. **Ease of use** — how easily you add the case below and a test that you pick, what the type checkers report, and how much the framework's errors help. Do this for real in each version: add one new case of `test_backend_delete` whose backend arguments are `{"dogpile_lockfile": False}`, which expects no value after the delete. Then add one new test of your own choosing to the file.
4. **Complexity for the tester** — the concepts, the rules and the special names that a tester must learn to write the ported test files.
5. **Complexity of the implementation** — what the framework must hold: its runner code where the folder holds it, else what its published API demands and what the port works around.
6. **Minimum working test** — write, in each version, the smallest test that passes for this behaviour: a dbm backend on the file that the tests share sets the key "k" to b"v", and reads b"v" back. Save it under `_review/`, run it, and report its non-blank lines, its imports, and the names that a tester must know.
7. **Fidelity** (ports only; the original is the reference) — how much each port still tests what each original test tests, and what it checks less, more or in another way.
8. **What the run tells** — for each seed below, how well the report tells which of your cases ran, and what to change for a case that did not. Score each seed apart: 8a and 8b.

**The seeds.** In each version, in a copy of its folder, seed dogpile.cache's file alone, one seed at a time. Where a version has no case, use its nearest unit: a class, a parametrize row or an item.
- (a) Copy the case that runs `test_backend_delete` with the `lock_factory` arguments and no wrapper. Keep its name, and give the copy the arguments of the case with the `ProxyBackend` wrapper.
- (b) Put a case that runs today under `if RUN_EXTRA:`, with `RUN_EXTRA = True` at the top of the module. Run the version, then set `RUN_EXTRA = False`, and run it again.
Run the whole version each time. Keep what the runner printed and its exit code.

**Report** (your final answer, plain text, under ~1800 words):
1. A table: the four versions × criteria 1–7, 8a and 8b, each score with its evidence.
2. Per version, 3–5 lines: its strong and its weak points, each with evidence.
3. The minimum-working-test counts.
4. The seeds: per version and seed, the lines the runner printed (quoted, shortened), the counts and the exit code, and what they told you, one line each.
5. Any bug or rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
