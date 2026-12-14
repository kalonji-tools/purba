The four ports in the custom form (M, Q, T, W) run the same `run.py`, `FORM.md`, tests and `cases.py`. Their runners differ only at the lines after `run.py:118`, which print a hint on how to suppress a check. Because of that, the four print the same lines for all three seeds and differ only in that hint. Each of those runners names the broken rule in brackets, names the case and its line, and for seeds 1 and 3 says exactly what to change. pytest and oxitest (K) print nothing for 2 of the 3 seeds, and in both the run exits 0. Only the four custom-form ports give a per-test way, with a reason, to let a rule break run. All raw outputs are in `/tmp/rate.B7J7i1/blind/rater2/_review/<VERSION>-<seed>.out`, and the last line of each file holds the exit code.

**1. Scores**

| version | 9 letting a case run on purpose | 8 what the line tells |
|---|---|---|
| ORIGINAL_pytest | 3 | 2 |
| PORT_K | 1 | 1 |
| PORT_M | 3 | 4 |
| PORT_Q | 4 | 4 |
| PORT_T | 4 | 4 |
| PORT_W | 4 | 4 |

**2. Evidence**

**ORIGINAL_pytest**
- **Criterion 9 (3):** pytest has no rule to break here, so the nearest tool is `xfail`. The failing line gives no pointer to it, so I wrote it from what I know of pytest: `pytest.param(False, "tests", marks=pytest.mark.xfail(raises=TypeError, strict=True, reason="name and should_log swapped on purpose"))`. The run then gave `52 passed, 1 xfailed`, exit 0.
  - The mark sits on the case itself, so a reader sees exactly which case it covers.
  - The mark does not let the case run: it expects a failure.
  - Under `-v` the reason is cut short to `XFAIL (name and ...)`; only `-rx` shows it in full.
- **Criterion 8 (2):**
  - Seed 1 has no named case. Its nearest form is swapping the fixture's `params` in conftest: 53 passed, exit 0, and only the order of the ids changes. A second probe swapped the values in a `test_disable` tuple. It printed `FAILED tests/test_activation.py::test_disable[False-tests] - TypeError: Inval...`, and the traceback shows `name = False / should_log = 'tests'`, so the swap is visible. It reads as a code error, not as "values in the wrong order".
  - Seed 2: `53 passed`, exit 0, and `seeded.txt` stays in the tree. Nothing is said.
  - Seed 3: no counterpart, because pytest cases never have names. The id is made up automatically, for example `test_disable[tests-False]`.

**PORT_K (oxitest, `strict = "abort"`)**
- **Criterion 9 (1):** nothing flags seed 1, so there is nothing to let through. oxitest has no way to excuse one test with a reason. Its only switch is `--strict=abort|enforce|off` for the whole run, or `strict` in `pyproject.toml`. A reason could only go in a plain comment that no tool reads.
- **Criterion 8 (1):**
  - Seed 1: `FrameCase(simulate_no_frame_available)` given by position gives `53 passed`, exit 0, with nothing printed.
  - Seed 2: `53 passed`, exit 0, and `seeded.txt` is left behind, again with nothing printed.
  - Seed 3: `SyntaxError: positional argument follows keyword argument`, pointing at line 62 (`)`). The real line is 54. The run reports `collected 0 items` and exits 3, so all 53 items in both files are lost. In the nearest legal form (the nameless case moved first), it reports `TypeError: parametrize() takes 0 positional arguments but 1 was given` at line 52. pyright and ty both point at 54:5, the right line.

**PORT_M**
- **Criterion 9 (3):** the printed line names `[value-by-position]` but gives no hint how to suppress it. I had to read FORM.md, section "The names of the checks". After that, one comment above the decorator made the run pass: `# purba: suppress[value-by-position] enable_no_frame_available gives its inputs by position on purpose…`. The run printed `⚠ suppressed [value-by-position] …` with the reason on the line below, `· 1 suppressed`, exit 0.
- **Criterion 8 (4):**
  - Seed 1: `! enable_no_frame_available refused tests/test_activation.py:176` / `[value-by-position] … passes 2 inputs by position: name each: writer=…, incomplete_frame_context=…`. It gives the cause, the place and the exact fix.
  - Seed 2: `✗ format_message › tree tests/test_add_option_format.py:42` / `what [file-left-in-tree] the case made or changed seeded.txt, which is kept`, printed 6 times, exit 1.
    - It names the file.
    - It gives the case's line, not line 36 where the file is written.
    - It does not say where to write instead, though FORM.md says to use TMPDIR or tempfile.
  - Seed 3: `! a case of test_disable at line 67 has no name, so the run cannot show it: bind each case to a name of its own, \`name = case(test, …)\`, once`. It gives the cause, the line and the fix. It has no bracketed name, because this check cannot be suppressed.

