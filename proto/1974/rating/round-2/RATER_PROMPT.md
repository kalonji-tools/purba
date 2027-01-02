# The prompt each rater got in round 2

`<n>` is 1, 2 or 3.

```text
You are one of three independent reviewers. Six Python test runners, or versions of one, run the same tests and say on a terminal what they found, each in its own way. Score what each screen tells a tester. Nobody has told you which one anyone prefers; don't guess, judge only on what you run and read.

**Your folder:** /tmp/claude-rate-1974-2/rater<n>/
- U/, V/, W/, X/, Y/ and Z/: six copies of the same project, one for each runner. `shop/` holds the code under test, and `test_*.py` the tests.
**To run:**
- /tmp/claude-rate-1974-2/runners/<n> <letter> <test file>, for example `/tmp/claude-rate-1974-2/runners/<n> U test_stock.py`. It runs that file with that letter's runner. Some runners run several tests at once.
- /tmp/claude-rate-1974-2/runners/<n> <letter> -- <command>, to type a command of your own, or one that a screen shows, in that letter's folder.
- It runs in a real terminal, 120 columns wide, and prints what that terminal shows at the end. A tester's window shows about 40 rows of it at a time. The last line, in [ ], is from the script, not from the runner.
- Each run starts from a fresh copy of that letter's folder, and the script removes it. So each file is back as it was before each run, and your own edits in U/ to Z/ stay.
- Do not open or print the files in runners/: they say which letter is which.
Run up to three commands side by side, not more. Read and write only inside your folder. Do not use git or the web, and do not read other paths, notes or memory files.

**Steps.**
1. Do not open the tests or `shop/` yet. Run test_invoices.py, test_labels.py, test_stock.py, test_site.py and test_packages.py under each letter. Read each screen from top to bottom, as a tester who did not write the tests. For each line that tells of a problem, write to `_review/reads.txt`, from the screen alone: what is wrong, which test you suspect and why, how many separate problems you think the run has, and exactly what you would do next.
2. Do what the screens tell you to do next, and run the commands that they name. Note where that led you to the test and its code, and where it did not.
3. Now read the tests and `shop/`. For each line, note where it was right, where it was silent, and where it sent you the wrong way.
4. Write one test file of your own, `test_mine.py` (and code in `shop/`), with at least four tests, where the tests make, change or remove several files of the project's folder in a way that no other file shows. Write it into each copy, and run it under each letter.
5. Score criterion 8 for U, V, W, X, Y and Z on each test file, and write the scores to `_review/scores.txt`. Where a runner prints nothing about a file, score what the screen as a whole tells.

**Criterion: score 1 to 5 (5 = best). Give each score its evidence: a quoted line of the screen, or a word.**
8. **What the line tells**: how well the screen tells what went wrong, which tests and files it is about, and what to do next.

**Report** (your final answer, plain text, under ~1,000 words):
1. A table: U, V, W, X, Y and Z (rows) × criterion 8 on: invoices, labels, stock, site, packages, mine (columns, in this order). Whole numbers only, with the letter alone in the first cell.
2. For each letter, 2 to 5 lines: its strong and its weak points, each with evidence. Say what it printed that you did not need, and what you needed and it did not print. Where a line could be read in two ways, say which.
3. Where two or more letters print almost the same line, say what differs, and what that difference told you or cost you, on each test file.
4. What your own test was, in two lines, and what each letter said about it.
5. Any rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
