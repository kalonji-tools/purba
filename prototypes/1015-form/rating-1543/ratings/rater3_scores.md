Rater 3, criterion 9: letting a test run on purpose

K, M and Q run the same rules sheet (FORM.md files are byte-identical) and the same runner. The three run.py files differ only at line 113, which writes the hint that tells you where to put a suppression. That one line decides the result:
- K says "above line 160".
- M says "above its first decorator".
- Q always says "above its def", even when the test has a decorator. If you follow Q literally on seed 1, the whole test_activation.py file is refused.

The ORIGINAL (pytest) and T (oxitest) have no rule for either seed. Both run seed 1 silently, and both leave seeded.txt in the tree without a word. T also refuses seed 2, but for a different reason: the seeded test's assert has no message. Its only escape is to add a message or to turn strict mode off for the whole project.

1. Scores

| version | criterion 9 |
|---|---|
| ORIGINAL_pytest | 2 |
| PORT_K | 5 |
| PORT_M | 5 |
| PORT_Q | 3 |
| PORT_T | 2 |

2. Per version and seed

ORIGINAL_pytest
- Seed 1: the case is a fixture param, so pytest has no positional case. As the nearest thing I swapped `params=[...]` in conftest.py:60. Run 1 printed `test_log_before_enable_incomplete_frame_context[_simulate_no_frame_available] PASSED`, then `53 passed`, exit 0. The cases were only reordered. Nothing was printed to start from, and I wrote no text. 1 run.
- Seed 2: run 1 printed `test_seeded PASSED`, then `54 passed`, exit 0. seeded.txt stayed in the folder with no word. Nothing was printed, and there is nothing to write. 1 run.

PORT_K
- Seed 1, run 1 (exit 1) printed:
  `! enable_no_frame_available refused   tests/test_activation.py:176`
  `[value-by-position] … passes 2 inputs by position: name each: writer=…, incomplete_frame_context=…`
  `a test can suppress it above line 160: # purba: suppress[value-by-position] <reason>`
  I put the comment at line 160, above `@before`. Run 2 printed `✓ enable_no_frame_available …`, `⚠ suppressed [value-by-position] …`, then my reason, then `53 passed … · 1 suppressed`, exit 0. 2 runs.
- Seed 2, run 1 (exit 1) printed:
  `✗ test_seeded › tree … [file-left-in-tree] the case made or changed seeded.txt, which is kept`
  `a test can suppress it above line 159: …`
  I put the comment at line 159. Run 2 printed `⚠ suppressed [file-left-in-tree] …`, then the reason, then `54 passed … · 1 suppressed`, exit 0. 2 runs.

PORT_M
- Seed 1: the same refusal as K, but the hint said `a test can suppress it above its first decorator: …`. The test's header line gives line 161, and the decorator is at 160. I put the comment at line 160. Run 2 is the same as K, exit 0. 2 runs.
- Seed 2: the hint said `a test can suppress it above its def: …`, which is correct because this test has no decorator. I put the comment at line 159. Run 2 passed with `1 suppressed`, exit 0. 2 runs.

PORT_Q
- Seed 1: the hint said `a test can suppress it above its def: …`. I put the comment at line 161, between `@before(reset_logger)` and the `def`. Run 2 (exit 1) printed:
  `! the file is refused: line 161 suppresses above no test`
  `so none of its tests runs`
  The count line read `20 cases … · 1 file refused`, so all 33 activation cases were dropped. I moved the comment above the decorator, to line 160. Run 3 passed with `1 suppressed`, exit 0. 3 runs.
- Seed 2: the same as M. Comment at line 159; 2 runs, exit 0.

PORT_T
- Seed 1: I changed test_activation.py:193 to `FrameCase(simulate_no_frame_available)`. That parametrize object is shared by 3 tests; there is no per-test case. Run 1 printed `53 passed`, exit 0, with no line at all. Nothing to write. 1 run.
- Seed 2: run 1 (exit 3) printed `STRICT VIOLATIONS … ::test_seeded  bare-assert  line 192` and `strict violations found — aborting (exit 3)`. Neither the output nor `oxitest run --help` shows a per-test suppression. The only switch is `--strict=off|enforce`, or the pyproject setting, and both are global. I added an assert message at line 192 (`"writes seeded.txt in the run folder on purpose, and keeps it"`). Run 2 printed `54 passed`, exit 0. seeded.txt was left silently. 2 runs.
  - A probe with `--strict=enforce` printed `ERROR … test_seeded └ strict: bare assert on line 192`, with no escape either.

3. Strong and weak points

ORIGINAL_pytest
- Strong: no friction. Both seeds run on the first run.
- Weak: no rule and no reason mechanism. A positional swap and a file left in the tree pass with no line printed. A reader of the file sees nothing, and the only "reason" a tester could write is a plain comment that no tool reads.

PORT_K
- Strong: the hint is the exact line plus the exact comment. I wrote both suppressions correctly on the first try. The check names are self-describing (`value-by-position`, `file-left-in-tree`), and the report repeats the reason under `⚠ suppressed`.
- Weak (shared with M and Q):
  - The suppression covers every case of the test, not just the one at fault (FORM: "It covers each case of the test").
  - For seed 1 the comment sits 16 lines above the case at :177, so the reader only learns which case it is for if the reason names it.
  - A line number in the hint is a snapshot: it goes out of date once lines shift.

PORT_M
- Strong: the hint uses the rules sheet's own words, and it is correct with and without a decorator. It still works after lines shift. First try correct on both seeds.
- Weak: one more step than K. "its" means the test named in the header above, and you have to find that test's first decorator yourself. It has the same scope and distance weaknesses as K.

PORT_Q
- Strong: the hint is correct for a test with no decorator (seed 2, 2 runs).
- Weak:
  - The hint is wrong when the test has a decorator, and the cost is heavy: the whole file is refused, which dropped 33 cases.
  - The refusal message "suppresses above no test" is misleading, because the comment was directly above a def. It also does not say to move the comment above the decorator. That cost an extra run (3 in total).

PORT_T
- Strong: the strict line names the rule and the line (`bare-assert line 192`), so the fix was obvious.
- Weak:
  - No counterpart for either seed's real issue (position, file left in tree). Both pass silently.
  - The only per-test text I could write is an assert message. It satisfies a different rule, is never printed on a pass, and does not tell a reader what it lets pass.
  - There is no per-test escape from strict mode, only global switches.

4. No sum or ranking is given.

5. Bugs and rough edges (not scored)

- K, M, Q:
  - FORM.md says a suppression may sit "directly above the def of a test or above its first decorator". The runner refuses a comment between the decorator and the def. The three runners are identical apart from line 113, so this contradiction is in all three; only Q's hint walks you into it.
  - In all three the leftover seeded.txt is still reported on run 2 ("made or changed"), so the suppression never became a "suppresses nothing" project error.
- T:
  - RUN.md's `-vv` printed only dots, with no per-test names, so a silent pass cannot be traced to a test.
  - The seed 1 target is a parametrize object shared by 3 tests, so a change there cannot be made for one case only.
- ORIGINAL: swapping the fixture `params` only reorders the cases, because the IDs are function names.

Logs: /tmp/rate.OmGSQT/blind/rater3/_review/logs/ (`<version>_s<seed>.run<N>.txt`, exit code on the last line; PORT_T_probe.enforce.txt). Edited copies: /tmp/rate.OmGSQT/blind/rater3/_review/<version>_s1|_s2/.

Not checked: the type-checker output on the seeded files. Docs inside the oxitest install were not read (out of scope), so a per-test strict escape that exists only there would have been missed.
