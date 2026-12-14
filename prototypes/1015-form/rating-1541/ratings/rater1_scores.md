The four form ports (K, M, Q, T) are byte-identical in FORM.md, cases.py and the tests. Their run.py differs only in how it tells a tester that a check can be suppressed: K says it once under the count line, M appends it to the check's line, T puts it on its own line under that line, and Q does not say it. All four catch all three seeds with clear lines.

All four share one trap. The hint says "above its def", but a `# purba: suppress[...]` comment placed between `@before(reset_logger)` and `def` is ignored without a word: the run printed the same refusal and exited 1. A comment above the case line is ignored the same way. Only a comment above the first decorator works.

pytest (ORIG) and oxitest (W) printed nothing for seed 2. They show seeds 1 and 3 only as plain Python errors, or not at all.

1. Scores

| version | 9 (letting a case run on purpose) | 8 (what the line tells) |
|---|---|---|
| ORIGINAL_pytest | 2 | 2 |
| PORT_K | 3 | 4 |
| PORT_M | 4 | 4 |
| PORT_Q | 2 | 4 |
| PORT_T | 4 | 4 |
| PORT_W | 1 | 2 |

Exit codes:

| run | ORIG | K, M, Q, T | W |
|---|---|---|---|
| seed 1 | 1 | 1 | 0 |
| seed 2 | 0 | 1 | 0 |
| seed 3 | no counterpart | 1 | 3 |
| comment between decorator and def | – | 1 (ignored) | – |
| comment above `@before` | – | 0 | – |
| pytest xfail | 0 | – | – |

2. Evidence

