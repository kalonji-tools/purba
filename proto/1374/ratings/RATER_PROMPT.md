# The prompt each rater got

The prompt of the 1352 rating ([`RATER_PROMPT.md` at `67d800ca`](https://github.com/kalonji-tools/purba/blob/67d800ca/proto/1352/ratings/RATER_PROMPT.md)), with these changes:

- Criteria 8 and 9 are new: a test defined twice, and a file-wide form of what one test already carries. Criteria 1 to 7 are word for word.
- dateutil's test is one test in each version, so the first sentence no longer speaks of a split.

`<eval>` is the eval folder, `<ty>` the pinned ty, and `<venv>` the shared venv; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and dateutil's `test_internals.py` cut to its one test `test_YMD_could_be_day` (marked `smoke`, a mark that dateutil registers), have been ported to two other Python test runners. Score all three versions. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files and the two fixtures they use from loguru's conftest.
- `PORT_R/` and `PORT_T/` — the two ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the person who ported it (treat the notes as their claims: verify what matters). One port is in a runner with its own rules sheets (`rules/`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0, purba, loguru 0.8.0 and python-dateutil is at `<eval>/.venv/`; do not install anything). ty is `<ty>` (`<ty> check --python <venv>/bin/python …`); pyright via `nix-shell -p pyright --run 'pyright …'` using each folder's `pyrightconfig.json`. Run things; do not rate from reading alone.

**Criteria — score each version 1–5 (5 = best; for both complexity rows, 5 = simplest), each score with concrete evidence (a `file:line`, a quoted line, a measured number, or real output):**
1. **Readability** — how easily a Python developer new to the form scans the file and follows it.
2. **Clarity** — how unambiguous each test's intent is from the code alone: what goes in, what is checked, what is expected, and what a failure on screen means.
3. **Ease of use** — writing and changing tests: do this for real in each version — add one new case to the `test_format` cases (message "g", format "{message}!", expected "g!\n"), then add one new test of your own choosing — and report how long/awkward each was, what the type checkers caught, and how helpful the framework's own errors were.
4. **Complexity for the tester** — concepts, rules and special names a tester must learn.
5. **Complexity of the implementation** — what the form/framework itself must be to support this (for the two ports: read their framework or runner code where it is in the folder; for a published framework, judge from what its API demands and what the port had to work around).
6. **Minimum working test** — write, in each version, the smallest passing test that checks that `logger.add(writer, format="{message}")` followed by `logger.debug("a")` writes `"a\n"`. Save each under `_review/`, run it, and report non-blank lines, imports, and names the tester must know.
7. **Fidelity** (ports only; the original is the reference) — does the port still test what each original test tests? List what it checks less, more, or differently.
8. **A test defined twice** — in each version, copy `test_YMD_could_be_day` together with every line right above its `def` that belongs to it (its decorators and comments), and paste the copy right below the test, under the same name. Run the whole suite. Report what the runner printed, its exit code, and which copy ran. Where a line names a fault, fix it from that line alone, without the rules or the docs, and say whether the line was enough. In the version whose `RUN.md` names two wordings, do this once in each, and score each wording apart.
9. **A file-wide form of what one test already carries** — in each version, take what `test_YMD_could_be_day` carries right above its `def` that lets it break a rule of the runner; where it carries none, take its mark `smoke`. Add the form of it that covers each test of `tests/test_internals.py`, at the top of that file, and keep the test's own. Where the runner has no such form, say so and score how it tells you. Run the whole suite. Report what the runner printed and its exit code. Where a line names a fault, fix it from that line alone, and say whether the line was enough. In the version whose `RUN.md` names two wordings, do this once in each, and score each wording apart.

**Report** (your final answer, plain text, under ~1400 words):
1. A table: the three versions × the nine criteria, with criteria 8 and 9 scored apart for each wording of the version that has two.
2. Per version, 3–5 lines: strongest and weakest point with evidence.
3. Criteria 8 and 9 again, one line per version each (one line per wording): the score and the one piece of evidence that decided it.
4. Your overall ranking with the weighting stated explicitly.
5. The minimum-working-test counts.
6. Any bug or rough edge you hit (not scored).
```
