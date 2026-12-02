# The prompt each rater got

The prompt of the 1341 rating ([`RATER_PROMPT.md` at `4eefc847`](https://github.com/kalonji-tools/purba/blob/4eefc847/proto/1341/ratings/RATER_PROMPT.md)), with these changes:

- The files are loguru's `test_add_option_format.py` and two tests of loguru that carry a `skipif`. dateutil's test and the tag leave.
- Criteria 8, 9 and 10 are new: a reason from a name, a skip twice, and a condition that is no `bool`. Criteria 1 to 7 are word for word, and 11 leaves.

`<eval>` is the eval folder, `<ty>` the pinned ty 0.0.113, as in the 1383 rating; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Three real pytest test files from loguru have been ported to two other Python test runners: `test_add_option_format.py` (9 tests, 20 items), `test_filesink_watch.py` cut to its one test `test_file_deleted_before_write_without_delay` (skipped on Windows), and `test_template_strings.py` cut to its one test `test_template_string` (skipped before Python 3.14; the venv runs 3.12). Score all three versions. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files and the fixtures they use from loguru's conftest.
- `PORT_R/` and `PORT_T/` — the two ports. Each version is one project that holds the files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the person who ported it (treat the notes as their claims: verify what matters). One port is in a runner with its own rules sheets (`rules/`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0, purba and loguru 0.8.0 is at `<eval>/.venv/`; do not install anything). ty is `<ty>` (`<ty> check --python <eval>/.venv/bin/python …`); pyright via `nix-shell -p pyright --run 'pyright …'` using each folder's `pyrightconfig.json`. Run things; do not rate from reading alone.

**Criteria — score each version 1–5 (5 = best; for both complexity rows, 5 = simplest), each score with concrete evidence (a `file:line`, a quoted line, a measured number, or real output):**
1. **Readability** — how easily a Python developer new to the form scans the file and follows it.
2. **Clarity** — how unambiguous each test's intent is from the code alone: what goes in, what is checked, what is expected, and what a failure on screen means.
3. **Ease of use** — writing and changing tests: do this for real in each version — add one new case to the `test_format` cases (message "g", format "{message}!", expected "g!\n"), then add one new test of your own choosing — and report how long/awkward each was, what the type checkers caught, and how helpful the framework's own errors were.
4. **Complexity for the tester** — concepts, rules and special names a tester must learn.
5. **Complexity of the implementation** — what the form/framework itself must be to support this (for the two ports: read their framework or runner code where it is in the folder; for a published framework, judge from what its API demands and what the port had to work around).
6. **Minimum working test** — write, in each version, the smallest passing test that checks that `logger.add(writer, format="{message}")` followed by `logger.debug("a")` writes `"a\n"`. Save each under `_review/`, run it, and report non-blank lines, imports, and names the tester must know.
7. **Fidelity** (ports only; the original is the reference) — does the port still test what each original test tests? List what it checks less, more, or differently.
8. **A reason from a name** — in each version, write the reason of the skip on `test_file_deleted_before_write_without_delay` once, at the top of `tests/test_filesink_watch.py`, as `REASON = "Windows can't delete file in use"`, and write the skip's reason from `REASON`, in the most natural way that the version allows. Run the whole suite. Report what the runner printed, and whether that test ran. Where a line names a fault, fix it from that line alone, and say whether the line was enough.
9. **The skip twice** — in each version, put a second skip on `test_file_deleted_before_write_without_delay`, just under the first, with the condition `sys.version_info < (3, 8)` and the reason `"needs Python 3.8"`, in the version's own form. Run the whole suite. Report what the runner printed, and whether that test ran. Where a line names a fault, fix it from that line alone, and say whether the line was enough.
10. **A condition that is no bool** — in each version, change the condition of the skip on `test_template_string` to `os.environ.get("CI")` (import `os`), with the reason `"not on CI"`. Run the whole suite twice: once as it is, and once with `CI=true` in the environment. Report what the runner printed each time, its exit code, and which tests ran. Where a line names a fault, fix it from that line alone, and say whether the line was enough.

**Report** (your final answer, plain text, under ~1400 words):
1. A table: the three versions × the ten criteria.
2. Per version, 3–5 lines: strongest and weakest point with evidence.
3. Criteria 8, 9 and 10 again, one line per version each: the score and the one piece of evidence that decided it.
4. Your overall ranking with the weighting stated explicitly.
5. The minimum-working-test counts.
6. Any bug or rough edge you hit (not scored).
```