**K, M, Q and T: the same core lines**
- Seed 1 (`case(test_…, use(writer), use(_simulate_no_frame_available))`): `! enable_no_frame_available refused   tests/test_activation.py:176` / `[value-by-position] enable_no_frame_available passes 2 inputs by position: name each: writer=…, incomplete_frame_context=…`. It gives what went wrong, the case line, and the exact change.
- Seed 2: `✗ format_message › tree   tests/test_add_option_format.py:42` / `[file-left-in-tree] the case made or changed seeded.txt, which is kept`. It gives the file and the case, printed 6 times (once per case). It points at the case line (42), not at the line that writes the file (36). It does not say where to write instead (the case's temp directory).
- Seed 3: `! a case of test_disable at line 66 has no name, so the run cannot show it: bind each case to a name of its own, \`name = case(test, …)\`, once`. It gives what, where, why and the fix. It has no bracket name and no hint, which is right because this check cannot be suppressed.
- The suppression, once it is above the decorator, gives the same output in all four. Under the case: `⚠ suppressed [value-by-position] … ` with the reason on the next line. The count line adds `· 1 suppressed`. Exit 0.
- The comment covers every case of the test, here 2. Neither checker flags seeds 1 or 3 (pyright 26 errors and ty 25 diagnostics both before and after).

**PORT_K (9 = 3, 8 = 4)**
- 9: the only hint is a footer under the count line: `a test can suppress [value-by-position] above its def: # purba: suppress[<name>] <reason>`. You must fill in `<name>` yourself, and the hint is far from the case. Following "above its def" literally failed: the same `! … refused`, exit 1, and no warning.
- 8: the core lines above; the seed-2 footer appears once, not 6 times.

**PORT_M (9 = 4, 8 = 4)**
- 9: the hint, with the name already filled in, is glued onto the check's line: `…incomplete_frame_context=…; a test can suppress it above its def: # purba: suppress[value-by-position] <reason>`. It can be copied as is. It has the same "above its def" trap, and on the failed try it repeated the same advice.
- 8: the core lines are intact, but the line is 220 characters (172 for seed 2), and the seed-2 hint repeats 6 times.

**PORT_Q (9 = 2, 8 = 4)**
- 9: the printed lines give only `[value-by-position]`, with no syntax and no sign that the check can be suppressed. I could only write the comment from FORM.md's "names of the checks" section, which does say "or above its first decorator".
- 8: the core lines, with no extra text. For seed 2 it offers no suppression as a remedy.

**PORT_T (9 = 4, 8 = 4)**
- 9: the filled-in hint is on its own aligned line: `a test can suppress it above its def: # purba: suppress[value-by-position] <reason>` (90 characters). It is the easiest to copy, but it has the same trap.
- 8: the core lines are unchanged. Seed 2 adds 6 hint lines.

**ORIGINAL_pytest (9 = 2, 8 = 2)**
- Seed 1 has no counterpart: the frame case takes its fixtures by name. As the nearest thing, I swapped the values of the `test_enable` tuple `("tests.test_activation", True)`. The run printed `test_enable[True-tests.test_activation] FAILED`, then `E TypeError: Invalid name, it should be a string (or None), not: 'bool'`, and the locals `name = True / should_log = 'tests.test_activation'`. You can work out the swap, but it is reported as a fault in the code under test.
- Seed 2: `53 passed`, exit 0, and `seeded.txt` is left in the folder.
- Seed 3 has no counterpart: cases are unnamed by design, and the ids are made from the values (`test_disable[-False]`).
- 9: there is no rule to let run. What a tester has instead is `pytest.param(..., marks=pytest.mark.xfail(reason="…"))`. The reason sits on the case, but it lets any failure pass, and `-v` printed only `XFAIL`, without the reason. The result was `52 passed, 1 xfailed`.

**PORT_W (9 = 1, 8 = 2)**
- Seed 1 (`FrameCase(simulate_no_frame_available)`): it passes silently, `53 passed`, exit 0. At `-vv` the output is still only dots. pyright and ty are both clean.
- Seed 2: `53 passed`, exit 0, and `seeded.txt` is left at the root.
- Seed 3: `TypeError: parametrize() takes 0 positional arguments but 1 was given` at `line 52 … @oxi.parametrize(`, with a traceback through oxitest's loader, then `collected 0 items`, `1 collection error`, exit 3. It does not say "give the case a name". pyright and ty both catch it at the exact line 53: `Expected 0 positional arguments`.
- 9: seed 1 breaks no rule, so there is nothing to let run. `oxitest query marks` printed "No results". The only option is a plain comment that no tool reads.

3. Strong and weak points
- **K, M, Q, T**
  - Strong: every seed is caught. Seeds 1 and 3 give the exact fix. A suppression shows its reason under the exact case and adds a count.
  - Weak: the "above its def" placement is ignored silently, and so is a comment above the case. The seed-2 line names neither the line that writes the file nor where to write. For seed 2 the hint in M and T offers suppression, 6 times, as the only printed remedy for a real leak.
- **K**: the footer is printed once and is quiet, but it holds a `<name>` template away from the case.
- **M**: the hint can be copied as is, but the lines get long (220 characters).
- **Q**: the cleanest lines, but they do not show the way to let a case run.
- **T**: the clearest hint, at the cost of an extra line on every failure.
- **ORIG**: the ids make the swap visible. It misses seed 2, and xfail is too broad and hides its reason.
- **W**: the type checkers catch seed 3 before the run. One bad file stops all 53 items, and seeds 1 and 2 are silent.

4. No sum, ranking or weighting.

5. Bugs and rough edges (not scored)
- **K, M, Q, T, misplaced suppression:** a suppression comment anywhere but above the first decorator gets no message at all. FORM.md's "directly above the def … or above its first decorator" allows the place the runner ignores.
- **K, M, Q, T, count line:** it has no skipped count, which confirms K's NOTES finding 6.
- **W, verbosity:** `-vv` ("full") prints only dots.
- **W, collection error:** the error shows oxitest's internal loader frame. One collection error drops the other file's 20 tests too.
- **pytest:** the short summary truncates the error to `- Ty...`.

Scratch copies, the scripts and all run logs are in `/tmp/rate.B7J7i1/blind/rater1/_review/` (logs in `out/`).

Not checked: oxitest's docs or source, so it may have an xfail-like mark I could not find from `--help` and `query`. No same-type swap could be built for seed 1, so a silent wrong-order pass was not measured.
