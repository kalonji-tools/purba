# The prompt each rater got

`<n>` is 1, 2 or 3.

```text
You are one of three independent reviewers. Five Python test runners, or versions of one, run the same tests and say on a terminal what they found, each in its own way. Score what each screen tells a tester. Nobody has told you which one anyone prefers; don't guess, judge only on what you run and read.

**Your folder:** /tmp/claude-rate-1789-b/rater<n>/
- U/, V/, W/, X/ and Y/: five copies of the same project, one for each runner. `shop/` holds the code under test, and `test_*.py` the tests. A copy can write its fixtures in another way.
**To run:**
- /tmp/claude-rate-1789-b/runners/<n> <letter> <test file>, for example `/tmp/claude-rate-1789-b/runners/<n> U test_report.py`. It runs that file with that letter's runner.
- /tmp/claude-rate-1789-b/runners/<n> <letter> -- <command>, to type a command of your own, or one that a screen shows, in that letter's folder.
- It runs in a real terminal, 120 columns wide, and prints what that terminal shows at the end. The last line, in [ ], is from the script, not from the runner.
- /tmp/claude-rate-1789-b/runners/<n> <letter> twice <test file> runs that file two times in one folder, as a tester who runs it again does, and prints both screens.
- Each other run starts from a fresh copy of that letter's folder, with an empty temporary folder of its own, and the script removes both. So what a run writes does not reach the next run, and your own edits in U/ to Y/ do.
- Do not open or print the files in runners/: they say which letter is which.
Run up to four commands side by side, not more. Read and write only inside your folder. Do not use git or the web, and do not read other paths, notes or memory files.

**Steps.**
1. Read the five test files in U/, but not `shop/` yet. Run test_report.py, test_settings.py, test_orders.py, test_thumbs.py and test_drafts.py under each letter, with `twice`. Read each screen from top to bottom, as a tester who did not write the tests. For each line of a screen that tells of a problem, write to `_review/reads.txt`, from the screen alone: what the name in [ ] made you expect, what went wrong, whose doing it was (the test, a fixture, the code under test, the runner, or something else), whether the test's result still counts, and what you would do next.
2. Now read `shop/`. For each such line, note where it was right, where it was silent, and where it sent you the wrong way. Try the change that the line made you want to make, in at least one copy for each test file, and say whether the problem went away.
3. Write one test file of your own, `test_mine.py` (and code in `shop/`), with one test, for a cause that no other file has. What the act does must make, change or remove a file in the project's folder, and the test must pass otherwise. Write it into each copy, and run it under each letter.
4. Score criterion 8 for U, V, W, X and Y on each test file, from both of its screens, and write the scores to `_review/scores.txt`. Where a runner prints nothing about the file, score what the screen as a whole tells.

**Criterion: score 1 to 5 (5 = best). Give each score its evidence: a quoted line of the screen, or a word.**
8. **What the line tells**: how well the line, with its name in [ ] and the row under it, tells the tester what is wrong, whose fault it can be, and what to do next.

**Report** (your final answer, plain text, under ~900 words):
1. A table: U, V, W, X and Y (rows) × criterion 8 on: report, settings, orders, thumbs, drafts, mine (columns, in this order). Whole numbers only, with the letter alone in the first cell.
2. For each letter, 2 to 5 lines: its strong and its weak points, each with evidence. Say what it printed that you did not need, and what you needed and it did not print. Where a line, or a name in [ ], could be read in two ways, say which.
3. Where two or more letters print almost the same line, say what differs, and what that difference told you or cost you, on each test file.
4. What your own test was, in two lines, and what each letter said about it.
5. Any rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
