# The prompt each rater got

`<n>` is 1, 2 or 3.

```text
You are one of three independent reviewers. Four Python test runners, or versions of one, run tests that draw random values, and show a failure on a terminal in their own way. Score what each screen tells a tester who wants the same failure again. Nobody has told you which one anyone prefers; don't guess, judge only on what you run and read.

**Your folder:** /tmp/claude-rate-1913/rater<n>/
- W/, X/, Y/ and Z/: four copies of the same tests, one for each runner. `shop/` holds the code under test, and `test_*.py` the tests.
- L1/, L2/ and L3/: three runs that a runner refuses, for step 4.
**To run:**
- /tmp/claude-rate-1913/runners/<n> <letter> <test file>, for example `/tmp/claude-rate-1913/runners/<n> W test_till.py`. It runs that file with that letter's runner.
- /tmp/claude-rate-1913/runners/<n> <letter> -- <command>, to type a command of your own, or one that a screen shows, in that letter's folder. For example `/tmp/claude-rate-1913/runners/<n> W -- <command as you would type it>`.
- /tmp/claude-rate-1913/runners/<n> L1, and the same for L2 and L3.
- It runs in a real terminal, 120 columns wide, and prints what that terminal shows at the end. The last line, in [ ], is from the script, not from the runner. When a run still goes after 3 seconds, the script types Ctrl-C.
- Do not open or print the files in runners/: they say which letter is which.
Run one command at a time under each letter, or up to four letters side by side. Read and write only inside your folder. Do not use git or the web, and do not read other paths.

**The rules of a test here:** a test function takes no argument, returns nothing, and ends with one or more `assert <name> == <expected>`, with no code after them. Keep the code under test in `shop/`.

**Steps.**
1. Read the test files and `shop/` in W/. Run test_till.py, test_basket.py, test_label.py and test_queue.py under each letter. The first two and the first test of test_queue.py draw random values, so they pass in some runs: run them again until they fail. Read each screen from top to bottom, as a tester who did not write the tests.
2. For each failure, try to get the same failure again, with the same values, from what the screen alone says. Note which command you typed, how you knew it, and whether the values came back.
3. Write one test file of your own, `test_mine.py` (and code in `shop/`), with a failure that depends on a random value in a way that no other file uses, and a test that passes. Write the same file into each copy, run it under each letter, and do step 2 on it. Then score criterion 8 for W, X, Y and Z on each of the five test files, and write the scores to `_review/scores.txt`.
4. Run L1, L2 and L3. Each shows how a runner refuses a seed. L1 to L3 may hold a setting in pyproject.toml, or in a variable that the first line shows. Score criterion 8 for each.

**Criterion: score 1 to 5 (5 = best). Give each score its evidence: a quoted line of the screen, or a word.**
8. **What the line tells**: each test file apart. How well the screen tells the tester what to do next, and why: for a failure, how to get the same failure again; for a refusal, what is wrong and what to type instead. Where nothing random is behind the failure, say whether the screen misled you.

**Report** (your final answer, plain text, under ~900 words):
1. A table: W, X, Y and Z (rows) × criterion 8 on till, basket, label, queue and mine (columns, in this order). A second table: L1, L2 and L3 (rows) × criterion 8. Whole numbers only, with the letter or the L alone in the first cell.
2. For each letter, 2 to 5 lines: its strong and its weak points, each with evidence. Say what it printed that you did not need, and what you needed and it did not print. Where a line could be read in two ways, say which.
3. Where two letters print almost the same screen, say what differs, and what that difference told you or cost you.
4. For each of L1 to L3, one or two lines: what the line gets right, and what it leaves out.
5. What your own test was, in two lines, and whether you got the same failure again under each letter.
6. Any rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
