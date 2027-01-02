**1. Criterion 8, what the line tells (1 to 5)**

| | invoices | labels | stock | site | packages | mine |
|---|---|---|---|---|---|---|
| U | 4 | 4 | 4 | 2 | 4 | 2 |
| V | 2 | 1 | 1 | 1 | 1 | 1 |
| W | 4 | 4 | 4 | 4 | 2 | 3 |
| X | 2 | 1 | 1 | 1 | 1 | 1 |
| Y | 3 | 3 | 4 | 2 | 3 | 2 |
| Z | 2 | 3 | 3 | 2 | 2 | 2 |

I gave no 5. In the parallel run, no screen says which test is at fault in a multi-file problem. That takes one more run.

**2. Each letter**

**U**: one line per kind of change (made, changed, removed).
- Strong: packages has two lines for two causes. invoices has one line for 60 files.
- Weak on site: "receipt-31.txt, receipt-32.txt, reports/week-7-1.csv and 18 more". The `site/` folder (14 of 21 files) is never named. I deleted only what was named. The next run then said "the case changed site/about/index.html…: put them back", which is the wrong cure for a file the test makes.
- It often lists every test in the file, so the list excludes nobody.
- "1 project error" on site can be read as one cause. There are four tests.

**V**
- Strong: on invoices it gives the file and line, "test_invoices.py:9".
- "- left: 95 / + right: 90" does not say which value was expected.
- Weak: it says nothing about files. The other five screens say "N passed", exit 0, with files left behind or removed.
- Not needed: "tip 5 assertions without messages".

**W**: one line per folder and kind of change.
- Strong: "57 more in invoices/" says what to delete. On site, its three lines match the receipts, the report and the pages.
- Weak on packages: one test writes one file into each of eight folders, so I got eight near-identical lines. "9 project errors" stands for 2 causes.

**X**
- Strong: "assert 95 == 90 / where 95 = discount(100)", with file and line. This was the clearest failed assert.
- Weak: silent about files everywhere, exit 0 on the other five.

**Y**: groups files by which tests were running at that moment.
- Strong: it narrows. The last invoices line names only test_a_year_has_an_invoice_for_each_order, which is the culprit.
- Weak: groups follow timing, not cause. "receipt-32.txt, site/about/team/style.css were made" joins two tests' files.
- The error count changed between runs of the same tests: invoices 6–8, labels 3–5, site 2–4, packages 4–5. It can be read as the number of problems, and it is not.

**Z**: one line per file.
- Strong: every file is named. On labels, 10 lines match 10 tests. Its last invoices line also names the culprit alone.
- Weak: invoices took 192 rows, so the failed assert is far above a 40-row window. site took 73 rows.
- "60 project errors" is one test.

**All of U, W, Y, Z**
- The advice "run with --cases-at-once 1" works. On the five given files, that second screen was the same in all four. It names each culprit and its files, and gives a cure ("write them in a temporary directory").
- The printed "rerun" command works too.
- Needed and not printed: the line number of the failed assert.
- "were removed" lines list no tests and do not say why.

**3. Where lines are almost the same**

- **invoices**: U says "and 57 more", W says "57 more in invoices/". The first three names already suggest the folder, so W saved me one look. Y and Z split the same files into 7 and 60 errors. They were the only ones to single out the culprit.
- **labels**: U and W are identical. The files are in the project root, and W does not say so. Y's groups look like four causes. Z pairs file and test by name.
- **stock**: U and Y are the same apart from which bystanders are listed. W adds "in shelf/". Z uses five lines for the shelf. In all four, the sales.log list leaves out test_a_sale_of_a_jug, which also writes that file. The one-at-a-time run does name it.
- **site**: this is the biggest difference. U hides a folder, W shows each folder, Y mixes them, and Z shows all 21 files.
- **packages**: the reverse. U's one schema.json line shows the pattern at once. W and Z are nearly the same, nine errors each. Y has five, and three of its lines hold one file each.
- **mine**: U hides, W shows, Y mixes, Z lists everything.
- **V and X**: they differ only on invoices, where X says where the 95 came from.

**4. My own test**

One test moves five files from `shelf/` to `archive/`, and one changes eight package.json files plus prices.json. Two tests write into the same folder `out/`, and two touch no files.

- **U**: 3 errors. "archive/old-3.txt and 8 more" never names `out/`, and "6 more changed" hides prices.json. I undid only what it named, and prices.json stayed changed. The one-at-a-time run did not name prices.json either.
- **V**: "6 passed".
- **W**: 12 errors, 46 rows. All places are named: packages, prices.json, shelf, archive, out. Eight lines are repeats, and the two `out/` tests share one line.
- **X**: "6 passed".
- **Y**: 8 errors, 33 rows. "archive/old-2.txt, archive/old-3.txt, out/cover-1.png" mixes two tests.
- **Z**: 25 errors, 76 rows. Everything is named, and one cause takes up to ten lines.

No letter linked the move's two halves in the parallel run. The one-at-a-time run did: "made archive/… and removed shelf/…: undo this".

**5. Rough edges**

- When the list holds one test, Y and Z still say "run with --cases-at-once 1 to see which test made it".
- Lines break mid-word at 120 columns ("2026-003.t / xt"), so names cannot be copied or searched.
- If you skip "put it back", the next run shows new failures, for example `raise_price("mug", 2)` reading 11 and not 9. No screen warns of this.
- "put it back" does not show the old content.
- The one-at-a-time run says "and 57 more" with no folder, in W too.
- U, W, Y and Z print the name purba, and X prints pytest. While looking for a command in V, I saw that V is oxitest. I did not open the runner files.
- The session I run in loaded the user's project notes, which mention purba and this issue. They state no preference between these screens, and I did not use them.
- I read each parallel screen in full once, plus a few repeats for Y. For the other repeats I compared only the error counts.

My notes are in /tmp/claude-rate-1974-2/rater3/_review/ (reads.txt, after.txt, scores.txt, out/).
