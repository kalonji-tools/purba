K, Q and T are one form with the same FORM.md, tests and cases.py. Their runners differ in one line, run.py:113, which sets where the printed hint says the suppression comment goes. K says "above its first decorator" (or "its def" when the test has none), Q always says "above its def", and T gives "above line N". Every one of the 18 tests in those ports has `@before(reset_logger)`. So the difference shows in seed 1: K and T let the test run in 2 runs, and Q took 3. Q's hint put the comment between the decorator and the def, and the runner then refused the whole file. M (oxitest) and the pytest original have no per-test way to let a breach run with a reason. Pytest prints nothing for either seed. M only has a project-wide `strict` switch.

**1. Scores (criterion 9)**

| version | 9 |
|---|---|
| ORIGINAL_pytest | 1 |
| PORT_K | 5 |
| PORT_M | 2 |
| PORT_Q | 3 |
| PORT_T | 5 |

**2. Per version, per seed**

*ORIGINAL_pytest*
- **Seed 1:** the case's only value given by position is the fixture's `params` list, so the nearest thing was to swap its two entries at tests/conftest.py:60. Run 1: every test `PASSED`, `53 passed`, exit 0. Nothing was printed and there is nothing to write. **1 run.**
- **Seed 2:** run 1 printed `tests/test_add_option_format.py::test_seeded PASSED` and `54 passed`, exit 0. `seeded.txt` was left in the folder and nothing reported it. **1 run**, with no reason possible.

*PORT_K*
- **Seed 1:**
  - Run 1 printed `! enable_no_frame_available refused tests/test_activation.py:176`, then `[value-by-position] … passes 2 inputs by position: name each: writer=…, incomplete_frame_context=…`, then `a test can suppress it above its first decorator: # purba: suppress[value-by-position] <reason>`. Exit 1.
  - I put the comment at test_activation.py:160, above `@before`.
  - Run 2 printed `✓ enable_no_frame_available …`, then `⚠ suppressed [value-by-position] …` with my reason on the next line. The count line was `53 passed … · 1 suppressed`, exit 0. **2 runs.**
- **Seed 2:**
  - Run 1 printed `✗ test_seeded › tree`, then `[file-left-in-tree] the case made or changed seeded.txt, which is kept`, then `a test can suppress it above its def: # purba: suppress[file-left-in-tree] <reason>`. Exit 1.
  - I put the comment at test_add_option_format.py:159.
  - Run 2 printed `✓ test_seeded`, then `⚠ suppressed [file-left-in-tree] …` with the reason. `54 passed · 1 suppressed`, exit 0. **2 runs.**

*PORT_Q*
- **Seed 1:**
  - Run 1 was the same as K, except the hint said `a test can suppress it above its def: …`.
  - Following it, I put the comment at line 161, between `@before` (line 160) and the `def`.
  - Run 2 printed `! the file is refused: line 161 suppresses above no test`, then `so none of its tests runs`. The count was `20 cases: 20 passed … · 1 file refused`, exit 1. All 33 activation cases dropped out of the run, and nothing said to move the comment above the decorator.
  - I moved it to line 160. Run 3 passed with `· 1 suppressed`, exit 0. **3 runs.**
- **Seed 2:** the same as K (`above its def`, line 159). **2 runs.**

*PORT_T*
- **Seed 1:** the hint was `a test can suppress it above line 160: …`. I put the comment at line 160. Run 2 passed with `· 1 suppressed`, exit 0. **2 runs.**
- **Seed 2:** the hint was `a test can suppress it above line 159: …`. I put the comment at line 159. Run 2 passed with `· 1 suppressed`, exit 0. **2 runs.**

