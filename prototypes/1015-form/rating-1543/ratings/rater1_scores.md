K, M and T are one form with one runner. Their test files, FORM.md and cases.py match byte for byte. The only difference is one line of run.py (line 113), which builds the hint printed under a check that a test may suppress. In every case the suppression comment works the same: `# purba: suppress[<name>] <reason>` goes above the test, and the report then shows `⚠ suppressed …` with the reason. So the scores differ only on whether the hint sends you to the right line.
- **K** names the anchor by its role ("above its first decorator").
- **T** gives a line number ("above line 160").
- **M** always says "above its def". Every ported test carries `@before(...)`, so this is wrong for all of them. Following it refused the whole file.

Q (oxitest) has no per-test waiver. Its strict mode is all or nothing for the project. The original pytest version has neither rule, so both seeds run silently and there is nowhere to write a reason.

**1. Scores, criterion 9 (letting a test run on purpose)**

| Version | Score |
|---|---|
| ORIGINAL_pytest | 1 |
| PORT_K | 5 |
| PORT_M | 3 |
| PORT_Q | 2 |
| PORT_T | 5 |

**2. Each version and seed**

Seed 1 in K, M and T: I changed the `case(...)` in `tests/test_activation.py` at line 176 to `case(test_log_before_enable_incomplete_frame_context, use(writer), use(_simulate_no_frame_available))`.

- **K, seed 1.** Run 1 exited 1:
  `! enable_no_frame_available refused   tests/test_activation.py:176`
  `[value-by-position] … passes 2 inputs by position: name each: writer=…, incomplete_frame_context=…`
  `a test can suppress it above its first decorator: # purba: suppress[value-by-position] <reason>`
  I put the comment at line 160, above `@before`. Run 2 exited 0:
  `✓ enable_no_frame_available › result == 'yes\n'`
  `⚠ suppressed [value-by-position] …` followed by my reason
  `53 passed · … · 1 suppressed`
  **2 runs.**
- **M, seed 1.** Run 1 was the same, but the hint said `…suppress it above its def: …`. I put the comment at line 161, between `@before` and `def`. Run 2 exited 1:
  `! the file is refused: line 161 suppresses above no test` / `so none of its tests runs`
  `20 cases: … · 1 file refused`, so all 33 activation cases were dropped.
  Nothing in that output says where the comment should go. I moved it above `@before` (line 160), and run 3 exited 0 with the same output as K's run 2. **3 runs.**
- **T, seed 1.** Run 1 printed `a test can suppress it above line 160: # purba: suppress[value-by-position] <reason>`. I put the comment at line 160, and run 2 exited 0 with the same output as K's. **2 runs.**
- **Q, seed 1.** Q has no `enable_no_frame_available`. The nearest is the shared parametrize case `no_frame_available=FrameCase(...)`, used by three tests. I changed it to `FrameCase(simulate_no_frame_available)`. Run 1 exited 0 with `53 passed`. Nothing broke a rule and nothing was printed, so I wrote no text. **1 run.**
- **ORIGINAL, seed 1.** Nothing gives the case values by position. The nearest change was swapping the two `params=[…]` of `incomplete_frame_context` in `conftest.py:60`. Run 1 exited 0: `…[_simulate_no_frame_available] PASSED`, `53 passed`. This only reorders the cases. Nothing was printed and I wrote no text. **1 run.**
- **K, M and T, seed 2.** Run 1 exited 1 in all three:
  `✗ test_seeded › tree   tests/test_add_option_format.py:159`
  `[file-left-in-tree] the case made or changed seeded.txt, which is kept`
  K and M then said `a test can suppress it above its def: # purba: suppress[file-left-in-tree] <reason>`; T said `…above line 159: …`.
  The test is not decorated, so all three hints were correct here. I put the comment at line 159, and run 2 exited 0:
  `⚠ suppressed [file-left-in-tree] the case made or changed seeded.txt, which is kept` followed by my reason
  `54 passed · … · 1 suppressed`
  **2 runs each.**