**PORT_Q**
- **Criterion 9 (4):** the line itself ends with `; a test can suppress it above its def: # purba: suppress[value-by-position] <reason>`. I copied that verbatim and filled in the reason. The result matched M exactly.
- **Criterion 8 (4):** the same as M, plus that tail on the seed 1 and seed 2 lines. This makes the seed 1 line about 214 characters long, and the seed 2 lines about 172 characters each, 6 times over. Seed 3 is the same as M.

**PORT_T**
- **Criterion 9 (4):** a single line under the count line reads `a test can suppress [value-by-position] above its def: # purba: suppress[<name>] <reason>`. I had to put the name in place of `<name>`, which is one small step. The line does not say which test it applies to.
- **Criterion 8 (4):** the same as M. For seed 2 the hint is printed once (25 lines of output) instead of six times.

**PORT_W**
- **Criterion 9 (4):** the hint sits on its own line under the bracket: `a test can suppress it above its def: # purba: suppress[value-by-position] <reason>`. It is the easiest of the four to copy as a whole line.
- **Criterion 8 (4):** the same as M. For seed 2 the hint is repeated six times, for 30 lines of output against M's 24.

What holds for all of M, Q, T and W under criterion 9:
- The comment must sit above the test's `def`, so it covers every case of the test. It ends up 16 lines away from the case it excuses.
- A reader learns which case it excuses only if the reason names that case.
- If no case breaks the rule any more, the suppression becomes an error: `! line 160 suppresses value-by-position, which test_… does not break`, `1 project error`, exit 1. So a suppression cannot quietly go out of date.

**3. Strong and weak points**

- **pytest**
  - Strong: the `xfail` mark sits on the case, and with `strict=True` it can not go stale.
  - Weak: nothing is said about a file left in the tree. The reason is cut short under `-v`.
- **K**
  - Strong: the type checkers point to the right line for seed 3.
  - Weak: two seeds pass with nothing said. One broken file means 0 items run, and the error points to line 62 instead of 54.
- **M**
  - Strong: every line it printed names its check, the case and the line, and for seeds 1 and 3 it gives the fix.
  - Weak: from the printed lines alone, a tester cannot find out how to suppress a check.
- **Q**
  - Strong: the fix and the way to suppress are both on the one line.
  - Weak: the lines grow very long, and seed 2 repeats the hint six times.
- **T**
  - Strong: the hint is printed once and lists the names.
  - Weak: the hint is far from the case it belongs to, it needs one substitution, and it comes after the count line.
- **W**
  - Strong: a line that can be pasted as it is.
  - Weak: six extra lines for seed 2.

The Q, T and W hints offer suppression for seed 2 too. There the real fix is to write the file under the case's temporary directory, so the hint points the wrong way.

**4.** I give no sum, no ranking and no weighting.

**5. Rough edges (not scored)**
- **A suppression above the case line is silently ignored.** In all four custom-form ports, the line is still refused with nothing new said. Q, T and W at least repeat "above its def"; M gives no clue at all.
- **The suppressed line still gives an order.** The `⚠ suppressed` line still says "name each: writer=…", though the break is on purpose.
- **Seed 2 is counted as a failure, not a refusal.** It shows as `6 failed`, though FORM.md says "a failure is the code's". The check also fires again on a second run, when the file already exists and holds the same content.
- **T's count line is not the last line.** Its hint line comes after it.
- **K's traceback shows a host path.** It points to oxitest's editable-install loader.
- **NOTES.md's count-line claim holds.** The count line shows no "skipped", as the notes say.

All six versions ran from their own copies, with TMPDIR set under `_review/`. I did not test a suppression with an empty reason, and I ran the type checkers only on the seed 1 and seed 3 copies of M and K. The M, Q, T and W seeds were applied once in M and copied, since their test files are byte-identical.
