All 25 runs are done, plus the fixes I tried and the rerun commands the screens show. Notes and scores are in `/tmp/claude-rate-1885/rater3/_review/reads.txt` and `scores.txt`.

**1. Scores**

criterion 9

| | post | reader | album | journal | mine |
|---|---|---|---|---|---|
| U | 5 | 5 | 5 | 5 | 5 |
| V | 5 | 5 | 5 | 5 | 5 |
| W | 2 | 2 | 2 | 2 | 3 |
| X | 5 | 5 | 5 | 5 | 5 |
| Y | 3 | 3 | 3 | 2 | 3 |

criterion 8

| | post | reader | album | journal | mine |
|---|---|---|---|---|---|
| U | 4 | 3 | 4 | 3 | 3 |
| V | 4 | 4 | 4 | 4 | 2 |
| W | 2 | 2 | 2 | 2 | 2 |
| X | 3 | 4 | 3 | 3 | 2 |
| Y | 3 | 4 | 3 | 2 | 3 |

**2. Each letter**

Common to U, V and X:
- Strong: "2 cases: 1 passed, 1 blocked; 1 project error" and exit 4 cannot be missed. In journal the test shows "passed", then "project error"; the end says "2 passed; 1 project error", exit 4.
- `[ignored-exception]` reads two ways: my code swallowed it (`except: pass`), or Python did. "Ignored" also sounds harmless.
- "project error" could mean the project's settings or its code. "blocked" appears only in the summary and is not explained.
- "line 5" names no file; it is the test file's line.
- Not needed: the `--random-seed` line, and the function's address.
- Needed, not printed: who dropped the object (`announce()`, `header()`).

U
- Strong: "line 5 gave RuntimeError…" puts the test's line first, right after the test's id.
- Weak: "gave" sounds as if line 5 itself raised. The guilty function comes last.
- Weak: "2 rows were never read (…), and Python ignored it in rows": "rows" reads as a plain word, not a function.
- Weak: "the end of its process gave LookupError" is odd English.

V
- Strong: who, what, where, when, in that order: "Journal.save raised LookupError… as its process ended, and Python ignored it".
- Weak: "(shop/post.py:18) at line 5" sets two line numbers side by side; the second can be read as post.py's.
- Weak: false on my own test (section 4).

W
- Strong: Python's own text stands under the test's name (not in journal).
- Weak: it adds nothing itself. The last words are "2 passed" and a tip on "assertions without messages", exit 0.
- Journal: the text comes after the summary box, under no test.

X
- Strong: as V, and it tries to give a next step. "where no code can catch it" explains why a `try` around the call won't help.
- Weak: the advice is fixed text and was often wrong (section 3).
- Weak: it no longer says on the line that Python ignored the exception; only the name and the block do.

Y
- Strong: names the test, gives the full traceback, and says "1 warning".
- Reader: the only screen to show `yield line.strip()` with `GeneratorExit`, that is, a generator stopped half-way.
- Weak: exit 0 and "2 passed". "PytestUnraisableExceptionWarning… : None" is jargon plus noise, and the runner's own file path comes first.
- Weak: the docs link's address is about capturing warnings, not about the fault.
- Journal: "2 passed in 0.02s", then a loose traceback, no test named, nothing counted.

**3. Near-equal lines: U, V and X**

Block, summary and exit code are the same. Only the first line differs.
- **post:** V and X name `Connection.__del__` first; U names line 5 first. Both work. X's "fix that raise" cost me: I replaced the raise with `self.close()`, and the screen went green while `announce()` still leaked. Closing in `announce()` (tried in V) is the real fix. "Call that cleanup in the test" is impossible, because the test never holds the connection.
- **reader:** V's and X's "rows raised" is clearer than U's "in rows". X's "fix that raise" was right here: removing it cleared the error. "That cleanup" points at nothing visible. In U, closing the generator in `header()` turned it into an ordinary "raised: ValueError" at shop/reader.py:14.
- **album:** U and V led me to line 21; `pop(name, None)` (tried in U) cleared it. X's "fix that raise" points at the right line, though it is a `del`. For "call that cleanup in the test" I dropped the pictures in the test: same error, now "at line 8".
- **journal:** V's "as its process ended" beats U's "the end of its process gave". Following X, I called `save()` in the test: it now failed, and the project error stayed. Raise → `return` (tried in V) cleared it, though the notes are still lost.
- **mine:** see section 4.

W and Y print the same Python text in journal, and neither ties it to a test.

**4. My own test**

`write_report("/dev/full", "12 pens sold")` opens a file, writes, and never closes it; the test checks that 12 characters were written.
When Python finalizes the file, the flush meets a full disk (OSError 28). No Python code raises it, so the traceback shows only the test's line.

- U: "line 5 gave OSError… (test_mine.py:5), and Python ignored it in test_writes_the_report". Mostly true; the file is named only in the block.
- V: "test_writes_the_report raised OSError… (test_mine.py:5) at line 5, and Python ignored it". False: the test raised nothing. It also gives the same line twice.
- X: V's false subject, plus "fix that raise, or call that cleanup in the test". There is no raise, and the test has no handle on the file. I scored it 2 like V, but it misleads more.
- W: Python's text, then "1 warning" with no "1 passed", exit 0.
- Y: a warning naming the test and `/dev/full`, exit 0. It prints the OSError twice, as "another exception occurred".

A `with` block in `write_report` (tried in V) gave "raised in write_report() at shop/report.py:5", a clear, ordinary failure.

**5. Rough edges (not scored)**
- U, V, X: the rerun command works with the seed shown. In a fresh copy the seed differs, and the message then names the right one.
- U, V, X: `purba --help` answers "--help names no test", and I found no command that explains `[ignored-exception]`.
- U, V, X, Y: lines break mid-word at 120 columns ("the conne/ction").
- W: `--warnings`, which its screen suggests, printed nothing more.
- **Blindness:** U, V and X print "purba" and Y prints "pytest", so the runners are not anonymous. My session also loaded the user's project notes on purba automatically. They did not say which letter is which or which wording is preferred.

**Not checked:** I did not follow Y's docs link (no web), and I tried each fix in one or two copies, not all five. I restored the four given tests and `shop/` files afterwards; `test_mine.py` and `shop/report.py` remain in every copy.
