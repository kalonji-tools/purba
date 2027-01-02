**1. Scores (criterion 8)**

| | invoices | labels | stock | mine |
|---|---|---|---|---|
| U | 4 | 4 | 4 | 3 |
| V | 2 | 1 | 1 | 1 |
| W | 2 | 1 | 1 | 1 |
| X | 3 | 3 | 4 | 3 |
| Y | 2 | 4 | 3 | 4 |

**2. Each letter**

**U**
- Strong: one line for one leak: "invoices/2026-001.txt, … and 57 more were made while …". The count is honest ("1 failed; 1 project error"), and every screen is 17 to 19 rows. Counts were the same on every run.
- Weak: the test list often rules out nobody. It named all 6 tests on invoices and all 10 on labels.
- Weak: "and 4 more" on mine hid a whole folder, `site/`. "Delete them" then refers to files I cannot see.

**V**
- Strong: "assert 95 == 90" and "where 95 = discount(100)" are clear.
- Weak: it says nothing about files. Labels, stock and mine end in "10 passed", "7 passed" and "6 passed", all with exit 0. I would have stopped there.
- Not needed: the platform and plugin header.

**W**
- Strong: "left: 95 / right: 90", with the file and line number.
- Weak: the same silence and exit 0 as V.
- Not needed: "10 assertions without messages (--tips to expand)". On a run that left 10 files behind, its only advice is about something else.

**X**
- Strong: a narrow group can name the culprit. The last invoices line names only `test_a_year_has_an_invoice_for_each_order`.
- Weak: the groups look meaningful but follow timing. Invoices gave 6 to 8 errors from run to run, and labels gave 4 or 5, for the same code.
- Two readings: "8 project errors" could be 8 faults or one fault in 8 parts. It was one.

**Y**
- Strong: every file is named in full, with its own short test list. On labels each file had 2 to 4 tests, always including the right one.
- Weak: invoices took 193 rows and said "60 project errors" for one leak. The real failure was about four windows up.
- Not needed: the same "delete it, then run with…" 60 times.

**U, X and Y together**
- The advice works. `--cases-at-once 1` named every guilty test on all four files and added the cure: "write them in a temporary directory".
- "… were removed: put them back" names no test and does not say why.
- On stock, the `sales.log` line leaves out `test_a_sale_of_a_jug`, which also writes to it.
- Two readings: "made while A, B, C ran" can mean all of them together, or any one of them.

**3. Lines that are almost the same (U, X, Y)**
- **Invoices:** the sentence is the same, but the grouping is 1, 6 to 8, or 60 lines.
  - U told me at once that it was one leak, but I picked the test by its name only.
  - X and Y usually proved the test in the last line. In one Y run that line named two tests.
  - X cost me comparing eight lists; Y cost scrolling.
- **Labels:** U's one line was true, as all ten tests are guilty. "To see which test made them" wrongly suggests one test.
  - X put `label-pot.txt` apart from fork, lid and tray for no reason in the code.
  - Y's 10 errors match the 10 found one at a time.
- **Stock:** U and X were word for word the same, with 3 lines for 3 kinds of change. Y split the shelf into five "shelf/old-N.txt was removed" lines. That added two file names and no test.
- **Mine:** U put the three `texts/` files in one line with all six tests, so two causes looked like one.
  - X and Y put `texts/en.txt` on its own line with two tests. That pointed to the second writer, but left out the first one, `test_three_languages_say_hello`.
  - Only Y showed the three `site/` files.

V and W differ only in how they show the failure. Neither led me to a file.

**4. My own test**

Six tests whose names do not give the files away: one moves four orders into `archive/`, one edits three texts, one makes three files under `site/`, and one edits `texts/en.txt` again. Two are harmless.
- U: 3 errors, 19 rows; `site/` hidden.
- V: "6 passed", exit 0.
- W: "6 passed", exit 0, plus the tip.
- X: 4 errors, 20 rows; `site/` hidden.
- Y: 14 errors, 47 rows; all files shown.

**5. Rough edges (not scored)**
- U, X and Y give two next steps that compete: the line's `--cases-at-once 1`, and the footer's "rerun …: purba @.purba/failed.q". The footer does not say to restore the files first.
  - I ran it without restoring. Stock then gained two false failures: "clear_old() == 5 … reading 0" and "raise_price("mug", 2) == 9 … reading 11".
  - It also said "changed label-mug.txt: put it back" for a file that the test itself had made. The right step there is to delete it.
- The full command with `--cases-at-once 1` is never printed; I had to put it together.
- Long lines break in the middle of a word at column 120 ("2026-003.t / xt"), which makes names hard to read and copy.
- I added `--tips` after W's test file and the screen did not change. I cannot say whether the script passed the flag on.

**Limits:** I repeated the invoices, labels and stock runs three more times for U, X and Y, but did not repeat V and W. My reads and scores are in `/tmp/claude-rate-1974/rater3/_review/reads.txt` and `/tmp/claude-rate-1974/rater3/_review/scores.txt`. I did not open `runners/`, but the screens of U, X and Y print the name `purba`, and V's prints `pytest`.
