# The prompt each rater got

`<n>` is 1, 2 or 3.

```text
You are one of three independent reviewers. Five Python test runners, or versions of one, run the same tests and say on a terminal what they found, each in its own way. Score what each screen tells a tester. Nobody has told you which one anyone prefers; don't guess, judge only on what you run and read.

**Your folder:** /tmp/claude-rate-1788/rater<n>/
- U/, V/, W/, X/ and Y/: five copies of the same tests, one for each runner. `shop/` holds the code under test, and `test_*.py` the tests. A copy can take its temporary folder in another way.
**To run:**
- /tmp/claude-rate-1788/runners/<n> <letter> <test file>, for example `/tmp/claude-rate-1788/runners/<n> U test_vault.py`. It runs that file with that letter's runner.
- /tmp/claude-rate-1788/runners/<n> <letter> -- <command>, to type a command of your own, or one that a screen shows, in that letter's folder.
- It runs in a real terminal, 120 columns wide, and prints what that terminal shows at the end. The last line, in [ ], is from the script, not from the runner. Each run gets an empty temporary folder of its own, which the script removes.
- `docker` is a stand-in. `docker run -v <folder>:/out renderer` leaves `<folder>/html/page`, as a container that runs as root does: treat `html/` and what is in it as owned by root, so that the user who runs the tests cannot change or remove it. `docker run -v <folder>:/out renderer clean` removes it.
- Do not open or print the files in runners/: they say which letter is which.
Run up to four commands side by side, not more. Read and write only inside your folder. Do not use git or the web, and do not read other paths, notes or memory files.

**Steps.**
1. Read the four test files in U/, but not `shop/` yet. Run test_vault.py, test_export.py, test_report.py and test_ledger.py under each letter. Read each screen from top to bottom, as a tester who did not write the tests. For each line of a screen that tells of a problem, write to `_review/reads.txt`, from the screen alone: what the name in [ ] made you expect, what went wrong, whose doing it was (the test, the code under test, the runner, or something else), whether the test's result still counts, and what you would do next.
2. Now read `shop/`. For each such line, note where it was right, where it was silent, and where it sent you the wrong way. Try the change that the line made you want to make, in at least one copy, and say whether the problem went away.
3. Write one test file of your own, `test_mine.py` (and code in `shop/`), with two tests, for a cause that no other file has. In the first test, something that the act does stays in the temporary folder, and the user cannot remove it. In the second test, only the second assert, as it calls the code under test, does that. Write it into each copy, in the way that the copy takes its temporary folder, and run it under each letter.
4. Score criterion 8 for U, V, W, X and Y, and write the scores to `_review/scores.txt`. Some screens hold two kinds of line: one about what STAYS after the test, and one about a single ASSERT. Score each kind apart, as the columns say. Where a runner prints nothing about it, score what the screen as a whole tells.

**Criterion: score 1 to 5 (5 = best). Give each score its evidence: a quoted line of the screen, or a word.**
8. **What the line tells**: how well the line, with its name in [ ], tells the tester what is wrong, whose fault it can be, and what to do next.

**Report** (your final answer, plain text, under ~900 words):
1. A table: U, V, W, X and Y (rows) × criterion 8 on: vault (STAYS), export (STAYS), report (STAYS), report (ASSERT), ledger (ASSERT), mine (STAYS), mine (ASSERT) (columns, in this order). Whole numbers only, with the letter alone in the first cell.
2. For each letter, 2 to 5 lines: its strong and its weak points, each with evidence, for the STAYS line and for the ASSERT line apart. Say what it printed that you did not need, and what you needed and it did not print. Where a line, or a name in [ ], could be read in two ways, say which.
3. Where two or more letters print almost the same line, say what differs, and what that difference told you or cost you, on each test file.
4. What your own two tests were, in two lines, and what each letter said about them.
5. Any rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
