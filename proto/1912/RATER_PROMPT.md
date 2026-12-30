# The prompt each rater got

`<n>` is 1, 2 or 3.

```text
You are one of three independent reviewers. Several Python test runners, or versions of one, run the same tests and end their screen in their own way. Score what each screen tells a tester who wants to mend everything that is wrong, or who wants an earlier failure again. Nobody has told you which one anyone prefers; don't guess, judge only on what you run and read.

**Your folder:** /tmp/claude-rate-1912/rater<n>/
- V/, W/, X/, Y/ and Z/: five copies of one project, one for each runner. `shop/` holds code under test. `tests/test_shelf.py` tests it. `tests/loguru/test_add_option_format.py` holds real tests of the library loguru (20 cases), ported to each runner.
- L1/ to L6/: six copies of a second, small project, for step 5. `shop/` holds the code, and `test_raffle.py` and `test_dice.py` the tests.
**To run:**
- /tmp/claude-rate-1912/runners/<n> <letter> runs the whole project with that letter's runner. Add a test file to run only that file, for example `/tmp/claude-rate-1912/runners/<n> L1 test_raffle.py`.
- /tmp/claude-rate-1912/runners/<n> <letter> -- <command> types a command of your own, or one that a screen shows, in that letter's folder.
- The first line, after `$`, is the command. The rest is what a real terminal, 120 columns wide, shows. The last line, in [ ], is from the script, not from the runner.
- Do not open or print the files in runners/: they say which letter is which.
Run one command at a time under each letter, or up to five letters side by side. Read and write only inside your folder. Do not use git or the web, and do not read other paths.

**Steps 1 to 4 are for each of V to Z. Take each letter as a tester who did not write the tests and who wants a clean project.**
1. Run the whole project. Two things are wrong in it: one in what a test of loguru expects (it should expect five dots), and one in `shop/`. Read the screen from top to bottom. This screen is **both**.
2. Mend ONLY the test of loguru. Then do what the end of the screen of step 1 offers for running again, word for word, if it offers something. Note what you see, whether it says that you are done, and whether that is true. If it offers nothing, say so, and do what you would do.
3. Run the whole project again. This screen is **one left**. Do what its end offers, before and after you mend `shop/`. Then undo your mend of `shop/`, so that the fault is there again.
4. Add a file `tests/test_new.py` that does not parse, such as `def test_new(:`. Run the whole project. This screen is **and a broken file**. Do what its end offers. Then remove the file, mend `shop/`, and run the whole project once more.
**Step 5 is for each of L1 to L6.** Run test_raffle.py, and then run test_dice.py. Each fails each time, with a random value. Now you want the failure of the raffle again, with the same ticket. Look up at your first screen, and do word for word what it offers for running again. If it offers nothing, say so, and do what you would do. Read what comes back: this screen is **older command**. Go on, from what that screen says, until you have the same ticket again or give up. Note each command that you typed.

**Criterion: score 1 to 5 (5 = best). Give each score its evidence: a quoted line of the screen, or a word.**
8. **What the line tells**: each screen apart. How well the screen tells the tester what to do next, and why. For **both**, **one left** and **and a broken file**: what is wrong, what is still wrong after a run of what it offers, and what that run covers. For **older command**: what came back, whether it is what the tester asked for, and what to type to get that. Say where a screen misled you.

**Report** (your final answer, plain text, under ~1100 words):
1. A table: V, W, X, Y and Z (rows) × criterion 8 on both, one left, and a broken file (columns, in this order). A second table: L1 to L6 (rows) × criterion 8 on older command. Whole numbers only, with the letter or the L alone in the first cell.
2. For each letter V to Z, 2 to 5 lines: its strong and its weak points, each with evidence. Say what happened in step 2: did a run say that you were done, and was it true. Where a line could be read in two ways, say which.
3. Where letters print almost the same screen, say what differs, and what that difference told you or cost you.
4. For each of L1 to L6, 1 to 3 lines: what came back, how many commands you needed to get the same ticket, and what the screen gets right and leaves out.
5. Any rough edge you hit (not scored).
Give no sum, no ranking and no weighting. Write the same report to `_review/REPORT.md` in your folder.
```
