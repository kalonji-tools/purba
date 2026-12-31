**1. Scores**

criterion 9

| | post | reader | album | journal | report | mine |
|---|---|---|---|---|---|---|
| U | 2 | 2 | 2 | 2 | 2 | 2 |
| V | 5 | 5 | 5 | 5 | 5 | 5 |
| W | 5 | 5 | 5 | 5 | 5 | 5 |
| X | 3 | 3 | 3 | 2 | 3 | 3 |
| Y | 5 | 5 | 5 | 5 | 5 | 5 |

criterion 8

| | post | reader | album | journal | report | mine |
|---|---|---|---|---|---|---|
| U | 3 | 2 | 2 | 2 | 3 | 3 |
| V | 4 | 3 | 3 | 4 | 2 | 4 |
| W | 3 | 2 | 2 | 3 | 3 | 3 |
| X | 3 | 3 | 3 | 2 | 3 | 3 |
| Y | 5 | 4 | 4 | 4 | 4 | 5 |

Evidence per cell is in `/tmp/claude-rate-1885b/rater2/_review/scores.txt`.

**2. Each letter**

**U**
- Strong: Python's own text is there. In report, `--warnings` expands to "ResourceWarning: unclosed file", the best hint to that fix on any screen.
- Weak: "2 passed", exit 0. The text sits under a progress row like a program's own print, and only its position ties it to a test. In journal it comes after the last rule and names no test.
- Report says "1 passed · 1 warning" for 2 collected tests.
- Not needed: "tip 2 assertions without messages". Missing: the test's line, whose fault it is, and any trace in the summary.

**V**
- Strong: "1 blocked; 1 project error", exit 4. It names the test, the function that raised, and file:line. "as its process ended" is clear.
- Weak: "(shop/post.py:18) at line 5" can mean line 5 of post.py or of the test. In reader it hurts most, because reader.py:6 is `def rows`.
- Report says "test_writes_the_report raised OSError", which blames the test.
- Missing: a next step, and whether the assert held.

**W**
- Strong: same last lines and exit code as V. Report has no false actor.
- Weak: "line 5 gave RuntimeError". "Gave" can mean raised, returned or caused, and the function at fault comes last.
- "line 6 gave KeyError: 'cat.png'" made me suspect the test's own lookup.
- "ignored it in rows" reads like table rows. "the end of its process gave LookupError" is odd.

**X**
- Strong: names the test in "warnings summary" and counts "1 warning". In reader only X shows `GeneratorExit`, which is why the generator raised.
- Weak: exit 0. Journal says a clean "2 passed", then a traceback with no test named.
- Not needed: its own path `unraisableexception.py:63`, a stray ": None", and `warnings.warn(...)`. Missing: the test's line.

**Y**
- Strong: "at line 5 of the test" leaves no doubt. Report says "came at line 5 of the test, while finalizing file <… name='/dev/full' …>", which leads to the unclosed file.
- Weak: "rows raised ValueError" uses a bare name that reads as a noun; "generator" is only in the row below. The report line takes three terminal rows. No next step.

**V, W and Y together**
- `[ignored-exception]` can mean "somebody's `except: pass`" or "Python dropped it". The line's end, "Python ignored it", settles it.
- "project error" does not say whether the test or `shop/` is at fault.
- "--random-seed … repeats any random values" was not needed.

**All letters:** none names the function to change where that is not the one that raised: `announce`, `header`, `write_report`.

**3. Almost equal lines (V, W, Y)**
- **post, mine:** V and Y differ by "of the test". That saved me one wrong look into post.py. W has the same facts, but I had to infer that `__del__` or `by_price` raised.
- **reader:** the same two words matter more, since V's "line 6" fits reader.py too. W was the hardest.
- **album:** V and Y name `forget` first. W names the test's line first. I tried the `try/except KeyError` that W's line suggests, in the test, and nothing changed.
- **journal:** V and Y have the same words. W's differ and cost a second read.
- **report:** the largest difference. I tried the `except OSError` in the test that V's line suggests, and the line stayed. W says the place three times and never the file. Y names the act and the file.
- V's report line also nearly equals a real verdict: after the fix, V prints "test_writes_the_report raised: OSError".

**Fixes, tried in all five copies:** closing the connection, reading all rows, `pop(name, None)` and returning when there is no path each removed the problem. `with open(...)` removed the ignored exception, but the test then truly raises OSError. With a temporary path as well, it passes (tried in U and Y).

**4. My own test**
`in_order([4, 4])` sorts with the C library's `qsort` through ctypes. The comparer `by_price` raises ValueError on equal prices, Python drops it, and the assert still holds.
- U: "1 passed", exit 0, with "Exception ignored while calling ctypes callback function <function by_price…>" above.
- V: "by_price raised ValueError: two prices are both 4 (shop/price.py:11) at line 5, and Python ignored it"; 1 blocked, exit 4.
- W: "line 5 gave ValueError … ignored it in by_price"; 1 blocked, exit 4.
- X: "1 passed, 1 warning", exit 0, test named.
- Y: as V, with "at line 5 of the test"; exit 4.

**5. Rough edges (not scored)**
- When I also made post's assert false, V, W and Y showed only the project error and never the failed assert. U and X showed both.
- Three faults in one test give one line in V, W and Y, with no count. The text under "wrote:" is then printed three times.
- In V, W and Y, exit 4 is also the code when a test simply raises, so the code alone does not mean "fault left behind".
- The printed rerun line works in V, W and Y in the same folder. Alone through the script it cannot work, because each run starts fresh.
- `purba --help` answers "--help names no test; the nearest is test_mine.py".

**Limits:** the screens print runner names, so V, W and Y are visibly versions of one runner. My session's context also held notes about that project; I did not use them. The try/except changes in the test were tried in one letter each (V for report, W for album). The code fixes are undone in U/ to Y/; `test_mine.py` and `shop/price.py` remain there.
