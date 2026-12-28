All five test files ran under all four letters. Scores and guesses are in `/tmp/claude-1810-rate/blind2/rater3/_review/scores.txt` and `guesses.txt`.

## 1. Scores

**Criterion 8, what the line tells**

| | test_cart | test_reader | test_sync | test_handle | test_stock (my own) |
|---|---|---|---|---|---|
| W | 3 | 4 | 2 | 2 | 2 |
| X | 5 | 5 | 5 | 4 | 5 |
| Y | 4 | 3 | 4 | 3 | 4 |
| Z | 4 | 4 | 4 | 3 | 4 |

**Criterion 9, what the key tells**

| name | score |
|---|---|
| `--passed-output` / `PURBA_PASSED_OUTPUT` / `passed-output` | 4 |
| `--show-output` / `PURBA_SHOW_OUTPUT` / `show-output` | 2 |
| `--success-output` / `PURBA_SUCCESS_OUTPUT` / `success-output` | 3 |

## 2. Each letter

**W**
- Strong: it gives the exact place and both values (`test_cart.py:12`, `- left:  2.4`, `+ right: 32.4`). In reader, its trace shows the call with the row: `got = read({"id": "8", "amount": "2.50"})`.
- Weak: what the tests print belongs to no test. Stdout comes after the summary. In cart that is `rate 8 / adding 10 / adding 20 / rate 8 / shipping is free from 50`, from three tests. In sync, over 40 lines from three tests run together below the failures.
- Weak: log lines come before the dots. In stock, `line 1 dropped` (a passing test) stands beside `line 2 dropped` (the cause), and neither names a test.
- Weak: in handle, `the connection to db-1 was never closed` names no test, and the summary says `2 passed`.
- Not needed: `tip   2 assertions without messages`, and full absolute paths. Missing: which test wrote what.

**X**
- Strong: it shows the test's source with the inputs (`limit=10)`, `"ink,1 200"`), the line number, and the local value `row = {'id': '8', 'amount': '2.50'}`.
- Strong: output stands under its own failing test, split into `Captured stdout call` and `Captured log call`. The log line has its origin: `WARNING  stock:stock.py:13 line 2 dropped`.
- Strong: handle is the only screen where the summary shows a problem: `2 passed, 1 warning`. It also names `test_handle.py::test_sends_a_word`.
- Weak: noise. Handle has `unraisableexception.py:63`, a tracemalloc hint and two links. Stock has `<built-in method values of dict object at 0x…>`. Each run has a platform header.
- Weak: `assert 2.4 == 32.4` does not say which value is expected. Splitting the streams loses the order between log and print.

**Y**
- Strong: short, with one line per test. `expected  32.4` / `reading   2.4` says which value is which. Output stands under the test that wrote it, and log and print stay together.
- Strong: in stock, `line 2 dropped: … '1 200'` is directly under the failed test.
- Weak: the output has no label, only less indent than the values. In reader, `reading row 8...` looks like the runner's own `reading` label from the other screens. In stock, `line 2 dropped` can be taken for a message of the runner.
- Weak: a failed assert gives no line number and no call, so `limit=10` and the row are not on the screen. In reader, only `shop/reader.py:10` is given, not the test line.
- Weak: in handle, the traceback is under `test_sends_a_word passed`, which names the test. But the last line is `2 cases: 2 passed`, with no sign of trouble.
- Not needed: nothing much. The rerun line is useful.

**Z**
- Its screens are Y's plus a `wrote:` line above the output, with the output one step deeper.
- Strong: `wrote:` separates the program's words from the runner's. It helps most in reader (`wrote:` / `reading row 8...`), which is my only score difference from Y, and it helps a little in stock.
- Weak: the same gaps as Y: no line number for a failed assert, no call, no row.
- Weak: in handle, `wrote:` puts `RuntimeError: the connection to db-1 was never closed` in the same block as `send to db-1 'hello'`. An error then reads as ordinary output that the test wrote. The summary again says only `2 cases: 2 passed`.
- Cost: one extra line per block. In a long block (sync) it adds little.

## 3. Each name

- **passed-output**: I guessed "also print what the passed tests wrote", which is right. It uses the word on the screen (`test_empty_cart passed`). It does not say "also", has no verb for `= true`, and "passed" can briefly read as "handed over".
- **show-output**: I guessed "print the output of the tests, probably all of them, maybe live", which is half right. It reads well as a switch, but nothing says "passing tests". A failed test already shows its output, so the name does not say what changes.
- **success-output**: I guessed "print the output of tests that succeed", which is right. But "success" is on no screen (they say `passed`). It can mean a whole run that succeeds, and I half expected it to take a value.

## 4. My seeded failure

`shop/stock.py` loads `name,count` lines. It drops a line it cannot parse, with only a log warning, and then prints how many it loaded.
`test_counts_all_the_stock` gets 8, not 1208, because `"ink,1 200"` was dropped. A passing test in the same file logs a similar `line 1 dropped`.

## 5. Rough edges (not scored)

- The review is not fully blind. X's header says `pytest-9.2.0`, and Y and Z print `rerun 1 failed: purba @.purba/failed.q`. My session also held the project's memory notes about purba. They did not say which letter or name anyone prefers.
- In W's reader run, the output has no final newline, so the next text joins it: `reading row 8... [exit 1]`.
- Y and Z exit with 4 for `raised` and 1 for `failed`. The screen does not explain the difference.
- In handle, all four exit with 0.
- Y and Z write a `.purba` folder into the test folder.

**Not checked:** I did not run the dial itself; criterion 9 rests on the names and MEANING.md only. I ran each screen once, through a pipe, so I did not see colour or terminal-width effects.

