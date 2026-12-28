All steps are done, and the scores are in /tmp/claude-rate-1896/rater3/_review/scores.txt. "Name line" below means `<test id> in the debugger`.

**1. Scores, criterion 8**

| | basket | rows | mine |
|---|---|---|---|
| W | 2 | 3 | 2 |
| X | 3 | 3 | 3 |
| Y | 5 | 4 | 5 |
| Z | 4 | 4 | 3 |

| | sync |
|---|---|
| A | 2 |
| B | 5 |
| C | 3 |
| D | 4 |
| E | 5 |
| F | 3 |

**2. Per letter**

**W**
- Strong: the stop is unmistakable (`PDB set_trace (IO-capturing turned off)`), and `(Pdb)` stays visible.
- Weak: on basket and mine no test is named, only `shop/basket.py(4)discount()`. All six stops in mine look the same; only a lone `.` marks the change of test. On rows, the pdb line itself gives `test_weight()`, hence the 3.
- Needed, not printed: what the code printed (`10 percent off 1000`, `weighing row 2`). It appears only after a failure.
- Not needed: the wide `>>>>` rules, and "IO-capturing resumed" after each `c`.

**X**
- Strong: the test name and progress stand at each stop (`0/2 ⣷ test_member`), with the code's output (`weighing row 3`).
- Weak: `(Pdb)` never shows on the final screen. A spinner line stands in its place (`0/2 ⢿ test_member`, then the typed `c`). Nothing says that the run waits for input.
- Two readings: the spinner line can mean "still running" or "stopped, type now". It reads as running; in fact it waits.
- Not needed: the same spinner line twice around one stop.

**Y**
- Strong: every stop has the name line, the output, the place and `(Pdb)`. In mine I always knew which till I was in, even when evening ran before morning.
- Weak: the order changes. At a test's first stop the name line stands above the output; at later stops the output comes first (`scanned cake`, then the name line).
- Two readings: that `scanned cake` can belong to the previous stop or to this one. It was printed on the way to this one.
- Not needed on rows: the repeated name line, because pdb already says `test_weight()`.
- Not printed: which stop of the test this is.

**Z**
- Strong: the name line comes once per test, then output, place, `(Pdb)`, always in the same order. This is the least text of the four, and enough on rows, where pdb repeats `test_weight()`.
- Weak: later stops in shared code name no test. In mine, the third stop shows only `scanned tea` and `till.py(8)scan()`. The name is about 10 lines up, and further after a `w`.
- Two readings: a stop without a name line can be the same test or the next one. It is the same test, but the screen never states that rule.

**A**
- Strong: it gives the exact line, `shop/sync.py:10: KeyboardInterrupt`.
- Weak: no answer to the first Ctrl-C (`test_sync.py .^C^C`). The hung test is never named, and "rolling back, waiting for the lock" is not shown.
- Two readings: `1 passed in 2.34s` can look like a good, complete run. Three of the four collected tests are not accounted for.
- Not needed: the `--full-trace` hint.

**B**
- Strong: the first Ctrl-C gets an answer and a next step (`a second interrupt exits at once`). Then `test_push interrupted`, with the output that explains the wait (`waiting for the lock on orders...`).
- Strong: `4 cases: 1 passed, 1 interrupted, 2 unreached` accounts for every test.
- Not printed: the names of the two unreached tests, and the line where it hung.

**C**
- Strong: the same interrupt message and `test_push interrupted` block as B.
- Weak: it stops there, with no count. Nothing says that `test_pull` and `test_ping_again` never ran.
- Two readings: the file has two tests, or the rest was dropped. The second is true.

**D**
- Strong: the same interrupt message and block, and all four tests get a result.
- Weak: no closing count. The last line is `test_ping_again passed`, which reads like a normal end.
- Two readings: `test_pull failed` stands below the interrupt, so it can look caused by it. It is an ordinary failure (`expected 3`, `reading 2`).

**E**
- Strong: as D, plus `4 cases: 2 passed, 1 failed, 1 interrupted`, which closes the account.
- Weak: `test_pull failed` has the same two readings as in D. The interrupted test, which the tester cares about most, is not last; the `test_pull` block stands below it.

**F**
- Strong: the only one that names the hung test while it hangs (`1/4 ⣯ test_push`), with its live output. The final count covers all four tests.
- Weak: the runner says nothing on either Ctrl-C. The first shows only the code's text, glued on: `^Crolling back, waiting for the lock on orders...`.
- Weak: the second Ctrl-C ended only that test. The run went on to `test_pull` and did not say so.
- Two readings: `ERROR test_push — KeyboardInterrupt:` (nothing after the colon) can be a fault in the test or the tester's own key press.
- Not needed: the "assertions without messages" tip.

**3. My test**

`test_mine.py` with `shop/till.py`: morning and evening tills each scan tea, cake, tea through one shared `scan()` that prints, sleeps 0.2 s and stops. That gives three stops per test with the same output and the same place, so only the screen can say which test it is; a third test never stops.

**4. Rough edges (not scored, except the first)**
- Y and Z, rows, first stop only: pdb points at `test_rows.py(11)` `-> for row in (1, 2, 3, 4, 5):`, not at the `breakpoint()` on line 13. Later stops are right, and W and X are right each time. I counted this in the 4s for rows.
- Y and Z: the order of the tests changes between runs (evening first in some).
- Blinding: W and A print a pytest header, and Y, Z and B to E print `purba`. My `w` command also printed virtualenv paths: `venv-pytest` (W), `venv-oxitest` (X), `venv` (Y), `venv-rated` (Z). I saw those before I wrote the scores and did not use them, but I was not fully blind.
- X: I judge the missing `(Pdb)` from the script's end-of-run screen. It may flash briefly in a live terminal; I could not check that.
- I ran A once and B to F three times each; the repeats matched, apart from timings and spinner frames.
