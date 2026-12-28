**1. Scores, criterion 8**

| | price | order | stock | mine |
|---|---|---|---|---|
| U | 1 | 2 | 2 | 3 |
| V | 4 | 4 | 4 | 4 |
| W | 5 | 5 | 4 | 5 |
| X | 2 | 3 | 3 | 2 |
| Y | 1 | 3 | 3 | 2 |
| Z | 4 | 4 | 3 | 3 |

| | sync |
|---|---|
| A | 4 |
| B | 3 |
| C | 2 |
| D | 2 |
| E | 5 |

**2. Evidence per letter**

**U**
- Strong: it shows a count and a test name (`3/4 ⣯ test_pay`). In `mine` that name is the only thing that tells the two stops apart.
- Weak: `(Pdb)` is never on the final screen. The progress line `0/2 ⢿ test_label` stands in its place, so nothing says "type here".
- Weak: the case (`low` / `high`) is missing until the final report. At the second stop in `order`, `3/4` hides that `test_refund` failed.
- Two readings: the turning spinner says "still working", but the run waits for me.

**V**
- Strong: full name with the case, `test_price.py::test_label::low has the terminal`. The test's own print stands under that name.
- Strong: the words fit a run where others go on without the terminal.
- Weak: it does not say why the test has the terminal. The word "debugger" is missing.
- Two readings: "this test may print now", or "this test waits for you". Only `(Pdb)` settles it.

**W**
- Strong: `test_price.py::test_label::low in the debugger` gives name, case and state in one plain line. In `mine` it names the test where the location line shows only `shop/mine.py(7)discount()`.
- Weak: in `stock`, nothing says that `test_audit` started earlier and is still open. Its `passed` line comes only after `c`.
- Small point: `counting 3 shelves` stands under "in the debugger", but it was printed before the stop.

**X**
- Strong: `PDB set_trace (IO-capturing turned off)` says clearly that the debugger opened.
- Weak: no case in `price`, and no test name in `mine`, where both stops look the same.
- Weak: it holds back the test's own print. `counting 3 shelves` and `10 percent off` are not on the screen at the prompt.
- Weak: `..F` shows that something failed, not what.
- Not needed: platform, rootdir, configfile, and the "capturing resumed" banner.

**Y**
- Strong: a clean `(Pdb)` prompt, and in `order` the location line names the test (`test_order.py(7)test_ship()`).
- Weak: no line of its own at the stop. In `price`, both stops show the same `test_price.py(8)test_label()`.
- Weak: the order can change. In one of four runs `high` stopped first, so I could not guess the case. I had to print a value.
- In `mine`, only the prints (`10 percent off`, `5 percent off`) tell the stops apart, and no test name stands with them.

**Z**
- Strong: the same full name with the case, `test_price.py::test_label::low stops`.
- Weak: "stops" stands where `passed` and `failed` stand on other lines, so it looks like a result.
- Two readings: "pauses here", or "has ended". In `stock` and `mine` the test's print follows "stops", which makes it odder.

**A**
- Strong: `test_push interrupted`, then its prints, ending in `waiting for the lock on orders...`. That names the test and why it hung.
- Strong: after the first Ctrl-C, `a second interrupt exits at once` tells me what I can do.
- Weak: that first message does not name the test it waits for. No word on `test_pull` and `test_ping_again`, and no totals.

**B**
- Strong: the prints are live. `rolling back, waiting for the lock on orders...` came right after the first Ctrl-C, next to `1/4 test_push`.
- Weak: it never says that it took the Ctrl-C, or what a second one does. The second one ended only that test, and the run went on to the others.
- Two readings: `ERROR test_push — KeyboardInterrupt:` can look like a fault of the test, not my key press.

**C**
- Strong: the same clear first message as A.
- Weak: `^Cpushing 3 rows` and the rollback line come with no test name, and `test_push` is never named.
- Two readings: the push seems to start after my second Ctrl-C.

**D**
- Strong: `shop/sync.py:10: KeyboardInterrupt` gives the exact line where it was stuck.
- Weak: it does not name the test, does not show its prints, and does not answer the first Ctrl-C. `1 passed` does not mention the three other tests.

**E**
- Strong: everything A has, plus `test_pull failed` and `test_ping_again passed`, so all four tests are accounted for.
- Weak: no totals and no rerun line. The interrupted test is no longer the last thing on the screen.
- Two readings: `test_pull failed` after `^C` could look like a result of the interrupt. Its `expected 3 / reading 2` clears that up.

**3. My own test**
`test_member_pays_less` and `test_staff_pays_half` both stop at one `breakpoint()` inside `shop/mine.py`, so the location line cannot name the test.
`test_restock` runs between them for 0.5 s, prints, and fails. `test_staff_pays_half` also fails.

**4. Rough edges (not scored)**
- No screen says what to type at `(Pdb)`; I counted this against none of them alone.
- V, Y and Z did not always stop in file order. I did not see this in W, but I ran it less often than Y.
- When the order flips, the first test's result is held back. After `c`, the next stop appears with no word on the test I just left.
- `q` differs. X ends the whole run (`Quitting debugger`). The others go on, and U shows a long trace into Python's own `bdb.py`.
- The test was not fully blind. The imports in `test_price.py`, a `.oxitest_cache` folder in U and B, and names printed on the screens (`purba`, `pytest`) show which family a runner belongs to. I did not open `runners/`.
- The script prints only the final screen, so I judged each wait from what stands above the prompt. I could not watch U's prompt get replaced live.

The scores are in `/tmp/claude-rate-1895/rater1/_review/scores.txt`. I ran `price` and `sync` at least twice for most letters, `order` and `stock` mostly once.
