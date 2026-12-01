# The prompt each rater got

The prompt of the 1341 rating ([`RATER_PROMPT.md` at `4eefc847`](https://github.com/kalonji-tools/purba/blob/4eefc847/proto/1341/ratings/RATER_PROMPT.md)), with these changes:

- Criteria 8 and 9 are new: a misspelled prefix of the tag, and a registered tag that no test carries. Criteria 1 to 7 are word for word, except that loguru's file holds 8 functions and 20 items, as the 1347 rating corrected.
- The report's first and third items cover criteria 8 and 9, each scored apart for each wording.
- `ty` is named by its path, `<ty>`: ty 0.0.113, as `.config/mise.toml` of this branch pins it, since the `ty` on the PATH is 0.0.99.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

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
8. **A misspelled prefix of the tag** — in each version, on `test_YMD_could_be_day` (where a port split it, on the first of its parts), swap two neighbouring letters of the runner's name that stands before the tag's form and its word (such as `pytset` for `pytest`), and leave the rest of the tag as it is. Run the whole suite, then only the tests that carry `smoke`. Report what the runner printed each time, its exit code, and whether that test ran. Where a line names a fault, fix it from that line alone, without the rules or the docs, and say whether the line was enough. In the version whose `RUN.md` names two wordings, do this once in each, and score each wording apart.
9. **A registered tag that no test carries** — in each version, remove the tag `smoke` from each test that carries it, and keep its registration as it is. Run the whole suite, then only `tests/test_add_option_format.py`. Report what the runner printed each time, and its exit code. Where a line names a fault, fix it from that line alone, and say whether the line was enough. In the version whose `RUN.md` names two wordings, do this once in each, and score each wording apart.

**Report** (your final answer, plain text, under ~1400 words):
1. A table: the three versions × the nine criteria, with criteria 8 and 9 scored apart for each wording of the version that has two.
2. Per version, 3–5 lines: strongest and weakest point with evidence.
3. Criteria 8 and 9 again, one line per version each (one line per wording): the score and the one piece of evidence that decided it.
4. Your overall ranking with the weighting stated explicitly.
5. The minimum-working-test counts.
6. Any bug or rough edge you hit (not scored).
```