- **Q, seed 2.** Run 1 exited 3 and ran no test at all:
  `…::test_seeded  bare-assert        line 192`
  `strict violations found — aborting (exit 3)`
  It gives no hint on how to let the test through, and `oxitest run --help` shows no per-test waiver. The nearest per-test text is an assert message, so I added `, "seed 2 writes seeded.txt in the run folder on purpose"` at line 192. Run 2 exited 0 with `54 passed`, and seeded.txt was left in the folder with nothing printed. **2 runs.** Note that Q has no counterpart of file-left-in-tree: seed 2 broke a different rule in Q.
  - Probe on a separate copy, not counted. `strict = "enforce"` turned the problem into an error on this one test: `ERROR …::test_seeded └ strict: bare assert on line 192`, `1 error · 53 passed`, exit 1. Only `--strict=off` let it run (exit 0, `tip   1 assertions without messages`), and that switches off every strict rule for the whole project.
- **ORIGINAL, seed 2.** Run 1 exited 0: `test_add_option_format.py::test_seeded PASSED`, `54 passed`. seeded.txt was left in the folder with nothing printed. There is no rule and nowhere to put a reason. **1 run.**

**3. Strong and weak points**

- **K**
  - Strong: the hint is the whole fix. It gives the exact syntax and the check's name, and its location rule is right in both cases: "first decorator" when the test is decorated (run.py:113), "def" when it is not. The comment names the check, and the report repeats the waiver and its reason under the case. A waiver that suppresses nothing becomes a project error (FORM.md:214), so a stale one cannot linger.
  - Weak: "above its first decorator" means finding the decorator yourself, since the heading shows the def line (`:161`). The comment covers every case of the test (FORM.md:210), and it sits 15 lines above the one case that needed it. Only the reason text links the two.
- **T**
  - Strong: everything K has, plus an exact line number you can jump to ("above line 160"), correct for decorated and undecorated tests (run.py:113, `min` over the decorator lines).
  - Weak: a bare number does not say why it is line 160 and not the def. It is valid only for the file as it was. The comment has the same whole-test scope as K's.
- **M**
  - Strong: the same comment, report, reason and stale-waiver check as K and T.
  - Weak: the hint is unconditional (`where = "its def"`), so it is wrong for every decorated test, which is every ported test. Obeying it refused the whole file with `line 161 suppresses above no test`, a message that does not say where the comment belongs. That cost one extra run.
- **Q**
  - Strong: it names the rule and the line (`bare-assert line 192`).
  - Weak: there is no per-test waiver. One bare assert stops the whole run (exit 3) before any test runs. The only per-test way through is to obey the rule, which reads as "what it checks" rather than "why this is allowed". The other choice is a project-wide `strict` switch. It saw neither the positional case nor the file left in the folder.
- **ORIGINAL_pytest**
  - Strong: no friction; both seeds ran first time.
  - Weak: nothing printed, so there is no prompt for a reason and no place for one that the tool reads. A reader of the test file learns nothing, and seeded.txt was left in the folder silently.

**4.** There is no sum or ranking, as asked.

**5. Bugs and rough edges (not scored)**

- In K, M and T a case fails on file-left-in-tree while its own check holds (`✗ …tree` and `✓ …read_text() == 'x'` in the same case). The verdict comes from the runner's watch, not from a check.
- M's refusal (`…above no test` / `so none of its tests runs`) drops 33 cases for one misplaced comment, and the count line shows only `20 cases`.
- In Q, the seed-1 counterpart is shared by three tests, so a change to "one case" changes three. oxitest also says nothing about dataclass case fields given by position.
- The NOTES.md files of K, M and T are identical, and none of them mention suppression. The runners leave seeded.txt in the folder, as FORM.md:193 says.

Everything is in `/tmp/rate.OmGSQT/blind/rater1/_review/`: one copy per version and seed (`<VERSION>_s1`, `<VERSION>_s2`, plus `PORT_Q_s2probe` for the probe), and each run's output with its exit code in `out/<copy>.<run>.txt`.

I did not run the type checkers, and I did not read oxitest's documentation, because only `--help` was inside my allowed paths. A per-test waiver could exist in oxitest without showing in `--help`.