*PORT_M*
- **Seed 1:** M has no case named `enable_no_frame_available`. The nearest is `no_frame_available` in a parametrize shared by three tests, test_activation.py:191-194. I changed it to `FrameCase(simulate_no_frame_available)`, so the change reached all three tests. Run 1 printed `53 passed`, exit 0. M has no rule against this, so there was nothing to write. **1 run.**
- **Seed 2:**
  - Run 1 printed `STRICT VIOLATIONS … test_add_option_format.py::test_seeded  bare-assert  line 192` and `strict violations found — aborting (exit 3)`. Exit 3, and no test ran. The output gives no hint on how to let a test run.
  - I found no per-test switch. `oxitest run --help` offers only `--strict=abort|enforce|off`, `oxi.mark` has no attributes, and `oxitest query marks` printed "No results".
  - Run 2, with `--strict=enforce`, printed `ERROR … test_seeded └ strict: bare assert on line 192` and `1 error · 53 passed`, exit 1.
  - I then set `strict = "off"` at pyproject.toml:7, with a reason comment on line 6.
  - Run 3 printed `54 passed` and `tip 1 assertions without messages: …:192`, exit 0. `seeded.txt` was left in the folder and nothing reported it. **3 runs.**
  - An assert message would also make the test pass, but that obeys the rule rather than letting the breach run.

**3. Strong and weak points**

- **ORIGINAL_pytest**
  - Strong: no friction; both seeds run at once.
  - Weak: no printed line and no place for a reason. The swapped params and the file left in the tree both go unseen, so a reader of the test file learns nothing.
- **PORT_K**
  - Strong: the hint gives the exact comment, names the check, and fits the test's own shape ("first decorator" or "def"). Both seeds took the minimum 2 runs.
  - Strong: the report repeats the ⚠ line and the reason under the case, and the count line adds `1 suppressed`. A suppression that suppresses nothing is caught. My probe printed `! line 160 suppresses value-by-position, which test_log_before_enable_incomplete_frame_context does not break`, exit 1.
  - Weak: the hint has no line number. The test's header line, `(tests/test_activation.py:161)`, points at the def, so you look up for the decorator.
  - Weak (K, Q and T): a suppression covers every case of the test (FORM.md:210). The comment at line 160 also covers `enable_f_globals_name_absent`, and it sits 17 lines above the case it is for. A reader learns which case it is for only if the reason says so.
- **PORT_Q**
  - Strong: the final text is the same as K's. Seed 2, whose test has no decorator, took 2 runs.
  - Weak: run.py:113 hard-codes `where = "its def"`. That is wrong for all 18 ported tests and contradicts FORM.md:210 ("above its first decorator").
  - Weak: following the hint refuses the whole file and hides 33 cases. The follow-up line ("above no test") does not say where to move the comment.
- **PORT_T**
  - Strong: an exact line number, with nothing to interpret. Both seeds took 2 runs.
  - Weak: the refusal block holds three different numbers (case :176, header :161, hint 160). I did not probe this, but a line number goes stale after any edit above it. The same per-test scope weakness as K applies.
- **PORT_M**
  - Strong: the strict line names the rule and its line. The `tip` keeps reporting the bare assert after strict is off.
  - Weak: there is no per-test suppression. The only switch is project-wide: pyproject `strict` or `--strict`. It turns off every strict rule for every test (the help lists bare-assert, dict-parametrize, missing mark reason and marker-without-description). The reason lives in pyproject.toml, not in the test file.
  - Weak: abort mode stops the whole run (0 of 54 tests ran). M has no check for values by position or for a file left in the tree.

**4.** I give no sum and no ranking, as asked.

**5. Bugs and rough edges (not scored)**
- Q's runner hint disagrees with Q's own FORM.md for decorated tests.
- In K, Q and T, the file-left-in-tree breach is marked `✗` (failed) under the check name `tree`, while value-by-position is marked `!` (refused). This matches FORM.md:193, but a tester sees two verdict marks for the same kind of thing.
- In K, Q and T, `seeded.txt` stays in the run folder (by design), and the rerun still triggered the check.
- In M, `--strict=enforce` reports the breach as `ERROR`, and the run aborts on a single bare assert.

All outputs (`{K,Q,T,M,O}_s{1,2}_run{N}.txt`, `M_s2_probe_enforce.txt`, `probe_K_stale.txt`) and the seeded copies are in /tmp/rate.OmGSQT/blind/rater2/_review/.

I did not probe whether T's line number goes stale after an edit, or what the type checkers make of the seeds. I counted M's `--strict=enforce` probe as one of its seed-2 runs.
