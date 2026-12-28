Scores are in /tmp/claude-rate-1896/rater2/_review/scores.txt. I ran each screen at least once, and basket on W and Y and sync on A to F three times.

**1. Scores, criterion 8**

| | basket | rows | mine |
|---|---|---|---|
| W | 4 | 4 | 4 |
| X | 2 | 3 | 2 |
| Y | 4 | 5 | 3 |
| Z | 3 | 2 | 3 |

| | sync |
|---|---|
| A | 3 |
| B | 5 |
| C | 4 |
| D | 3 |
| E | 2 |
| F | 4 |

**2. Per letter**

**W**
- Strong: every stop names its test: `test_mine.py::test_large_loan in the debugger`. That matters in basket and mine, where the Pdb line names only a shared helper (`shop/loan.py(18)pay_off()`).
- Weak: the order flips. At the first stop, the name stands above the test's output. At later stops the output comes first: `10 percent off 200`, then `test_basket.py::test_member in the debugger`. That line reads two ways: output of this stop, or a leftover of what came before.
- Not needed: the name on all five stops in rows, where the Pdb line already says `test_weight()`.
- Missing: finished tests are held back. In mine, `test_rate failed` appears only after both `test_small_loan` stops. In one basket run, `test_guest` ended, yet its result came only after both `test_member` stops.

**X**
- Strong: the banner `PDB set_trace` says plainly that the debugger has the terminal, and `(Pdb)` is there. In rows, the Pdb line gives `test_weight()`.
- Weak: no test name at a stop. In basket and mine, only `shop/basket.py(4)discount()` shows, so the tester must type `w`. In mine, a bare `F` stands before the first stop and does not say which test failed.
- Reads two ways: `IO-capturing turned off` suggests you see all output, but `10 percent off 1000`, printed just before, is not shown. The tester may think that nothing was printed.
- Not needed: the full-width `PDB continue (IO-capturing resumed)` banner after each `c`.

**Y**
- Strong: the name comes once, then output, location and prompt in the order they happened: `weighing row 2`, location, `(Pdb)`. Rows reads as one clean session, and the Pdb line repeats `test_weight()`.
- Weak: a later stop in a shared helper has no name. At the third `test_large_loan` stop, the name is over ten lines up. The tester must infer "no new name means the same test", and nothing says so.
- Reads two ways: a nameless second stop is the same test, or a stop the runner did not label.
- Missing: like W, it holds back `test_rate failed` until `test_small_loan` ends.

**Z**
- Strong: name and progress stand on the last line at each stop and after each command: `1/4 ⣷ test_small_loan`.
- Weak: the `(Pdb)` prompt never shows on the final screen; the spinner line stands in its place. Nothing says that the run waits for the tester.
- Reads two ways: a moving spinner with a test name means "still running" as easily as "your turn". One typed `c` in rows was wiped off the screen.
- Missing: no file name. `1/4` does not say that the one finished test failed.

**A**
- Strong: the test's own output is live, so `rolling back, waiting for the lock on orders...` appears right after the first Ctrl-C and explains the wait. The spinner line names `test_push`.
- Weak: no answer to either Ctrl-C. After the second it goes on: `2/4 test_pull`.
- Reads two ways: `ERROR test_push — KeyboardInterrupt:` could be the test's own error. The summary `1 failed · 1 error · 2 passed` never says that the run was interrupted.
- Not needed: `tip 2 assertions without messages`.

**B**
- Strong: `a second interrupt exits at once` tells what to do next. Then `test_push interrupted`, with its output, which holds the reason. All four tests have a verdict, and `4 cases: 2 passed, 1 failed, 1 interrupted` closes it.
- Weak: the first Ctrl-C line does not name the test that hangs. `interrupt: SIGINT` is jargon.

**C**
- Strong: the same lines as B, with all four tests listed.
- Weak: no closing count. It stops after `test_ping_again passed`, so the tester cannot tell whether the list is complete.

**D**
- Strong: the same hint and the same `test_push interrupted` block.
- Weak: `test_pull` and `test_ping_again` are not mentioned, and there is no count. That reads two ways: they did not run, or their results were lost. A side-effect probe with a similar file showed that the test after the hang never ran.

**E**
- Strong: gives the exact line, `shop/sync.py:10: KeyboardInterrupt`.
- Weak: never names `test_push`, shows none of its output, and gives no hint after the first Ctrl-C (`.^C^C`).
- Reads two ways: `1 passed in 2.34s` looks like a good end. The other three tests are visible only by comparing with `collected 4 items`.
- Not needed: the platform and plugin header.

**F**
- Strong: as D, plus `4 cases: 1 passed, 1 interrupted, 2 unreached`. The same probe confirmed that "unreached" was true.
- Weak: it does not name the two unreached tests, and offers no way to run them.

**3. My own test**
`test_mine.py` has four tests: a quick failing one, `test_small_loan` (two stops), a 2.5 s passing one, and `test_large_loan` (three stops, then fails).
Both loan tests stop inside the same helper, `shop/loan.py` `pay_off()`, and both start with `paid 50`, so only the runner can say whose stop it is.

**4. Rough edges (not scored)**
- The run is not fully blind. X and E print `pytest-9.2.0`; W, Y, B, C, D and F print `purba`. My `w` command in W and Y also showed install paths, `/venv/` for W and `/venv-rated/` for Y. I did not open runners/ and did not use this in the scores.
- W's order varies: `test_guest` stopped first in one basket run of three.
- In W and Y, the first stop in rows shows `test_rows.py(11)` at the `for` line; later stops show line 13, `breakpoint()`.
- I judged Z from the final screen the script prints. `(Pdb)` may flash before the spinner redraws; I could not see that.
- I added a temporary probe test in A to F to check D and F, and removed it.
