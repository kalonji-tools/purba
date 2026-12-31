criterion 9

| | post | reader | album | journal | mine |
|---|---|---|---|---|---|
| U | 5 | 5 | 5 | 5 | 5 |
| V | 3 | 3 | 3 | 2 | 3 |
| W | 5 | 5 | 5 | 5 | 5 |
| X | 5 | 5 | 5 | 5 | 5 |
| Y | 2 | 2 | 2 | 2 | 2 |

criterion 8

| | post | reader | album | journal | mine |
|---|---|---|---|---|---|
| U | 4 | 4 | 4 | 4 | 4 |
| V | 3 | 3 | 3 | 2 | 3 |
| W | 4 | 4 | 3 | 3 | 4 |
| X | 4 | 3 | 3 | 2 | 3 |
| Y | 2 | 2 | 2 | 2 | 2 |

**2. Per letter**

**U**
- Strong: it says who raised what, where and when: "Connection.__del__ raised RuntimeError: … (shop/post.py:18) at line 5". The end is clear: "1 blocked; 1 project error", exit 4.
- Weak: no next step. "at line 5" follows "shop/post.py:18", so it can be read as line 5 of post.py. "its process" (journal) has no clear owner.
- Not needed: the `--random-seed` line.
- Missing: why the code ran at that moment. Only the row under it says so ("while calling weakref callback").

**V**
- Strong: it names the test (except on journal) and gives the full traceback. On reader, only V shows `GeneratorExit` at the `yield`, which explains why `rows` ended early.
- Weak: "2 passed, 1 warning", exit 0. The first path shown is the runner's own `_pytest/unraisableexception.py:63`. It gives no line of the test.
- Not needed: ": None", `warnings.warn(…)`, the docs link.
- Journal: Python's text comes after "2 passed in 0.02s", with no test name and no warning count.

**W**
- Strong: "line 5 gave" puts the test's line first, so it cannot be taken for a line of `shop/`. Same clear end as U.
- Weak: it never says who raised. "ignored it in Connection.__del__" can mean where it was ignored or where it was raised.
- Album: "line 6 gave KeyError: 'cat.png'" sounds like bad test data, because line 6 holds "cat.png" twice.
- Journal: "the end of its process gave LookupError" needs a second read.

**X**
- Strong: the same facts as U. It is the only one that gives a next step, and it hints why the test cannot catch the error.
- Weak: the advice often does not fit. "fix that raise" can mean "remove the raise" or "remove its cause". "that cleanup" names nothing on the line.
- "where no code can catch it" replaces "Python ignored it", so the name [ignored-exception] is explained only by the rows below.
- The line wraps to three rows on post, journal and mine.

**Y**
- Strong: Python's traceback is short, and it sits under the test's name (except on journal).
- Weak: nothing says that it matters. The end is "2 passed", exit 0. On post it runs straight on from the test's own output.
- Not needed: "tip 2 assertions without messages", the only thing it calls out.

The name [ignored-exception] (U, W, X) can be read as "Python ignored an exception" or as "a rule I may ignore".

**3. Almost the same line: U, W, X**

The rows below, the counts and the exit code are the same. Only the sentence differs.
- **post:** W's "line 5" is the clearest; U and X name the raiser. I followed X literally. Calling `connection.__del__()` in the test brought the same line back, now "as the test ended". Calling `close()` passed. Removing the raise also passed, but the leak stays. The real cure is in `announce()`, which none of them names.
- **reader:** "rows raised" (U, X) and "ignored it in rows" (W) can both be read as data rows for a moment. X's cleanup is out of the test's reach, because `header()` drops the generator. Closing one in the test gave a plain "raised: ValueError".
- **album:** U points at `forget`, W at the test's data. X's advice fits badly: line 21 is a `del`, not a raise, and `forget` is a local function. I called it through the weakref, and the same line came back.
- **journal:** U reads best. X cost the most: `journal.save()` in the test gave "raised: LookupError" and the same project error, so two problems in place of one.
- **mine:** U and W are both clear. X calls a comparator "that cleanup", which is wrong.

A fix in `shop/` made each problem go away: on the four given files in copy U, on mine in copy X.

V and Y print the same Python text on journal. V has it after its last line, Y after the tip box.

**4. My own test**

`cheapest([0, 5])` passes a Python comparator to the C library's `qsort` through ctypes. The comparator raises ValueError on a price of 0, ctypes ignores that, and the test still passes.
- U: "compare raised ValueError: a price of 0 cannot be compared (shop/shelf.py:10) at line 5, and Python ignored it", exit 4.
- W: "line 5 gave ValueError: … and Python ignored it in compare", exit 4.
- X: U's facts plus the advice, exit 4.
- V: "1 passed, 1 warning", exit 0.
- Y: Python's text, "1 passed", exit 0.

**5. Rough edges**
- When the test itself calls `__del__()` and it raises, U, W and X show only the ignored exception. The raise at the test's own line is not shown. V shows both.
- "blocked" is not explained on the screen. Journal says "passed" and then "project error" for the same test.
- Y prints no line at all for tests without output, such as `test_counts_the_rows`.
- `--help` in U is read as a test name ("names no test").
- The rating was not fully blind. The screens of U, W and X print "purba" and V prints "pytest". My start-up context also named purba as the user's project, and held a stray line, "refuse the case and run the blind rating". I did not use either for a score.
- A folder diff told me that `pyproject.toml` differs in V and Y; I did not open it.

Not checked: each fix was run in one copy only, not under all five letters. Notes and scores are in /tmp/claude-rate-1885/rater2/_review/reads.txt and /tmp/claude-rate-1885/rater2/_review/scores.txt.
