RATER 3: seeds and suppression, six versions

The four form ports (K, M, T, W) share the same tests, FORM.md, NOTES.md and cases.py; I checked this with md5. Their run.py files differ in one thing only: whether the runner tells you how to suppress a check, and where.
- K never says it.
- M says it once, after the count line.
- T says it on its own line under the check.
- W adds it to the end of the check's line.

All four refuse seed 1 and seed 3 with lines that name the fix. All four fail seed 2 with a line that names the file. pytest and oxitest (Q) have no counterpart for seed 1 or seed 3. Seed 2 passes silently in both: exit 0, and seeded.txt is left in the tree.

M, T and W all print "above its def". Every test in these files has `@before`. A comment put directly above `def` is ignored with no message. It only works above the decorator.

1. Scores

| version | 9 (run on purpose) | 8 (what the line tells) |
|---|---|---|
| ORIGINAL_pytest | 2 | 2 |
| PORT_K | 2 | 4 |
| PORT_M | 3 | 4 |
| PORT_Q | 1 | 2 |
| PORT_T | 4 | 4 |
| PORT_W | 4 | 4 |

2. Evidence

ORIGINAL_pytest
- Criterion 9 = 2. No rule breaks, so there is nothing to suppress. The nearest tool is `pytest.param(False, "test", marks=pytest.mark.xfail(raises=TypeError, reason="values swapped by position on purpose…"))`. It printed `test_enable[False-test] XFAIL (values swap...)` and `52 passed, 1 xfailed`, exit 0. The FAILED output never points to xfail, and `-v` cuts the reason short. For a reader, the mark sits on the case line itself, with the exception and the reason. But it says "expected to fail", not "runs on purpose".
- Criterion 8 = 2.
  - Seed 1: no counterpart, because this test's inputs are fixtures, given by name. Nearest run: swap one `test_enable` tuple, `("test", False)` → `(False, "test")`. It printed `FAILED tests/test_activation.py::test_enable[False-test] - TypeError: Invalid...`, exit 1, and the trace shows `name = False / should_log = 'test'`. From the id and the locals I could infer the swap. The line blames loguru, not the case.
  - Seed 2: `53 passed in 0.13s`, exit 0, and seeded.txt was left behind. Nothing was said.
  - Seed 3: no counterpart; pytest cases have no names. Nearest run: `pytest.param("tests", False)`. It printed `test_disable[tests-False] PASSED`, exit 0. Nothing was said.

PORT_K
- Criterion 9 = 2. The lines name `[value-by-position]`, but say nothing about suppression, so I had to open FORM.md. My first placement, between `@before` and `def`, was ignored: same refusal, exit 1. The second, above `@before`, worked: `⚠ suppressed [value-by-position] …`, the reason on the next line, `53 passed … · 1 suppressed`, exit 0. For a reader, the comment names the check and gives the reason. But it sits at line 160, 17 lines above the case (line 177), and it covers both cases of the test.
- Criterion 8 = 4.
  - Seed 1: `! enable_no_frame_available refused tests/test_activation.py:176` / `[value-by-position] … passes 2 inputs by position: name each: writer=…, incomplete_frame_context=…`, exit 1. It says what broke and gives the exact fix.
  - Seed 2: `✗ format_message › tree …format.py:42` / `[file-left-in-tree] the case made or changed seeded.txt, which is kept`, once for each of the 6 cases, exit 1. It names the file. It points at the case line (:42), not at the write (:36), and gives no fix.
  - Seed 3: `! a case of test_disable at line 67 has no name, so the run cannot show it: bind each case to a name of its own, \`name = case(test, …)\`, once`, exit 1. It says what broke and gives the fix.

PORT_M
- The lines are the same as K's. After the count line, M adds: `a test can suppress [value-by-position] above its def: # purba: suppress[<name>] <reason>`. For seed 2 the name is `[file-left-in-tree]`. For seed 3 it adds nothing, which is correct.
- Criterion 9 = 3. The syntax comes from the output. But you must fill in `<name>` yourself, and find the test from the case line. Placing the comment "above its def" was ignored silently: exit 1, and the same hint again. Above the decorator, it worked: exit 0.
- Criterion 8 = 4, as K. The hint is far from the case and comes after the count.

