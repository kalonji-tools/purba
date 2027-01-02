All five letters ran on all four files. The scores are for the first screen a tester sees. I also followed the commands that the screens name.

**1. Scores, criterion 8**

| | invoices | labels | stock | mine |
|---|---|---|---|---|
| U | 4 | 4 | 4 | 2 |
| V | 3 | 3 | 4 | 3 |
| W | 2 | 1 | 1 | 1 |
| X | 2 | 3 | 3 | 3 |
| Y | 2 | 1 | 1 | 1 |

What the code does:
- **invoices**: `discount()` is wrong, and one test writes 60 files.
- **labels**: one shared function writes a file in each of the 10 tests.
- **stock**: three causes, spread over five tests.

**2. Each letter**

**U**
- Strong: one line for each kind of change. "invoices/2026-001.txt, … and 57 more were made" with "1 failed, 1 project error" gives the true count, and the discount failure stays in view (17 rows). Counts were the same in four runs.
- Weak: on invoices it lists all 6 tests, so it narrows nothing. I picked the right test by its name only.
- Weak: on mine it joined the files of three tests: "archive/old-1.txt, archive/old-2.txt, archive/old-3.txt and 15 more". `backup/` and `reports/` appear nowhere on the screen.

**V**
- Strong: shorter test lists. On invoices, the last line named only the right test in 3 of 4 runs.
- Weak: it splits one cause by timing, so the count is not a count of problems and it moves. Over four runs, invoices gave 6, 6, 7, 8 errors, and labels gave 3, 4, 5, 5.
- Not needed: the five or more near-equal invoice lines before the useful last one.

**X**
- Strong: it names every file, so nothing hides behind "N more". On labels, the file name plus 2-5 tests gives the pair.
- Weak: length. Invoices takes 191 rows with "60 project errors", and the discount failure is far above the 40-row window. Mine takes 86 rows, labels 43.
- Not needed: the same advice repeated 60 times.

**W**
- Strong: a clear failure block for discount, "left: 95 / right: 90", with path and line.
- Weak: nothing about files. Labels, stock and mine say only "passed", exit 0.
- Not needed: "tip 10 assertions without messages". `--tips` lists line numbers and nothing about files.

**Y**
- Strong: "where 95 = discount(100)" and "test_invoices.py:9".
- Weak: the same silence, "10 passed in 0.23s", exit 0.
- For both W and Y, a second stock run in the same folder fails two tests ("assert 0 == 5", "assert 11 == 9") with no hint that the first run caused it.

**Lines that can be read in two ways (U, V, X)**
- "…were made while test_a, test_b ran: delete them": "them" can mean the tests.
- "N project errors": can be read as N problems. It counts lines.
- "put it back": does not say what the old content was.

**Needed, but not printed (U, V, X)**
- "shelf/old-1.txt … were removed:" names no test.
- The `sales.log` line leaves out the jug test, which also writes to it. A run with `--cases-at-once 1` shows it.

**3. Where U, V and X print almost the same line**

The wording is the same. The difference is how files are grouped: U by kind of change, V by kind plus the same set of tests, X not at all.

- **invoices** (1 / 6 / 60 lines): U gave the right count but no narrowing. V gave the right test at the cost of a wrong count. X also names the right test alone in its last two lines, but buries the real failure.
- **labels** (1 / 3 / 10 lines): U reads as one shared cause, which is right, but 7 file names are hidden. V's groups mean nothing in the code. X's 10 equals the number of tests to fix.
- **stock** (3 / 3 / 7 lines): U and V are the same. X repeats the shelf line five times and gains only two file names.
- **mine** (3 / 6 / 28 lines): U hid two folders. V named all three, but joined "archive/old-1.txt, reports/day-7.txt" from two tests and split `archive/` over three lines. X hid nothing, and its order by folder showed the causes.

W and Y differ only on invoices. Y says where 95 came from; W lays the two values out more clearly.

**4. My own test**

Six tests: one writes 7 files to `reports/`, one writes 6 to `backup/`, one changes 5 in `catalog/`, and one moves 5 from `shelf/` to `archive/`. Two change nothing. All overlap in time.

- U: 3 errors, two folders unseen.
- V: 6 errors, all folders named, groups mixed.
- X: 28 errors, all files named.
- W and Y: "6 passed".

My first version broke an unrelated rule in U, V and X (`[computed-expected]`). I changed that one test to a literal and ran all letters again. The scores use the second version. In the first version, V joined 17 files in the `archive/` line and named only `reports/day-7.txt` apart, so `backup/` was hidden there too. V's gain over U on mine depends on timing.

**5. Rough edges (not scored)**

- **The runner seems to know more than it prints.** After a parallel run of invoices, stock or mine, `.purba/failed.q` held only the tests at fault under U, V and X, including the jug test. The screen lists innocent tests beside them.
- **There are two next steps on one screen.** The line says `--cases-at-once 1`, and the end says `rerun …: purba @.purba/failed.q --random-seed N`. Under U (all four files) and V (labels, mine), the rerun line alone also gave one line for each test at fault. No line says so.
- `--cases-at-once 1` works well. U, V and X gave the same per-test lines there, with a fix: "delete them, then write them in a temporary directory". That run also shortens to "and 57 more".
- If you skip the clean-up on stock, the next run adds two false failures. If you delete only the files that U names, the next run still finds the right tests, but says "put them back" for files that should be deleted.

**Not checked:** the rerun line under X, and repeat runs of X, W and Y for changing counts.

Files: `/tmp/claude-rate-1974/rater1/_review/reads.txt`, `/tmp/claude-rate-1974/rater1/_review/scores.txt`, and the saved screens in the same folder.
