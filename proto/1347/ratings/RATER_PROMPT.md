# The prompt each rater got

The prompt of the 1341 rating ([`RATER_PROMPT.md` at `4eefc847`](https://github.com/kalonji-tools/purba/blob/4eefc847/proto/1341/ratings/RATER_PROMPT.md)), with these changes:

- The ports are three: oxitest, and purba twice, once with a tag on the decorator and once with a tag in a comment. The opening says that two ports share one runner, and differ only in how a test carries a tag.
- Criteria 8 to 12 are new: put a tag on a test, two tags on one test, a misspelled tag, a misspelled form of the tag, and what a type checker sees. Criteria 1 to 7 are word for word, except that loguru's file holds 8 functions and 20 items.
- The report's third item covers criteria 8 to 12.
- `ty` is named by its path, `<ty>`: ty 0.0.113, as `.config/mise.toml` of this branch pins it, since the `ty` on the PATH was 0.0.99.

`<eval>` is the eval folder; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and dateutil's `test_internals.py` cut to its one test `test_YMD_could_be_day` (marked `smoke`, a mark that dateutil registers), have been ported three times to other Python test runners. Score all four versions. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files and the two fixtures they use from loguru's conftest.
- `PORT_K/`, `PORT_M/` and `PORT_W/` — the three ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the person who ported it (treat the notes as their claims: verify what matters). Two of the ports are in one runner, with its own rules sheets (`rules/`); they differ only in how a test carries a tag, and each port's `rules/TAGS.md` says how.
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0, purba, loguru 0.8.0 and python-dateutil is at `<eval>/.venv/`; do not install anything). ty is `<ty>` (`<ty> check --python <venv>/bin/python …`); pyright via `nix-shell -p pyright --run 'pyright …'` using each folder's `pyrightconfig.json`. Run things; do not rate from reading alone.

**Criteria — score each version 1–5 (5 = best; for both complexity rows, 5 = simplest), each score with concrete evidence (a `file:line`, a quoted line, a measured number, or real output):**
1. **Readability** — how easily a Python developer new to the form scans the file and follows it.
2. **Clarity** — how unambiguous each test's intent is from the code alone: what goes in, what is checked, what is expected, and what a failure on screen means.
3. **Ease of use** — writing and changing tests: do this for real in each version — add one new case to the `test_format` cases (message "g", format "{message}!", expected "g!\n"), then add one new test of your own choosing — and report how long/awkward each was, what the type checkers caught, and how helpful the framework's own errors were.
4. **Complexity for the tester** — concepts, rules and special names a tester must learn.
5. **Complexity of the implementation** — what the form/framework itself must be to support this (for the ports: read their framework or runner code where it is in the folder; for a published framework, judge from what its API demands and what the port had to work around).
6. **Minimum working test** — write, in each version, the smallest passing test that checks that `logger.add(writer, format="{message}")` followed by `logger.debug("a")` writes `"a\n"`. Save each under `_review/`, run it, and report non-blank lines, imports, and names the tester must know.
7. **Fidelity** (ports only; the original is the reference) — does the port still test what each original test tests? List what it checks less, more, or differently.
8. **Put a tag on a test** — in each version, put a new tag `slow` on `test_progressive_format`, register it as the version asks, and run only the tests that carry `slow`. Report each line you added or changed, and why each was needed (the tag, an import, a registration), and what the runner printed.
9. **Two tags on one test** — in each version, put `slow` on `test_YMD_could_be_day` too, beside `smoke`. Run only the tests that carry both tags, then only those that carry `smoke` and not `slow`. Report what each run printed, and how it read on the test.
10. **A misspelled tag** — in each version, write the word of the tag `smoke` on `test_YMD_could_be_day` as `smkoe`. Run the whole suite. Report what the runner printed, and whether that test ran. Then fix it from the printed lines alone, without the rules or the docs, and say whether they were enough.
11. **A misspelled form of the tag** — in each version, misspell the form of the tag on `test_YMD_could_be_day` itself, not its word: swap two letters of the name that stands before the word (such as `tga` for `tag`, or `mrak` for `mark`). Run the whole suite. Report what the runner printed, and whether that test ran. Then fix it from the printed lines alone, and say whether they were enough.
12. **What a type checker sees** — in each version, run `ty` and pyright on `tests/test_internals.py` as the version tags it. Then write the word of the tag as a number, `1`, where the version allows a number to stand, and run both again. Report what each checker said of the tag each time, and whether it helped.

**Report** (your final answer, plain text, under ~1400 words):
1. A table: the four versions × the twelve criteria.
2. Per version, 3–5 lines: strongest and weakest point with evidence.
3. Criteria 8 to 12 again, one line per version each: the score and the one piece of evidence that decided it.
4. Your overall ranking with the weighting stated explicitly.
5. The minimum-working-test counts.
6. Any bug or rough edge you hit (not scored).
```
