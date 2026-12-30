# The prompt each rater got

`<n>` is 1, 2 or 3.

```text
You are one of three independent reviewers. Five Python test runners, or versions of one, run the same tests and say on a terminal what they found, each in its own way. Score what each screen tells a tester. Nobody has told you which one anyone prefers; don't guess, judge only on what you run and read.

**Your folder:** /tmp/claude-rate-five/rater<n>/
- U/, V/, W/, X/ and Y/: five copies of the same tests, one for each runner. `shop/` holds the code under test, and `test_*.py` the tests. A file beside them, `stocks.py` or `conftest.py`, makes the value that each test takes and cleans it up. A copy can hand that value to the test in another way.
- In `stocks.py`, a class can have a method `fingerprint`: the runner calls it, and compares what it returns with what it returned before.
**To run:**
- /tmp/claude-rate-five/runners/<n> <letter> <test file>, for example `/tmp/claude-rate-five/runners/<n> U test_orders.py`. It runs that file with that letter's runner.
- /tmp/claude-rate-five/runners/<n> <letter> -- <command>, to type a command of your own, or one that a screen shows, in that letter's folder.
- It runs in a real terminal, 120 columns wide, and prints what that terminal shows at the end. The last line, in [ ], is from the script, not from the runner.
- Do not open or print the files in runners/: they say which letter is which.
Run up to four commands side by side, not more, and never two in the same letter's folder at once: the tests of a folder share its `data/`. Read and write only inside your folder. Do not use git or the web, and do not read other paths, notes or memory files.

**Steps.**
1. Read the five test files in U/, but not `shop/`, `stocks.py` or `conftest.py` yet. Run test_orders.py, test_site.py, test_feed.py, test_ledger.py and test_till.py under each letter. Read each screen from top to bottom, as a tester who did not write the tests. For each line of a screen that tells of a problem, write to `_review/reads.txt`, from the screen alone: what went wrong, when it went wrong, whose doing it was (the assert, the act of the test, the code under test, the class in `stocks.py`, the runner, or something else), whether the test's result still counts, and what you would do next.
2. Now read `shop/` and `stocks.py` or `conftest.py`. For each such line, note where it was right, where it was silent, and where it sent you the wrong way. Try the change that the line made you want to make, in at least one copy, and say whether the problem went away.
3. Write one test file of your own, `test_mine.py` (and code in `shop/`, and what makes its value), with two tests, for causes that no other file has. In the first test, only the second assert, as it calls the code under test, changes the value that the test took. In the second test, `fingerprint` raises an error once an assert has run. Write it into each copy, in the way that the copy hands a value to a test, and run it under each letter. Where a copy has no `fingerprint`, write the same two tests without it.
4. Score criterion 8 for U, V, W, X and Y, and write the scores to `_review/scores.txt`. The screens hold two kinds of line: one about a value that CHANGED, and one about a `fingerprint` that RAISED. Score each kind apart, as the columns say. Where a runner prints nothing about it, score what the screen as a whole tells.

**Criterion: score 1 to 5 (5 = best). Give each score its evidence: a quoted line of the screen, or a word.**
8. **What the line tells**: how well the line, with the rows under it, tells the tester what is wrong, whose fault it can be, and what to do next.

**Report** (your final answer, plain text, under ~900 words):
1. A table: U, V, W, X and Y (rows) × criterion 8 on: orders (CHANGED), site (CHANGED), feed (CHANGED), ledger (RAISED), till (RAISED), mine (CHANGED), mine (RAISED) (columns, in this order). Whole numbers only, with the letter alone in the first cell.
2. For each letter, 2 to 5 lines: its strong and its weak points, each with evidence, for the CHANGED line and for the RAISED line apart. Say what it printed that you did not need, and what you needed and it did not print. Where a line could be read in two ways, say which.
3. Where two or more letters print almost the same line, say what differs, and what that difference told you or cost you, on each test file.
4. What your own two tests were, in two lines, and what each letter said about them.
5. Any rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
