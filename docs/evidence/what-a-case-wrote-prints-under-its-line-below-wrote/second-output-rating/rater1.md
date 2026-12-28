All 20 screens ran: 5 test files × 4 letters. Scores are in `/tmp/claude-1810-rate/blind2/rater1/_review/scores.txt`, guesses in `_review/guesses.txt` (written before I opened MEANING.md).

**1. Scores**

Criterion 8, what the line tells (test_prices.py is my seeded file):

| | cart | reader | sync | handle | prices |
|---|---|---|---|---|---|
| W | 4 | 5 | 4 | 4 | 5 |
| X | 3 | 3 | 4 | 3 | 3 |
| Y | 3 | 4 | 2 | 2 | 2 |
| Z | 4 | 4 | 4 | 3 | 4 |

Criterion 9, what the key tells:

| name | score |
|---|---|
| success-output | 3 |
| passed-output | 4 |
| show-output | 2 |

**2. Per letter**

**W**
- Strong: it shows the data at the fault. Reader: `row = {'id': '8', 'amount': '2.50'}` beside `return int(row["cents"])`. Prices: `where 2 = len({'apple': 120, 'plum': 45})`.
- Strong: output sits under its own test, labelled `Captured stdout call` / `Captured stderr call`. Handle is the only screen that counts the fault: `2 passed, 1 warning`, with the test named.
- Weak: `assert 2.4 == 32.4` does not say which side is expected. Splitting stdout from stderr loses the order of the lines.
- Not needed: the platform/rootdir header, `_pytest/unraisableexception.py:63`, `Enable tracemalloc...`, two docs links.
- Needed, not printed: `send to db-1 'hello'` in handle.

**X**
- Strong: `expected  32.4 / reading   2.4` names the sides. Only the failing test's output prints, under that test and in the order written: `line 2 is melon`, then `skipped line 2: ...`.
- Weak: nothing marks where the runner stops and the code starts. In cart, `rate 8` follows `reading   2.4` like another field. In reader, the code's `reading row 8... ` uses the runner's own word "reading". Sync suffers least, because `[00] host-0: connect` cannot be taken for the runner's text.
- Weak: handle ends `2 cases: 2 passed`; the RuntimeError is not counted.
- Needed, not printed: the line number of a failed assert (none in cart, sync or prices), and in reader the source line and the calling test line.
- Not needed: little; `Traceback` and the function address in handle.

**Y**
- Strong: it gives file and line for each failure (`test_cart.py:12`). Reader has the source line plus a trace to `test_reader.py:11`.
- Weak: output is not tied to a test. Sync prints 44 lines after the summary, three tests joined with no border. Cart starts with `rate 8`, which belongs to a passing test.
- Weak: stderr and logging land above the results. In reader, `row 7 has no amount, using cents` is from the passing test and points at the wrong row. In prices, `skipped line 1` and `skipped line 2` are at the top with no test named.
- Weak: handle prints the RuntimeError before the dots, names no test, and ends `2 passed`.
- Not needed: `tip   2 assertions without messages`, the long absolute paths, the frame lines, passing tests' output.

**Z**
- Its text matches X's, except for a `wrote:` line and a deeper indent for the output.
- Strong: `wrote:` settles whose words they are. This helps most in reader (`reading row 8... `), cart (`rate 8`) and prices (`line 1 is apple`), and little in sync.
- Weak: in handle, `wrote:` also covers `Exception ignored in: <function Connection.__del__ ...>`. That is Python's error report, so a real fault looks like plain output. The end line is again `2 cases: 2 passed`.
- Needed, not printed: same as X (assert line number, source line, calling line).

**3. Names**
- **success-output**: I guessed "also print what a passed test wrote". Right, but "success" fits a run as well as a test, and the screen never uses that word.
- **passed-output**: I guessed the same, with less doubt. It uses the screen's own word (`test_empty_cart passed`). It does not say "also", and it could be read as a switch for the `passed` lines.
- **show-output**: I guessed "print output for all tests, maybe live; without it none shows". Wrong on the default, because a failed test's output always prints. The name gives no hint that passing tests are the point.

**4. My seeded failure**
`shop/prices.py` `load()` catches a ValueError and writes only `skipped line 2: invalid literal for int() with base 10: '3O0'` to stderr, while stdout prints one line per row.
The test expects 3 prices and gets 2. A passing test writes a similar `skipped line 1` message as a decoy.

**5. Rough edges (not scored)**
- The blind leaks. W prints `pytest-9.2.0`, X and Z print `rerun 1 failed: purba @.purba/failed.q`, and Y leaves a `.oxitest_cache` folder. My session context also carried notes on the purba project, so I knew X and Z were versions of it. X and Z differ only by the label, so what is being compared is visible.
- X and Z exit 4 when a test raises and 1 when it fails; the screen does not explain this.
- X and Z print a passing test's output in handle but not in cart (`shipping is free from 50`), and do not say why.
- In Y's reader run, the output has no final newline and runs into the shell's next line.
- The runner prints `[exit N]` itself, on every letter.

Not checked: the output dial itself (I only read about it), colour or terminal rendering (I ran through a pipe), and the rerun commands.
