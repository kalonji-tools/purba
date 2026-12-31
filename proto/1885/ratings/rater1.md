**1. Scores**

criterion 9

| | post | reader | album | journal | mine |
|---|---|---|---|---|---|
| U | 3 | 3 | 3 | 2 | 3 |
| V | 5 | 5 | 5 | 5 | 5 |
| W | 2 | 2 | 2 | 2 | 2 |
| X | 5 | 5 | 5 | 5 | 5 |
| Y | 5 | 5 | 5 | 5 | 5 |

criterion 8

| | post | reader | album | journal | mine |
|---|---|---|---|---|---|
| U | 3 | 3 | 3 | 2 | 3 |
| V | 4 | 4 | 3 | 3 | 3 |
| W | 2 | 2 | 2 | 2 | 2 |
| X | 4 | 4 | 4 | 4 | 4 |
| Y | 4 | 4 | 4 | 3 | 4 |

**2. Each letter**

**U**
- Strong: names the test in "warnings summary" and has the fullest traceback. Only U showed `GeneratorExit` at reader.py:11, and `^^^^` under the look-up that failed (album, mine).
- Weak: "2 passed, 1 warning", exit 0. It never gives the test's line.
- Journal: Python's text comes after "2 passed", with no warning counted and no test named.
- Not needed: the `_pytest/unraisableexception.py:63` path, ": None", and `warnings.warn(...)`.

**V**
- Strong: "1 passed, 1 blocked; 1 project error", exit 4. It gives the test, the right test line, the function, the error and file:line. "where no code can catch it" says why the test did not simply fail.
- "fix that raise" pointed at the right line in album, journal and mine. In post it points at a guard that works; the fault is the missing close in `announce()`.
- "call that cleanup in the test" has nothing to refer to in album (`forget` is a local function) or mine (a comparison function).
- "where no code can catch it" is not strictly true: the function itself could.

**W**
- Strong: Python's traceback is there, under the test's progress row (except journal).
- Weak: nothing of its own about the fault. It ends "2 passed", exit 0, and its only request is "2 assertions without messages", which I did not need.
- Journal: the text comes after the summary and no test is named.

**X**
- Strong: the same facts as V, and "and Python ignored it" explains the name in [ ]. The sentence stayed true on all five files.
- Weak: no next step.

**Y**
- Strong: the test's line comes first ("line 5 gave RuntimeError"), so it cannot be taken for a line of shop/. It also says who ignored the error.
- Weak: no next step. It never says that the named function raised; the traceback does.
- "ignored it in rows" can read as "in the rows of data".
- "the end of its process gave LookupError" is odd English, and "its" stands far from the test's name.

**V, X and Y together**
- [ignored-exception] can be read two ways: Python ignored it, or my code swallowed it. X and Y settle this in the line; V only in the "wrote:" rows.
- "blocked" is not explained: did the test run to its end?
- Not needed: two lines about `--random-seed`, since nothing here is random.
- Needed and not printed: `GeneratorExit` for reader, and `^^^^` for mine.

**3. Near-identical lines: V, X, Y**

V and X are the same up to "at line N". V then adds "where no code can catch it: fix that raise, or call that cleanup in the test"; X adds "and Python ignored it". Y has X's facts in another order. "wrote:", the totals and the exit code are the same in all three. I tried V's advice on each file:
- **post:** changing the raise ended the report. My own `Connection` plus `close()` in the test also passed, but no longer tests `announce()`. Taken literally, `connection.__del__()` left the same project error. X and Y left me with "never closed", which led straight to closing in `announce()`; that worked.
- **reader:** removing the raise ended the report. Closing the generator in the test made the test raise ValueError: visible, not solved. In V and X, "(shop/reader.py:14) at line 6" has a trap: line 6 of reader.py is `def rows`. Y's order avoids it.
- **album:** "fix that raise" gave the right line, though it holds a `del`, not a `raise`; `pop(name, None)` ended it. The other half cannot be done. X and Y cost nothing here.
- **journal:** returning in place of the raise ended it. Calling `journal.save()` in the test failed the test and left the project error too, so that half sent me the wrong way. X reads naturally ("as its process ended"); Y made me read twice.
- **mine:** "that cleanup" does not exist. X and Y fit as they are.

U and W print the same Python text on journal, both after the summary.

**4. My own test**

`tidy([1, 7])` sorts with the C library's `qsort` through a ctypes callback; `by_price` raises KeyError for item 7, which has no price. Python ignores it, and the test checks only the length, so it passes otherwise.
- U: "1 passed, 1 warning", "Exception ignored while calling ctypes callback function", with `^^^^` under the second look-up. Exit 0.
- V: "by_price raised KeyError: 7 (shop/shelf.py:10) at line 6, where no code can catch it: fix that raise, or call that cleanup in the test". Exit 4.
- W: Python's text only, "1 passed", exit 0.
- X: "by_price raised KeyError: 7 (shop/shelf.py:10) at line 6, and Python ignored it". Exit 4.
- Y: "line 6 gave KeyError: 7 (shop/shelf.py:10), and Python ignored it in by_price". Exit 4.

Giving item 7 a default price ended the report (tried in X).

**5. Rough edges (not scored)**
- V, X and Y: when the test itself calls `connection.__del__()`, that call raises in the test, and the object raises again when it is dropped. All three show only the ignored one, "as the test ended" (Y: "the end of the test gave"), and never the test's own failure. U shows both.
- V, X and Y on journal: the same test has a "passed" line and a "project error" line, and the totals say "2 passed; 1 project error". It is clear, but takes a second look.
- V, X and Y: the printed rerun command works as given (tried on journal).
- Lines wrap in mid-word at 120 columns ("KeyErr / or", "P / ython").

**Limits**
- The runners' names show on the screens (pytest, purba, oxitest), so the letters are not fully blind: U and W can be told apart from the rest. V, X and Y all say "purba".
- I ran each file once per letter for scoring, so I did not check that the results repeat.
- `shop/` is back to its original state in every copy, plus my `shelf.py` and `test_mine.py`. Notes: `/tmp/claude-rate-1885/rater1/_review/reads.txt` and `/tmp/claude-rate-1885/rater1/_review/scores.txt`.
