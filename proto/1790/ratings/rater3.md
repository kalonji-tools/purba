**1. Scores, criterion 8**

| | orders (CHANGED) | site (CHANGED) | feed (CHANGED) | ledger (RAISED) | till (RAISED) | mine (CHANGED) | mine (RAISED) |
|---|---|---|---|---|---|---|---|
| U | 5 | 4 | 3 | 4 | 4 | 4 | 3 |
| V | 3 | 2 | 1 | 4 | 3 | 2 | 2 |
| W | 1 | 1 | 2 | 1 | 2 | 1 | 2 |
| X | 1 | 1 | 2 | 1 | 2 | 1 | 2 |
| Y | 4 | 4 | 2 | 3 | 3 | 4 | 2 |

W and X print nothing about any cause. I gave 1 where "1 passed" hides a defect, and 2 where a pass is a fair result.

**2. Each letter**

**U**
- CHANGED, strong: `before [('tea',), ('milk',)]` / `after [('milk',)]` shows what changed. "change it in the act, and assert the result" is a complete instruction; it worked on orders, site and mine.
- CHANGED, weak: "changed while purba read assert" does not say who did it. That is honest on feed and vague elsewhere. On feed the advice is wrong, and `1` / `47` has no name.
- RAISED, strong: the class comes first, the time has its own row, then `stocks.py:72`.
- RAISED, weak: no advice. On mine, "after purba read assert journal.last" points at an innocent assert.

**V**
- CHANGED, strong: it names the assert as the cause, which is right on orders, site and mine.
- CHANGED, weak: no rows, so site and mine never say what changed. "a check reads what the act made, and changes nothing" is a rule, not a step. On feed, "reading assert feed.title() … changed the stock" is false, and nothing on the screen lets me doubt it.
- RAISED, strong: time first fits ledger, where the assert is the cause.
- RAISED, weak: on till and mine the same order puts an innocent assert first.

**W**
- CHANGED: only "1 passed". Orders, site, ledger and mine each hide an assert that changes the value.
- RAISED: this copy has no `fingerprint`, so "passed" is fair on till and mine. The platform, rootdir and configfile lines did not help.

**X**
- As W, for both kinds. "tip 1 assertions without messages" is about something else.

**Y**
- CHANGED, strong: firm blame ("assert … changed the stock OrdersDb"), plus the same rows as U.
- CHANGED, weak: "make that change in the act" does not say to assert the result. Read literally, I could add a second `next()` to the act and keep the assert. "as purba read it" can mean the assert or the stock. On feed the blame is false, though 1 → 48 made me doubt it.
- RAISED, strong: the class comes first, and `stocks.py:61` is right.
- RAISED, weak: the time runs on behind the error's own text: "I/O operation on closed file. after purba read assert…".

**Missing from U, V and Y**
- Whether the assert itself held. I tried a false assert that also changes the stock (`orders.next() == "milk"`). All three reported only the change.
- That the code under test may be at fault: `page()` and `best()` are reads that write.
- On RAISED, whether an earlier `fingerprint` call had worked, and any next step.

**Not needed:** "--random-seed … repeats any random values"; these tests have none.

**3. Where U, V and Y are almost the same**

- **orders:** U and Y rows show "tea" gone; V made me guess from the name `next()`. Moving `next()` to the act and asserting the result passes in all three. Only U says both halves.
- **site:** the only difference in the rows is `'views': {'about': 0}` → `1`, at the end of a long row. V would have cost me a trip into `shop/site.py`.
- **feed:** the publisher process makes the change; `title()` writes nothing. Only U's "changed while" is true.
  - All three pieces of advice mislead. With `title()` in the act and the assert still inside `with publisher`, the test is flaky: it tripped in 6 of 85 runs in U, 6 of 60 in V and 1 of 60 in Y. I take that spread as chance.
  - When it trips, V and Y say that `assert title == "Tea News"`, a comparison of two strings, changed the stock.
  - The working change is to assert after the `with` block. No line hints at it.
- **ledger:** the facts are the same, only the order differs. U was quickest to scan. V reads most like cause and effect. Y needed a second read.
  - It needs two changes. `archive()` in the act alone still raises, now "before". A safe `fingerprint` alone gives the CHANGED line. Both together pass.
- **till:** the cause is `close()` in the act, which drops `coins`. "before" and `stocks.py:72` are right in all three. V puts the innocent `till.state()` first. Fixing `fingerprint` passes in all three.
- **mine:** U and Y rows show the new order at once; V does not. On RAISED, all three say "after … assert journal.last". V's order misleads most.

**4. My two tests**

- **CHANGED:** `assert scores.count() == 2`, then `assert scores.best() == "bo"`; `best()` sorts the list in place.
- **RAISED:** `assert journal.last == "sold tea"`; `fingerprint` closes the journal's file itself, so its second call raises. The assert is innocent.
- **U and Y** named the second assert and showed `[(3, 'ann'), (9, 'bo')]` → `[(9, 'bo'), (3, 'ann')]`. **V** named the assert only. **U, V and Y** all gave `ValueError: I/O operation on closed file.` and the right line, `stocks.py:99`.
- **W and X:** "2 passed".
- `best()` in the act passes. `journal.last` in the act still raises; only a repaired `fingerprint` passes.

**5. Rough edges**

- Lines break in the middle of words at 120 columns: "L / edgerFile", "wh / ile", "[Errno / 2]".
- The CHANGED line has a code, `[stock-changed-in-reading]`; the RAISED line has none.
- `purba --help` in U answers "--help names no test", exit 3, so I found no way to look the code up.
- My first `ScoresList` had no `discard`. U, V and Y said "lacks discard of Samples: add def discard(self, value, /)", a better next step than any RAISED line gives.
- The rerun command, tried in U, works and repeats the same screen.

**Not checked:** I tried the fixes in U, V and Y only, not in W or X. My extra test files (`test_fix_*.py`, `test_probe_false.py`) are still in those three folders.

Notes and scores: /tmp/claude-rate-five/rater3/_review/reads.txt, /tmp/claude-rate-five/rater3/_review/scores.txt; screens in /tmp/claude-rate-five/rater3/_review/screens/.
