# The prompt each rater got

The prompt of the 1426 rating ([`RATER_PROMPT.md` at `b9ec0805`](https://github.com/kalonji-tools/purba/blob/b9ec0805/proto/1426/ratings/RATER_PROMPT.md)), with these changes:

- The files: platformdirs' test in place of dateutil's, and three ports in place of two, as the flaskr round of the 1015 rating had.
- Criteria 1 to 7 are word for word. The tools line names `uvx` for both type checkers.
- Criteria 8 and 9 are new, in place of 1426's criterion 8. Criterion 8 is the form a tester writes: a case that sets an input of a fixture that the test does not name. Criterion 9 is the form a tester reads: the lines of two mistakes in a case.
- The report names criteria 8 and 9 where it named criterion 8, and its limit is ~1600 words.

`<eval>` is the eval folder and `<venv>` the shared venv; raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and platformdirs' `test_unix.py` cut to its one test `test_place_file_with_use_site_for_root_keeps_site_dir_readable` (4 items, each of which sets the input of the fixture `uid`), have been ported into three other Python test forms. Score all four versions. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and the fixtures they use from their projects' conftests.
- `PORT_K/`, `PORT_M/` and `PORT_Q/` — the three ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the person who ported it (treat the notes as their claims: verify what matters). Two ports are in one form with its own rules sheet (`FORM.md`); the two sheets differ in one rule.
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, pytest-mock, oxitest 4.0.0, loguru 0.8.0 and platformdirs is at `<eval>/.venv/`; do not install anything). ty via `uvx ty check --python <venv>/bin/python …`; pyright via `uvx pyright -p .`, using each folder's `pyrightconfig.json`. Run things; do not rate from reading alone.

**Criteria — score each version 1–5 (5 = best; for both complexity rows, 5 = simplest), each score with concrete evidence (a `file:line`, a quoted line, a measured number, or real output):**
1. **Readability** — how easily a Python developer new to the form scans the file and follows it.
2. **Clarity** — how unambiguous each test's intent is from the code alone: what goes in, what is checked, what is expected, and what a failure on screen means.
3. **Ease of use** — writing and changing tests: do this for real in each version — add one new case to the `test_format` cases (message "g", format "{message}!", expected "g!\n"), then add one new test of your own choosing — and report how long/awkward each was, what the type checkers caught, and how helpful the framework's own errors were.
4. **Complexity for the tester** — concepts, rules and special names a tester must learn.
5. **Complexity of the implementation** — what the form/framework itself must be to support this (for the ports: read their framework or runner code where it is in the folder; for a published framework, judge from what its API demands and what the port had to work around).
6. **Minimum working test** — write, in each version, the smallest passing test that checks that `logger.add(writer, format="{message}")` followed by `logger.debug("a")` writes `"a\n"`. Save each under `_review/`, run it, and report non-blank lines, imports, and names the tester must know.
7. **Fidelity** (ports only; the original is the reference) — does the port still test what each original test tests? List what it checks less, more, or differently.
8. **A case that sets an input of a fixture the test does not name** — in each version, add to the platformdirs file a fixture `dirs` that uses `uid` and returns `Unix(appname="foo", use_site_for_root=True)`, and a test that takes `dirs` but not `uid`. The test sets `XDG_DATA_HOME` to `/xdg/home` and `XDG_DATA_DIRS` to `/xdg/site`, and checks `dirs.user_data_dir`. Give it two cases: uid 0 expects `/xdg/site/foo`, and uid 1000 expects `/xdg/home/foo`. Each case sets `uid`'s input itself, and the test never names `uid`. Run it, and report the lines it took, what the type checkers caught, and whether a reader of one case alone can tell which uid it runs with.
9. **Two mistakes in a case** — in each version, make two mistakes, each alone in a copy: (a) one case sets `uid`'s input twice, to 0 and to 1000; (b) a case is written for the fixture `uid` itself, as if it were a test, and sets its input. Run each. Report what the runner printed and its exit code. Where a line names a fault, fix it from that line alone, without the rules or the docs, and say whether the line was enough. Where the runner says nothing, say so, and score how a tester would find the mistake.

**Report** (your final answer, plain text, under ~1600 words):
1. A table: the four versions × the nine criteria.
2. Per version, 3–5 lines: strongest and weakest point with evidence.
3. Criteria 8 and 9 again, one line per version each: the score and the one piece of evidence that decided it.
4. Your overall ranking with the weighting stated explicitly.
5. The minimum-working-test counts.
6. Any bug or rough edge you hit (not scored).
```
