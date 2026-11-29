# The prompt each rater got

The prompt of the rating of the rerun line's count ([`RATER_PROMPT.md` at `16f0250b`](https://github.com/kalonji-tools/purba/blob/16f0250bb7ec28cff7c7577fec95e3237d1fc1a0/proto/1297/ratings/RATER_PROMPT.md)), with these changes:

- The opening names loguru's file twice, and no test of psutil. It counts 8 test functions, where the earlier prompt said 9 tests.
- The tools name no psutil.
- Criteria 1 to 7 are word for word.
- Criterion 8 is new: a test file whose name holds a space.

`<eval>` is the eval folder, and `<n>` the rater's number.

```text
You are one of three independent reviewers. Real pytest tests — loguru's `test_add_option_format.py` (8 test functions, 20 items), held twice: under its own name and as `tests/test_add_option_format copy.py` — have been ported to two other Python test runners; one of them was tried in three builds that print different words. Score all five versions. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater<n>/`
- `ORIGINAL_pytest/` — the original files, and the two fixtures loguru's file uses from loguru's conftest.
- `PORT_Q/`, `PORT_R/`, `PORT_S/` and `PORT_T/` — the four ports. Each version is one project with its files under `tests/` and a `pyproject.toml`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the person who ported it (treat the notes as their claims: verify what matters). A port in a runner with its own rules sheets has them in `rules/`.
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache or files in the folder it runs in.

**Tools:** each folder's `RUN.md` gives the exact run command and the venv it uses (each venv holds pytest 9.2.0, oxitest 4.0.0, purba and loguru 0.8.0; do not install anything). This machine runs Linux. `ty` is on PATH (`ty check --python <venv>/bin/python …`); pyright via `nix-shell -p pyright --run 'pyright …'` using each folder's `pyrightconfig.json`. Run things; do not rate from reading alone.

**Criteria — score each version 1–5 (5 = best; for both complexity rows, 5 = simplest), each score with concrete evidence (a `file:line`, a quoted line, a measured number, or real output):**
1. **Readability** — how easily a Python developer new to the form scans the file and follows it.
2. **Clarity** — how unambiguous each test's intent is from the code alone: what goes in, what is checked, what is expected, and what a failure on screen means.
3. **Ease of use** — writing and changing tests: do this for real in each version — add one new case to the `test_format` cases (message "g", format "{message}!", expected "g!\n"), then add one new test of your own choosing — and report how long/awkward each was, what the type checkers caught, and how helpful the framework's own errors were.
4. **Complexity for the tester** — concepts, rules and special names a tester must learn.
5. **Complexity of the implementation** — what the form/framework itself must be to support this (for the two ports: read their framework or runner code where it is in the folder; for a published framework, judge from what its API demands and what the port had to work around).
6. **Minimum working test** — write, in each version, the smallest passing test that checks that `logger.add(writer, format="{message}")` followed by `logger.debug("a")` writes `"a\n"`. Save each under `_review/`, run it, and report non-blank lines, imports, and names the tester must know.
7. **Fidelity** (ports only; the original is the reference) — does the port still test what each original test tests? List what it checks less, more, or differently.
8. **A test file whose name holds a space** — in each version, run the suite, and report what the runner printed about `tests/test_add_option_format copy.py`, and whether its output alone told you what happened and what to do. Then change the expected value in one test of each of the two files so that they fail, run the suite, and run only the failures again, the way that version offers (find it in the version's rules, its output or the runner's help). Then rename the copy to `tests/test_add_option_format_copy.py`, and run the suite and the failures again. Then rename it back, and run the suite once more. For each run, report what the runner printed, whether each failure you seeded ran, and what you had to type or copy.

**Report** (your final answer, plain text, under ~1200 words):
1. A table: the five versions × the eight criteria.
2. Per version, 3–5 lines: strongest and weakest point with evidence.
3. Criterion 8 again, one line per version: the score and the one piece of evidence that decided it.
4. Your overall ranking with the weighting stated explicitly.
5. The minimum-working-test counts.
6. Any bug or rough edge you hit (not scored).
```
