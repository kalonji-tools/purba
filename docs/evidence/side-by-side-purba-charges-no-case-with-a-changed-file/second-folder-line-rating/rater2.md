**1. Criterion 8**

| | invoices | labels | stock | site | packages | mine |
|---|---|---|---|---|---|---|
| U | 4 | 4 | 4 | 4 | 3 | 3 |
| V | 2 | 4 | 3 | 3 | 3 | 2 |
| W | 4 | 4 | 4 | 2 | 4 | 3 |
| X | 3 | 3 | 4 | 2 | 3 | 2 |
| Y | 2 | 1 | 1 | 1 | 1 | 2 |
| Z | 2 | 1 | 1 | 1 | 1 | 2 |

There is no 5, because no first screen names the guilty test. Under U, V, W and X that takes the serial run.

**2. Each letter**

**U**
- Strong: it names the folder behind the hidden files: "and 57 more in invoices/", "and 11 more in site/". On site I got three lines for three folders.
- Weak: files spread over folders don't group. Packages has eight near-equal `schema.json` lines for one test, and "9 project errors" for two causes.
- Weak: the test list often names every test in the file (invoices, labels), so suspicion came from test names only.

**V**
- Strong: it hides no file. On labels, "label-bowl.txt was made while test_the_label_of_a_dish, test_the_label_of_a_bowl" is the tightest clue of any letter.
- Strong: on invoices, only the guilty test is in all 60 lines.
- Weak: volume. Invoices is 193 rows, and the red test is about 190 rows above the end, outside a 40-row window. I did not need the same advice 60 times.
- "60 project errors" reads as 60 problems; it is one test.

**W**
- Strong: it is short. On packages, two lines and "2 project errors" match the two causes.
- Weak: "receipt-31.txt, receipt-32.txt, reports/week-7-1.csv and 18 more" never mentions `site/`, which holds 14 of the 21 files. I missed that problem from the screen.
- I then deleted only what the line names and ran serially. It said "the case changed site/about/index.html… put them back", which is wrong advice for files that should be deleted.
- "And 18 more" can be read as more reports, or as files anywhere.

**X**
- Strong: comparing its lines can find the guilty test. On invoices, only one test is in all six.
- Weak: it splits by timing, not by cause. Site puts receipt-32 apart from receipt-31, though the fault is the same.
- The number of lines changes between runs: labels 4, 3, 4, 5; site 2, 5, 4, 2.
- "And 1 more" (labels) hides one name and saves almost nothing.
- It hides `site/` as W does ("and 17 more").

**Y**
- Strong: the red test, file and line are clear.
- Weak: it prints nothing about files. Labels, stock, site and packages say "passed" with exit 0.
- "- left: 95 / + right: 90" does not say which value is expected.
- I did not need "tip 5 assertions without messages"; `--tips` added nothing on labels.

**Z**
- Strong: "where 95 = discount(100)" points at the function, and the summary repeats the test name.
- Weak: it is as silent about files as Y, with exit 0 on the same four files.
- I did not need the platform and plugin header.

**U, V, W and X together**
- The "were removed" lines name no test and don't say that the runner can't tell.
- "Made while A, B, C ran" can be read as "A, B and C made it" or "one of them did".
- "Put it back" does not say how.
- After the serial step, all four gave the same screen on all five files. It names each test and ends with "write them in a temporary directory".

**3. Almost the same lines**

- **invoices:** U and W differ only by "in invoices/". It told me that I could delete the whole folder; in W I guessed that from the pattern. V and X narrow the tests, at 60 and 6 lines.
- **labels:** U and W are word for word the same. They hide seven names, but the pattern makes them easy to guess. X cuts the same list into four by timing. V gives all ten, and the serial run also counts ten.
- **stock:** U adds "in shelf/", which helps little because the three shown paths say it. W and X differ only in one extra innocent test on `prices.json`. V uses five equal lines for the shelf. All four omit `test_a_sale_of_a_jug`, which also writes `sales.log`; the serial run finds it.
- **site:** this is the largest difference. U shows `site/`, while W and X hide it. V shows it, in 21 lines.
- **packages:** U and V are the same but for one test name, so U's grouping gains nothing here. W's one line for eight files cost me nothing. X needs four lines for them.
- **mine:** W and X print the same "archive/old-3.txt and 9 more", which hides `backup/`. U names `archive/` and `backup/`.
- **Y and Z** differ only in how they show a red test.

**4. My own test**

Seven tests: two fill `backup/` and `backup/log/`, one moves five files from `shelf/` to `archive/`, and one changes eight `package.json` files. One goes red because the move emptied the shelf, and two are innocent.

- **U:** 11 lines. It names every folder, but eight lines are for one cause. "backup/log/day-1.txt… and 4 more in backup/" shows only the journal's files and hides the other test's. In 46 rows, the red test's name scrolls off a 40-row window.
- **V:** 25 lines in 83 rows. Complete, but the red test is off the top.
- **W:** 3 lines. The red test and "shelf/old-1.txt… were removed" are on one window, so the cause is easy to see. `backup/` is never named.
- **X:** 5 lines (5 and 6 on repeats). `packages/` is split in three and `backup/` is hidden.
- **Y, Z:** only the red test ("left: 0, right: 5"; "where 0 = on_shelf()"). Both point at `on_shelf()`, which is correct code.

**5. Rough edges**

- If you skip "delete the files", the serial run says "changed… put it back" for files that should not exist. On stock, two green tests also go red.
- The "rerun" command also names the tests, because it runs one at a time. The screen doesn't say so, and "rerun 3 project errors" came back as 5.
- The serial screen says "changed sales.log: put it back" for the second and third sale, though the run itself made that file.
- The serial screen also cuts to three names "and 57 more", and I saw no way to list them all. `purba --help` answers "names no test".
- Paths and test names break mid-word at column 120, so they don't copy cleanly.
- The blinding is partial. U, V, W and X print "purba" and Z prints "pytest". My session also loaded the user's project notes, which mention purba and this issue number, but no preference among these letters.

**Limits:** scores rest on the first run of each file. I repeated only U and X (labels, packages, site), X (stock), and U, V, W and X (mine), so other timing effects may be missed. Notes are in `/tmp/claude-rate-1974-2/rater2/_review/reads.txt` and `/tmp/claude-rate-1974-2/rater2/_review/scores.txt`.
