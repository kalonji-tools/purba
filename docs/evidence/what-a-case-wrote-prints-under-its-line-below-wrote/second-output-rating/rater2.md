All 20 screens were run (four letters × five test files) and scored. Criterion 8 was scored before I opened NAMES.md. The guesses were written before I opened MEANING.md.

**1. Scores**

Criterion 8, what the line tells:

| | cart | reader | sync | handle | stock (my own) |
|---|---|---|---|---|---|
| W | 4 | 4 | 4 | 3 | 4 |
| X | 5 | 5 | 5 | 4 | 5 |
| Y | 3 | 3 | 2 | 2 | 2 |
| Z | 4 | 3 | 4 | 3 | 4 |

Criterion 9, what the key tells:

| name | score |
|---|---|
| `success-output` | 3 |
| `passed-output` | 4 |
| `show-output` | 2 |

**2. Each letter**

**W**
- Strong: the values have names, `expected  32.4` / `reading   2.4`. The program's output sits under its own test, below `wrote:`.
- Strong: stdout and stderr stay in the order written. In stock, `shelf B: cannot read '1O', counted as 0` stands between A and C.
- Weak: a failed assert has no line number, and the call is not shown (`total([10, 20], 8)`, `limit=10`). In reader it says `raised in read() at shop/reader.py:10`, but not what the row held.
- Weak in handle: the traceback is under the right test, but the end says `2 cases: 2 passed`. Nothing counts or flags the problem. `wrote:` also presents the ignored exception as ordinary program text.
- Not needed: almost nothing. Needed and missing: file:line of the assert, the call, a mark in the last lines for handle.

**X**
- Strong: it shows the test body with the call, the line (`test_cart.py:12: AssertionError`) and the values. In reader, `row = {'id': '8', 'amount': '2.50'}` is the cause itself.
- Strong in handle: `test_handle.py::test_sends_a_word` is named, and the end says `2 passed, 1 warning`.
- Weak: `assert 2.4 == 32.4` does not say which value was expected; you read that from the source line. Stdout and stderr are in two blocks, so in stock shelf B comes after C.
- Not needed: the platform and plugin header. In handle, also the `site-packages/_pytest/unraisableexception.py:63` path, the tracemalloc advice and two docs links.
- Needed and missing: in handle, the test line that dropped the connection, and what that test printed (`send to db-1 'hello'`).

**Y**
- Strong: file and line for each failure (`test_cart.py:12`), `left: 2.4` / `right: 32.4`. Reader has a trace with both the test line and `shop/reader.py:10`.
- Weak: program output has no owner. In cart, `rate 8` appears twice in one pile at the bottom. In sync, 45 lines follow the summary and end with the passing test's `"sent": 0`.
- Weak: logging and stderr lines come out above everything. Reader opens with `row 7 has no amount, using cents`, which is from the passing test and misleads. Stock opens with `shelf D` (passing), then `shelf B` (the clue), far from A and C.
- Weak in handle: `Exception ignored in` is printed above the dots with no test named, then `2 passed`.
- Not needed: `tip   2 assertions without messages`, long absolute paths, output of passing tests. Needed and missing: which test wrote what.

**Z**
- The same as W on every screen, without the `wrote:` line and with output two spaces further left. The strong points and the missing line number and call are the same.
- Weak: no line says where the runner stops and the program starts. In reader, `reading row 8...` sits directly under `raised in read() at shop/reader.py:10` at the same indent. `reading` is also the runner's own word for the value, so it looks like the runner speaking.
- In cart, sync and stock this did no harm: `adding 10` and `[00] host-0: connect` are plainly program text. The screen is one line shorter per failing test.
- In handle, the traceback stands without a label under a line that says `passed`, and the end says `2 cases: 2 passed`.

**3. The names (my guess, then right or wrong)**
- `success-output`: I guessed "also print what the passing tests wrote", which is right. But the screen says `passed`, never "success", and "success" could mean the whole run or a success message.
- `passed-output`: same guess, right and quicker, because it is the word on the case line (`test_empty_cart passed`). Small flaws: it could read as "output handed on", and no word says "also".
- `show-output`: I guessed "show what all tests write; without it, nothing, not even for failing tests", perhaps live. That is wrong. It does not say whose output, and `show-output = false` reads as "never show output", while failing tests' output still appears.

**4. My seeded failure**
`shop/stock.py` adds up box counts, swallows a `ValueError`, counts the shelf as 0 and says so only on stderr. The test passes `"1O"` (letter O) for shelf B and gets 19, not 29. A passing test beside it writes a similar stderr line for shelf D.

**5. Rough edges (not scored)**
- I made one extra probe, `test_scale.py`, on purpose: the program prints `expected 500`, `reading   480` and `raised in weigh() at the depot`. In Z you then see two expected/reading pairs one after the other, with only the indent apart. W's `wrote:` and X's `Captured stdout call` keep them apart. In Y they are at the bottom, outside the failure box.
- `reading` as the word for the actual value (W, Z) made me stop once; I first took it as a verb.
- W and Z give exit 4 for a raised test and 1 for a failed one; the screen does not explain it.
- W and Z offer `rerun 1 failed: purba @.purba/failed.q`. I did not try it.
- Y's `reading row 7... reading row 8... [exit 1]` runs on because the program prints no newline.
- The W and Z screens print the name `purba`, and X prints `pytest-9.2.0`, so the letters are not blind.

**Not checked:** I ran everything through a pipe, not a real terminal. Colours, and where Y places the output, could differ there.

**Files:** `/tmp/claude-1810-rate/blind2/rater2/_review/scores.txt` and `/tmp/claude-1810-rate/blind2/rater2/_review/guesses.txt`. My added tests (`test_stock.py`, `test_scale.py`, and their `shop/` files) are still in each of the four copies.
