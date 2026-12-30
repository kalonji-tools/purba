**1. Scores, criterion 8**

| | orders (CHANGED) | site (CHANGED) | feed (CHANGED) | ledger (RAISED) | till (RAISED) | mine (CHANGED) | mine (RAISED) |
|---|---|---|---|---|---|---|---|
| U | 4 | 4 | 2 | 4 | 3 | 4 | 4 |
| V | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| W | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| X | 5 | 4 | 3 | 3 | 4 | 4 | 3 |
| Y | 3 | 2 | 1 | 4 | 4 | 2 | 4 |

Y's 1 on feed is not silence. It does report a change, but blames the wrong party and shows no evidence.

**2. Each letter**

**U**
- CHANGED, strong: it names a culprit, gives an order ("make that change in the act") and shows before/after rows. On orders, site and mine, that move passed.
- CHANGED, weak: on feed the culprit is false. "assert feed.title() == "Tea News" changed the stock FeedFile", but the process that `publisher()` starts is the writer. Only the rows (1, then 46) made me doubt the line.
- Two readings: in "as purba read it", "it" can be the stock or the assert.
- RAISED, strong: "after purba read assert ledger.archive()…, LedgerFile.fingerprint raised" puts the real cause first.
- RAISED, weak: on till, the same order opens with the innocent assert.

**X**
- CHANGED, strong: "the stock FeedFile changed while purba read assert…" is true on every file, feed included. "change it in the act, and assert the result" gives both steps.
- CHANGED, weak: "while" blames nobody, even on orders, where the assert is guilty. On feed the advice is still wrong.
- RAISED, strong: who raised comes first. Till reads well.
- RAISED, weak: message and time run together: "…'data/ledger.txt' after purba read assert". On mine a full stop splits the sentence: "closed file. after purba read assert".

**Y**
- CHANGED, strong: "a check reads what the act made, and changes nothing" explains why it is an error.
- CHANGED, weak: no rows. On site I had to open `shop/site.py` to learn that a view count changed; on mine, that a list was sorted. It states a rule, not a step.
- RAISED, strong: one fact per row (what, "before/after purba read…", "raised in fingerprint() at stocks.py:61"). The easiest to read.
- RAISED, weak: no next step.

**V**: "1 passed" on every file, for both kinds. Nothing told me of a problem. I did not need the platform, rootdir and configfile rows.

**W**: "1 passed", for both kinds. The only hint, "tip 1 assertions without messages", is about something else.

**All of U, X and Y**
- Not needed: the two `--random-seed` lines. The rerun command works, but repeats the same screen.
- Missing: what "blocked" means for the result, the test's line number, and, on RAISED, that "before" points at the act and "after" at the assert.

**3. Near-identical lines (U, X, Y)**
- **orders:** all three led me to move `next()` to the act, which passed. X also said what becomes of the assert. Y's missing rows cost little, because `next()` explains itself.
- **site:** U and X show `'views': {'about': 0}` becoming 1, at the end of a long row. Y's missing rows cost a trip into the code.
- **feed:** "changed" (U, Y) against "changed while" (X) is the difference between false and true. No line names the way out. I moved `title()` to the act, kept the assert in the `publisher` block, and ran it 20 times per letter:

| | U | X | Y |
|---|---|---|---|
| one assert in the block, CHANGED again | 0 | 2 | 1 |
| three asserts in the block, CHANGED again | 6 | 10 | 6 |
| assert after the block, CHANGED again | 0 | 0 | 0 |

  I take the spread between letters as timing, not wording. So the advice can leave a flaky test.
- **ledger:** only the order and layout differ. All are right on when and who. None says that two changes are needed: `archive()` in the act alone still RAISED, a tolerant `fingerprint` alone became CHANGED, and both together passed.
- **till:** X and Y start with `TillFile.fingerprint`, which is what needs the fix. U starts with the assert. Moving `state()` to the act did not help; fixing `fingerprint` did.
- **mine:** U and X show `[9, 2, 5]` then `[2, 5, 9]`, which gives away the sort at once. Y does not.

**4. My two tests**
- **CHANGED:** `basket.count()` is harmless, then `basket.cheapest()` sorts the caller's list in place.
- **RAISED:** `receipt.text()` closes the file, so `fingerprint` (a `tell()`) raises ValueError.
- U, X and Y caught both, and named the second assert in the first test. V and W said "2 passed".
- U's and X's advice makes the basket test pass, but leaves the side effect in `cheapest()`. Using `min()` there also passed. No line suggests that the code under test may be at fault.
- For the receipt, moving `text()` to the act still RAISED. A `fingerprint` that reads by path passed.

**5. Rough edges**
- **A false assert is hidden.** With `assert orders.next() == "milk"`, U, X and Y print only the CHANGED line. V and W show 'tea' against 'milk'.
- Lines break mid-word at 120 columns ("ch/anged", "t/ill.state()").
- **This was not a blind review.** Screens and imports name the runners: U, X and Y say "purba", V "pytest", W "oxitest". My starting context also included notes that mark purba as the user's active project. I did not open `runners/` or any memory file.

**Left in the folder:** `test_mine.py`, `shop/mine.py` and additions to `stocks.py`/`conftest.py` in every copy; `test_fix_*.py` and `stocks_fix.py` in U, X and Y; `test_fix_wrong.py` in V and W. Notes, scores and screens are in `/tmp/claude-rate-five/rater2/_review/`.

**Not checked:** fixes in V and W (nothing to fix from their screens), and verbose modes, except W's `--tips`, which only lists the assert's line.
