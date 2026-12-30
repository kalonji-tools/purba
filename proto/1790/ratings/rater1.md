All five files and my own ran under all five letters. (C) = CHANGED, (R) = RAISED.

**1. Criterion 8**

| | orders (C) | site (C) | feed (C) | ledger (R) | till (R) | mine (C) | mine (R) |
|---|---|---|---|---|---|---|---|
| U | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| V | 3 | 3 | 2 | 3 | 4 | 3 | 2 |
| W | 5 | 5 | 2 | 4 | 4 | 5 | 3 |
| X | 4 | 4 | 3 | 4 | 3 | 4 | 3 |
| Y | 1 | 1 | 1 | 1 | 1 | 1 | 1 |

**2. Per letter**

**U**
- CHANGED: "1 passed", exit 0. Nothing about the lost row, the view count or the growing feed.
- RAISED: "1 passed". This copy has no `fingerprint`, so nothing can raise. It is also silent that `archive()` moved the file.
- Not needed: the platform and rootdir header.

**Y**
- CHANGED and RAISED: "1 passed", exit 0, as U.
- Not needed: "tip 1 assertions without messages". It is the only hint on the screen, and it is about something else.

**V**
- CHANGED, strong: "reading assert orders.next() == "tea" changed the stock OrdersDb" gives who and when.
- CHANGED, weak: no before/after rows, so I had to open the code to learn what changed. "a check reads what the act made, and changes nothing" is a rule, not a step.
- RAISED, strong: till reads as one plain sentence, with "stocks.py:72".
- RAISED, weak: the time is glued to the error text: "'data/ledger.txt' after purba read assert", "closed file. after purba read".

**W**
- CHANGED, strong: who, the rows, and "make that change in the act". On orders, site and mine that was enough to fix the test from the screen.
- CHANGED, weak: on feed the blame is false (section 3).
- CHANGED, two readings: in "as purba read it", "it" can be the assert or the stock.
- RAISED, strong: "after purba read assert …" or "before purba read assert …" has its own row, so on till I saw at once that the assert is innocent.
- RAISED, weak: no next step.

**X**
- CHANGED, strong: "changed while purba read" is true in every case. "change it in the act, and assert the result" is the fullest next step.
- CHANGED, weak: it never says who; I worked that out from the quoted call and the rows.
- CHANGED, two readings: in "change it", "it" can be the stock or the assert.
- RAISED, strong: on ledger, time first reads as cause, then effect, and led me soonest to `archive()`.
- RAISED, weak: on till the line starts with the innocent assert. No next step.

**Missing from V, W and X**
- Whether the assert was true. I tried false asserts in both kinds, and the lines had the same form as for true ones.
- That the code under test may be what needs the fix (`page()`, `cheapest()`).
- What "blocked" means for the result.

Not needed: the seed line; the rerun line already holds the seed.

**3. Lines that are almost the same**

- **orders, site, mine (C):** V and W name the assert as the doer; X names only the moment. W and X add the rows. Moving the call into the act passed in all three (orders, site, mine). The rows saved me opening the code. On site, one digit differs at the end of two long rows, unmarked.
- **feed (C):** the largest difference. The writer is the `publisher()` process; `title()` only sleeps and returns.
  - V and W say the assert changed the stock, which is false. V gives nothing to correct it with.
  - The rows (1, then 45 to 47) made me suspect the publisher, but nothing says what the numbers count (they are characters).
  - X's head is true, but its step leads to the same fix as W's: `title()` in the act, still inside the `with`. In W that was blocked again in 1 of 25 runs, so it is a race, not a cure. V and X passed it in one run each. The assert after the `with` block passed each time (6 runs).
- **ledger (R):** same facts in V, W and X; only the order and the row break differ.
  - The hint led me to move `archive()` to the act. That stayed blocked in all three, now "before purba read assert count == …".
  - Guarding only `fingerprint` turned it into a CHANGED line. Both together passed. No letter says that both are needed.
- **till (R):** V and W start with the class, which is where the fix was. X starts with the assert. None names the act (`close()`). Changing `fingerprint` passed in all three.
- **mine (R):** the same row in all three sends you to the wrong place (section 4).
- **U and Y:** no difference that matters here.

**4. My two tests**

- `test_the_cheapest_dish`: `menu.size() == 2`, then `menu.cheapest() == "tea"`, where `cheapest()` sorts the list in place.
- `test_the_last_note`: `diary.last() == "sold out"`, where `last()` closes the file, so `fingerprint` raises ValueError.

What they said:
- **U, Y:** "2 passed".
- **V:** the assert "changed the stock LunchMenu", without how. For the diary, "closed file. after purba read assert".
- **W:** the same blame, plus rows that show the two dishes swapped. For the diary, "after purba read assert …" on its own row.
- **X:** "the stock LunchMenu changed while purba read assert …", same rows. For the diary, time first.
- **V, W, X on the diary:** "raised in text() at shop/diary.py:12". That is true, but `text()` is a helper that both `fingerprint` and `last()` call, and it is innocent. The `fingerprint` line in the stock file is not shown, and the closer, `last()`, appears only in the quoted assert. Moving `last()` to the act stayed blocked. Correcting `shop/` passed both tests (tried in W).

**5. Rough edges**

- Lines break in mid-word at 120 columns: "wh|ile", "L|edgerFile", "t|ill.state()".
- CHANGED has a code, `[stock-changed-in-reading]`; RAISED has none. No screen says what the code is for.
- "stock", "act" and "purba read" are not explained on the screen.
- The printed rerun command works, but only for the latest run. With an older seed it stops with a clear message.
- The blinding is weak: the imports, the headers and the printed commands name the runners, and V, W and X are plainly versions of one runner. My session's preloaded project notes also mention that runner by name. I opened no notes or runner files, and scored from the screens and the code.

**Not checked:** the feed race was looped only in W. Beyond the asked `test_mine.py` files I left my trial files in place: `test_try_*.py` and `stocks_try.py` in V, W and X. My two fixtures were added to `conftest.py` in U and Y.

Files: /tmp/claude-rate-five/rater1/_review/reads.txt and /tmp/claude-rate-five/rater1/_review/scores.txt
