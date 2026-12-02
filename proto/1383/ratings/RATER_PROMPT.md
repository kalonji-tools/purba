# The prompt each rater got

The prompt of the 1347 rating ([`RATER_PROMPT.md` at `f3c6769a`](https://github.com/kalonji-tools/purba/blob/f3c6769a/proto/1347/ratings/RATER_PROMPT.md)), with these changes:

- The second file is dateutil's `test_parser.py`, cut to `TestParseUnimplementedCases::test_extraneous_numerical_content`, whose mark is made strict: `@pytest.mark.xfail(strict=True)`.
- The two ports of purba differ only in how a test carries a known failure, and each port's `rules/SWITCHES.md` says how.
- Criteria 8 to 12 are new: mark a known failure, the bug is fixed, a misspelled form, a known failure and a skip on one test, and what a type checker sees. Criteria 1 to 7 are word for word.
- Criterion 12 is scored apart from the sum, since a type checker reads a call and no comment.

`<eval>` is the eval folder, `<ty>` the pinned ty 0.0.113; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and dateutil's `test_parser.py` cut to its one test `test_extraneous_numerical_content` (marked `@pytest.mark.xfail(strict=True)`: it shows a known bug of the parser, and its assert does not hold today), have been ported three times to other Python test runners. Score all four versions. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files and the two fixtures they use from loguru's conftest.
- `PORT_K/`, `PORT_M/` and `PORT_W/` — the three ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and may hold a `NOTES.md` written by the person who ported it (treat the notes as their claims: verify what matters). Two of the ports are in one runner, with its own rules sheets (`rules/`); they differ only in how a test carries a known failure, and each port's `rules/SWITCHES.md` says how.
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0, purba, loguru 0.8.0 and python-dateutil is at `<eval>/.venv/`; do not install anything). ty is `<ty>` (`<ty> check --python <eval>/.venv/bin/python …`); pyright via `nix-shell -p pyright --run 'pyright …'` using each folder's `pyrightconfig.json`. Run things; do not rate from reading alone.

**Criteria — score each version 1–5 (5 = best; for both complexity rows, 5 = simplest), each score with concrete evidence (a `file:line`, a quoted line, a measured number, or real output):**
1. **Readability** — how easily a Python developer new to the form scans the file and follows it.
2. **Clarity** — how unambiguous each test's intent is from the code alone: what goes in, what is checked, what is expected, and what a failure on screen means.
3. **Ease of use** — writing and changing tests: do this for real in each version — add one new case to the `test_format` cases (message "g", format "{message}!", expected "g!\n"), then add one new test of your own choosing — and report how long/awkward each was, what the type checkers caught, and how helpful the framework's own errors were.
4. **Complexity for the tester** — concepts, rules and special names a tester must learn.
5. **Complexity of the implementation** — what the form/framework itself must be to support this (for the ports: read their framework or runner code where it is in the folder; for a published framework, judge from what its API demands and what the port had to work around).
6. **Minimum working test** — write, in each version, the smallest passing test that checks that `logger.add(writer, format="{message}")` followed by `logger.debug("a")` writes `"a\n"`. Save each under `_review/`, run it, and report non-blank lines, imports, and names the tester must know.
7. **Fidelity** (ports only; the original is the reference) — does the port still test what each original test tests? List what it checks less, more, or differently.
8. **Mark a known failure** — in each version, make `test_progressive_format` show a bug: change one character of its expected value so that its assert does not hold. Then mark it as a known failure, with the reason "progressive format drops a character", as the version asks, and run the whole suite. Report each line you added or changed, and why each was needed (the mark, an import, an option), what the runner printed for that test and in its count, and the exit code.
9. **The bug is fixed** — in each version, in `test_extraneous_numerical_content`, change the expected value to the value that the parser returns today, so that the assert holds, as if the bug were fixed. Leave the mark. Run the whole suite. Report what the runner printed for that test, the exit code, and whether the printed lines alone told you what to do next. Then do it, run again, and report.
10. **A misspelled form** — in each version, on `test_extraneous_numerical_content` as the port has it, misspell the form of the known failure: swap two letters of the name that marks it (such as `xfial` for `xfail`). Run the whole suite. Report what the runner printed, which tests ran, and the exit code. Then fix it from the printed lines alone, without the rules or the docs, and say whether they were enough.
11. **A known failure and a skip on one test** — in each version, on `test_extraneous_numerical_content` as the port has it, add a skip in the version's own form, with a condition that holds on this machine (such as `sys.platform != "win32"`) and a reason, beside its known failure. Run the whole suite. Report what the runner printed, whether the test ran, and whether the runner judged the pair. Then fix it from the printed lines alone, and say whether they were enough.
12. **What a type checker sees** (scored apart from the sum) — in each version, run `ty` and pyright on `tests/test_parser.py` as the version marks it. Then write the reason of the known failure as a number, `1`, where the version allows a number to stand, and run both again. Report what each checker said of the mark each time, and whether it helped.

**Report** (your final answer, plain text, under ~1400 words):
1. A table: the four versions × the twelve criteria.
2. Per version, 3–5 lines: strongest and weakest point with evidence.
3. Criteria 8 to 12 again, one line per version each: the score and the one piece of evidence that decided it.
4. Your overall ranking with the weighting stated explicitly.
5. The minimum-working-test counts.
6. Any bug or rough edge you hit (not scored).
```
