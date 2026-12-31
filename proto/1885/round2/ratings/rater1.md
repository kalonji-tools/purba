criterion 9

| | post | reader | album | journal | report | mine |
|---|---|---|---|---|---|---|
| U | 2 | 2 | 2 | 2 | 3 | 2 |
| V | 5 | 5 | 5 | 5 | 5 | 5 |
| W | 5 | 5 | 5 | 5 | 5 | 5 |
| X | 3 | 3 | 3 | 2 | 3 | 3 |
| Y | 5 | 5 | 5 | 5 | 5 | 5 |

criterion 8

| | post | reader | album | journal | report | mine |
|---|---|---|---|---|---|---|
| U | 2 | 2 | 2 | 2 | 2 | 2 |
| V | 4 | 3 | 4 | 3 | 3 | 4 |
| W | 5 | 4 | 4 | 4 | 4 | 5 |
| X | 3 | 4 | 3 | 2 | 2 | 3 |
| Y | 4 | 3 | 4 | 4 | 2 | 4 |

**2. Per letter**

**U**
- Strong: Python's own block appears whole, with path and message.
- Weak: it ends "2 passed", [exit 0]. The block sits among progress rows, next to the test's own "send to db-1: Hello". On journal it falls under the summary and names no test.
- Report ends "1 passed · 1 warning" for 2 collected tests: a hint, but "(--warnings to expand)" does not say of what.
- Not needed: "2 assertions without messages". Missing: the test's line, a verdict, whose fault.

**V**
- Strong: "1 blocked; 1 project error", [exit 4]. It gives the test, its line and the code's line.
- Weak: "line 6 gave ValueError" blames a line, not a function. "Python ignored it in rows" reads as English, not as a function name. "the end of its process gave LookupError" is odd.
- Report: "ignored it in test_writes_the_report" points at the test. The file name is only in the block.

**W**
- Strong: the culprit is the subject: "Connection.__del__ raised RuntimeError … (shop/post.py:18) at line 5 of the test". Both line numbers are clear.
- Report: "came at line 5 of the test, while finalizing file <… name='/dev/full' …>" names the file and blames nobody falsely.
- Weak: that line takes three rows, and the block's first row repeats it. It does not say that nobody closed the file, nor name `shop/report.py`.

**X**
- Strong: it names the test (except on journal). Only X shows why the reader failed: "yield line.strip() / GeneratorExit". Carets mark the spot on album and mine.
- Weak: "2 passed, 1 warning", [exit 0]. Journal says plain "2 passed", with the block after it and no test named.
- Not needed: the runner's own path first, ": None", and "warnings.warn(…)". On report it shows the OSError twice, with "another exception occurred". Missing: the test's line, except on report.

**Y**
- Strong: as W on most files, and shorter.
- Weak: "(shop/post.py:18) at line 5" can be read as line 5 of post.py, which is `Connection.__init__`. On reader, line 6 of reader.py is `def rows`, so the misreading fits.
- Report: "test_writes_the_report raised OSError" is false. The test raised nothing.

**Names with two readings (V, W, Y)**
- [ignored-exception]: "somebody swallowed it with except", or "Python ignored it". The sentence settles it.
- "blocked": "never ran", or "result withheld". The screen does not settle it. I made the assert wrong as well (W and Y, my test): the screen was the same, and nothing said the assert was not judged.
- "project error": my project, or the runner's set-up.

**3. Almost the same line: V, W, Y**

The last lines, exit codes and blocks are alike. Only the sentence differs.
- **post:** V names `__del__` last, W and Y first. W's "of the test" removed the doubt that Y leaves.
- **reader:** "rows raised" (W, Y) is clearer than "in rows" (V). Y's bare "line 6" costs most here.
- **album:** the difference is small. All three name `forget`, 'cat.png' and album.py:21. None says that two pictures share a name.
- **journal:** W and Y are word for word the same: "Journal.save raised … as its process ended". V needed a second read.
- **report:** the largest difference. W led me to a file left open. V sent me towards the test, and Y did so more strongly. I followed Y and caught OSError in the test: the same line came back, "at line 6".
- **mine:** as post.

U and X print almost the same block on journal. The difference told me nothing.

**Changes tried**

| File | Change | Result |
|---|---|---|
| post | close the connection | gone |
| reader | `header()` closes the generator | the test now raises the ValueError |
| reader | `header()` takes the first line directly | gone |
| album | `pop(name, None)` | gone |
| journal | `save()` returns when it has no file | gone |
| report | `with open` in `write_report` | the test now raises the OSError: the text had never been written |
| mine | subtract the numbers | gone |

**4. My own test**

`in_order([3, 7])` sorts through the C library's `qsort`. Its comparison callback raises AttributeError, which ctypes makes Python ignore; the test only checks that both prices are kept, so it passes otherwise.
- U: raw block, "1 passed", [exit 0].
- V: "line 5 gave AttributeError … ignored it in by_price", 1 blocked, [exit 4].
- W: "by_price raised AttributeError … (shop/shelf.py:10) at line 5 of the test", 1 blocked, [exit 4].
- X: warning with carets under `left[0].price`, "1 passed, 1 warning", [exit 0].
- Y: as W without "of the test", 1 blocked, [exit 4].

**5. Rough edges**
- V, W and Y break lines mid-word at column 120: "conne/ction", "shop/a/lbum.py:21". The second breaks a path.
- The rerun command works only after a run with the same seed in the same folder. Otherwise it gives exit 3, with a clear message.
- On report, with an ordinary path, W printed [unexpected-warning] "unclosed file". That names the real cause, which the [ignored-exception] line never does.
- My first test asserted the exact order and failed under U and X, because the callback's result was unpredictable. I changed the assert. V, W and Y had shown only "blocked", so they hid that failure.
- U's `--warnings`: I added it after the file name and the screen did not change. The script may not pass it on.
- **Blinding:** the rerun line prints the name of the runner behind V, W and Y, and X prints its own banner. My context also held notes on a project of that name. I did not use them, but I was not fully blind.

Skipped: I tried each change under one letter only, not all five. Notes and scores are in `/tmp/claude-rate-1885b/rater1/_review/reads.txt` and `/tmp/claude-rate-1885b/rater1/_review/scores.txt`.
