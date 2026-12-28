All runs are done. Scores are in /tmp/claude-rate-1896/rater1/_review/scores.txt.

**1. Scores, criterion 8**

| | basket | rows | mine |
|---|---|---|---|
| W | 2 | 2 | 2 |
| X | 3 | 4 | 3 |
| Y | 4 | 4 | 4 |
| Z | 2 | 3 | 2 |

| | sync |
|---|---|
| A | 4 |
| B | 2 |
| C | 5 |
| D | 2 |
| E | 3 |
| F | 5 |

No runner W to Z got a 5: none says what the tester can do at the prompt (such as `c` or `q`).

**2. Per letter**

**W**
- Strong: the test name and progress stand beside every stop (`0/2 ⣷ test_member`). The test's own print is shown (`10 percent off 200`).
- Weak: the `(Pdb)` prompt is gone. The spinner line overwrites it and keeps turning, so the last line reads as "test_member is still running", not "waiting for you".
- Not needed: spinner lines left between my input and the answer (`p left` / `900` / `0/2 ⣷ test_member`). Needed: a visible prompt or the word "debugger".

**X**
- Strong: `test_basket.py::test_member in the debugger` says what happens and to which test. The prompt and the test's prints are visible.
- Weak: the name appears only at a test's first stop. In basket, the second stop shows `10 percent off 200` and `basket.py(4)discount()`, so I infer the test from a line above. In mine, the name was over 40 lines above the third stop.
- In rows this hardly matters, because pdb's own line says `test_weight()`.
- Two readings: a stop with no name could be the same test or the next one. Only the missing `passed` line tells.

**Y**
- Strong: the name line returns at every later stop, directly above the pdb location. In mine, `test_mine.py::test_refund in the debugger` stood right above `ledger.py(10)settle()`, which two tests reach.
- This helps because the order of tests changed between two runs of the same file under X (payout first, then refund first).
- Weak: the order differs. At the first stop the name stands above the test's prints (13 lines above the location in mine); later it stands below them. `10 percent off 200` / `test_member in the debugger` can be read as if the print came from before that test's part.
- Not needed: the repeat in rows, where pdb already names `test_weight()`. Needed: which stop this is (second, third).

**Z**
- Strong: `PDB set_trace` and `(Pdb)` make the wait plain. `PDB continue` marks the end of each stop.
- Weak: no test name, only `test_basket.py`. In basket and mine I had to count dots. Rows is better only because pdb prints `test_weight()`.
- Needed: the test's prints. `weighing row 2` and `settling 700, fee 25` are held back, and shown only after the run, for the failed test.
- Not needed: wide `>>>` rulers and `(IO-capturing turned off)`. The latter can be read as "you will now see the output", but earlier output stays hidden.

**A**
- Strong: after the first Ctrl-C, `a second interrupt exits at once` gives the next action. Then `test_push interrupted`, with `rolling back, waiting for the lock on orders...`, which explains the hang.
- It also reports the other tests (`test_pull failed`, `test_ping_again passed`).
- Weak: no closing count, so I can't tell from the screen whether every test was reported.

**B**
- Strong: the spinner names the hanging test (`1/4 test_push`), and its prints appear live.
- Weak: nothing acknowledges either Ctrl-C. The second one ended only test_push, and the run went on: `2/4 test_pull`. My probe confirmed that pull and ping_again started only after the second Ctrl-C.
- Two readings: `ERROR test_push — KeyboardInterrupt:` ends in an empty message, and can be read as a fault in the test, not my key press. Not needed: `tip 2 assertions without messages`.

**C**
- Everything in A, plus `4 cases: 2 passed, 1 failed, 1 interrupted`, which accounts for all four tests.
- Needed: the source line where it hung, and a rerun line. The normal end of a run under X and Y has one (`rerun 1 failed: ...`).

**D**
- Strong: the only one that gives the place, `shop/sync.py:10: KeyboardInterrupt`, and it names an option (`--full-trace`).
- Weak: never names test_push. The first Ctrl-C shows only `^C`. The prints that explain the hang are lost.
- Two readings: `1 passed in 2.32s` can be read as a good, complete run. Three of the four collected tests are not mentioned.

**E**
- Strong: the same interrupt line, `test_push interrupted` and prints as A.
- Weak: silent about test_pull and test_ping_again, with no count. The tester can't see that two tests never ran.

**F**
- Everything in E, plus `4 cases: 1 passed, 1 interrupted, 2 unreached`. My probe confirmed that those two tests never started.
- "unreached" is clear beside the count, though the two tests are not named. Needed: the hang's source line and a rerun line.

**3. My own test**
`test_mine.py` with `shop/ledger.py`: test_refund stops three times and test_payout twice, at the same line in `settle()`, with 13 printed lines before each stop.
test_audit runs between them without a stop. So only the runner can say which test waits.

**4. Rough edges (not scored)**
- X and Y, rows, first stop: pdb shows line 11, `for row in (1, 2, 3, 4, 5):`, but later stops show line 13, `breakpoint()`. It looks like a different stop.
- X and Y, rows: `test_label passed` appears only after the debugger session of the later test.
- X and Y order tests differently from run to run, so a scripted list of pdb commands can reach the wrong test.

**Limits**
- I judged W's missing prompt from the final screen. I did not watch whether it flashes briefly before the spinner covers it.
- I did not try `q` at the prompt.
- To check F's count I added a temporary probe test to A to F, and removed it afterwards.
- `test_mine.py` and `shop/ledger.py` are still in W to Z.