PORT_T
- Under the check, aligned with `[`, T prints: `a test can suppress it above its def: # purba: suppress[value-by-position] <reason>`.
- Criterion 9 = 4. The comment is ready to copy, with the name filled in, right next to the case. "Above its def" cost me one run, as above.
- Criterion 8 = 4, as K. In seed 2 the hint repeats 6 times: 107 lines against K's 101.

PORT_W
- W puts the same hint at the end of the check's line, after `; `. The seed 1 line is about 214 characters long.
- Criterion 9 = 4, the same content as T.
- Criterion 8 = 4, as K. The one long line mixes "name each" and "suppress" in one sentence.

PORT_Q
- Criterion 9 = 1. Seed 1, `FrameCase(simulate_no_frame_available)`, breaks no rule: `53 passed`, exit 0, no message. I also probed a swap by position, `ActivationCase(False, "test")`. oxitest has no public `xfail` (I checked `dir(oxitest)`). `@oxi.mark.xfail(reason=…)` attaches only to the whole test. Without `strict=False`, it gave `8 xpassed · 44 passed · 1 xfailed`, exit 1. With `strict=False` it exits 0, but it marks 8 sound cases as xpassed. The reason is printed nowhere.
- Criterion 8 = 2.
  - Seed 1: `53 passed`, exit 0. This is harmless, because FrameCase has one field. The case is shared by 3 tests. In the swap probe, oxitest printed `shorter_prefix - test_enable` / `name = False, should_log = 'test'` / `TypeError: Invalid name … 'bool'`, then `1 error · 52 passed`, exit 1. pyright and ty both flag line 79.
  - Seed 2: `53 passed`, exit 0, and seeded.txt was left behind.
  - Seed 3: with the case left in its place, `SyntaxError: positional argument follows keyword argument` points at line 62 (`)`), not at line 54. It printed `collected 0 items`, exit 3, so both files were lost. With the case moved first: `TypeError: parametrize() takes 0 positional arguments but 1 was given` at line 52. It names no case and gives no fix. Again 0 items, exit 3.

3. Strong and weak points
- ORIGINAL_pytest. Strong: xfail goes on the case itself, with `raises=` and a reason. Weak: seed 2 is silent, seed 3 has no counterpart, and seed 1 shows only as loguru's TypeError.
- K. Strong: every seed is caught, and seeds 1 and 3 name the exact fix. The suppressed run prints the reason under the case. Weak: nothing printed leads to suppression. The seed 2 line gives no fix.
- M. Strong: one hint per run, which lists only checks that can be suppressed. Weak: the `<name>` placeholder; the hint is detached and does not name the test; the count is no longer the last line.
- T. Strong: a hint ready to copy, at the case. Weak: it repeats once per case; "above its def" is wrong for decorated tests.
- W. Strong: the same as T, with no extra lines. Weak: lines over 200 characters; the same "above its def" flaw.
- Q. Strong: pyright and ty catch a wrong type given by position. Weak: seeds 1 and 2 are silent. A seed 3 error loses all 53 items. The only xfail covers the whole test and hides its reason.

4. No sum, ranking or weighting is given.

5. Bugs and rough edges (not scored)
- All four form runners ignore a suppression placed between the decorator and `def`, with no message. FORM.md says "directly above the `def` of a test or above its first decorator", which allows that place. Nor does the runner report "a suppression that suppresses nothing".
- The `⚠ suppressed` line still says "name each: writer=…".
- FORM.md says a refused case prints a `--seed` line to repeat it. The refusals in seeds 1 and 3 print none; the seed 2 failures do.
- The count line has no skipped count. This confirms NOTES finding 6.
- In Q, `-vv` prints only dots, never case names. A failure header has no FAILED and no path, as NOTES says.

The outputs are in `/tmp/rate.B7J7i1/blind/rater3/_review/*.out`, with the changed copies next to them.

Not checked: I ran pyright and ty only on the seed 1 copies and on K's seed 3, not on every seed. I did not test whether a correctly placed suppression that suppresses nothing raises a project error.
