criterion 9

| | post | reader | album | journal | report | mine |
|---|---|---|---|---|---|---|
| U | 5 | 5 | 5 | 5 | 5 | 5 |
| V | 2 | 2 | 2 | 2 | 3 | 2 |
| W | 5 | 5 | 5 | 5 | 5 | 5 |
| X | 3 | 3 | 3 | 2 | 3 | 3 |
| Y | 5 | 5 | 5 | 5 | 5 | 5 |

criterion 8

| | post | reader | album | journal | report | mine |
|---|---|---|---|---|---|---|
| U | 5 | 4 | 4 | 4 | 4 | 5 |
| V | 3 | 3 | 3 | 2 | 3 | 3 |
| W | 4 | 3 | 3 | 4 | 2 | 4 |
| X | 3 | 4 | 3 | 2 | 3 | 4 |
| Y | 4 | 3 | 3 | 3 | 3 | 4 |

**2. Each letter**

Criterion 9 evidence for U, W, Y: "1 blocked; 1 project error", [exit 4]. On journal: "2 passed; 1 project error", [exit 4].

**U**
- Strong: "Connection.__del__ raised RuntimeError … (shop/post.py:18) at line 5 of the test" gives who, what, where and which call.
- Strong: report says "while finalizing file <… name='/dev/full' …>" and blames no function. That is true, and it led me to the unclosed file.
- Weak: on reader and album the cause ("closing generator", "weakref callback") is only in the rows below. Report names no function.

**W**
- Strong: the same facts as U, in the same order.
- Weak: "(shop/post.py:18) at line 5" can mean line 5 of post.py or of the test.
- Weak: report says "test_writes_the_report raised OSError". That is false; the test function raised nothing.

**Y**
- Strong: "line 5 gave…" comes right after the test's name, so the line reads more easily as the test's than in W.
- Weak: "gave" is vague. "Python ignored it in Connection.__del__" can mean that the function raised it, or that it swallowed it.
- Weak: on reader, "in rows" next to "2 rows were never read" reads as data rows. On journal, "the end of its process gave LookupError" is clumsy.

**V**
- Strong: it shows Python's own text, with path and line. On report, `--warnings` adds "ResourceWarning: unclosed file", the most direct cause on any screen.
- Weak: "2 passed", [exit 0]. The test is known only by position ("0/2 ⣷ test_announces_a_word"), and its line is not given. On journal no test is named, and the text comes after the summary.
- Not needed: "2 assertions without messages".

**X**
- Strong: it names the test and prints "2 passed, 1 warning". Only X shows "GeneratorExit" at the `yield` (reader), and marks which lookup failed (`~~~^^^`, album and mine).
- Weak: [exit 0], and the test's line is given only on report. On journal the last line is a plain "2 passed", with raw text after it and no test named.
- Not needed: the runner's own path "unraisableexception.py:63", ": None", and "warnings.warn(…)". On report the OSError is shown twice.

**[ignored-exception]** (U, W, Y) can be read as "my code swallowed an exception" or "Python ignored one". The tail "and Python ignored it" settles it. "blocked" is not explained: I could not tell if the test's assert held. No letter names the function that forgot to clean up (`announce`, `header`).

**3. Almost the same line: U, W, Y** (rows and last lines are the same)

- **post:** U adds "of the test". In W I had to guess. Line 5 of post.py is `def __init__`, a dead end. Y puts the line first and the function last.
- **reader:** W's "line 6" also fits reader.py:6, `def rows(…)`, so the wrong reading looks plausible. Y's "in rows" needs the traceback.
- **album:** album.py:6 is `class Picture:`, a quick dead end for W. Y has the same facts, but who raised it comes last.
- **journal:** U and W are identical ("as its process ended"). Y's wording took me longer and told me nothing more.
- **report:** the largest difference.
  - U names the file and the act.
  - W says my test raised it, and gives line 5 twice.
  - Y gives line 5 and the test's name twice, and no file.
  - I followed W's line and put try/except in the test, in W and Y. The same error stayed, now at line 6.
- **mine:** W's "line 6" is also shelf.py:6, the `PRICES` table. The wrong reading leads to the right place by luck.

V and X carry the same Python text. X adds the test's name and a count, except on journal, where the two are almost equal.

**Changes tried:** the fixes were:
- close the connection (post)
- take the first line directly (reader)
- `pop(name, None)` (album)
- return when there is no path (journal)
- `.get` in the price lookup (mine)

After them the problem was gone, with exit 0. I ran them in all five copies, except mine, which I ran in V, W and Y. For report, `with open(…)` turned the ignored exception into a real OSError that fails the test, in all five.

**4. My test**

`shop/shelf.py` sorts pens with the C library's `qsort` through a ctypes callback. A pen with no price makes the callback raise KeyError, Python ignores it, and `len(shelf) == 2` holds.
- **U:** "by_price raised KeyError: 7 (shop/shelf.py:10) at line 6 of the test", exit 4.
- **W:** the same with "at line 6", exit 4.
- **Y:** "line 6 gave KeyError: 7 …, and Python ignored it in by_price", exit 4.
- **V:** raw text, "1 passed", exit 0.
- **X:** warning with the failed lookup marked, "1 passed, 1 warning", exit 0.

No letter said that the sort order can now be wrong.

**5. Rough edges**
- Long lines break inside words at 120 columns: "conne/ction", "Pyth/on" (U, W, Y), "PytestUnraisableExceptionW/arning" (X).
- On report, V says "1 passed · 1 warning" for 2 items, so one test seems to lose its pass.
- On journal, U, W and Y print two rows for one test, "passed" and then "project error".
- The rerun command that U shows works, on post and journal. I did not try it in W or Y.
- The screens and `pyproject.toml` show runner names, so the letters are not fully blind. U, W and Y share one name, and I did not open `runners/`.
- I put the copies back after the trials, with my test added. Notes and scores are in /tmp/claude-rate-1885b/rater3/_review/reads.txt and /tmp/claude-rate-1885b/rater3/_review/scores.txt.
