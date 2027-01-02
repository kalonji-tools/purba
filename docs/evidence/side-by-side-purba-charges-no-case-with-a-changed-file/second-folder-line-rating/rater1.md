**1. Scores, criterion 8**

| | invoices | labels | stock | site | packages | mine |
|---|---|---|---|---|---|---|
| U | 2 | 3 | 3 | 3 | 3 | 3 |
| V | 3 | 3 | 4 | 2 | 3 | 3 |
| W | 4 | 4 | 4 | 4 | 3 | 4 |
| X | 2 | 1 | 1 | 1 | 1 | 1 |
| Y | 2 | 1 | 1 | 1 | 1 | 1 |
| Z | 4 | 4 | 4 | 2 | 4 | 3 |

What the tests really do:
- **invoices:** one wrong discount, and one test that makes 60 files.
- **labels:** ten tests, one file each.
- **stock:** five tests.
- **site:** four tests.
- **packages:** two tests.

**2. Each letter**

**U** (one line per file)
- Strong: it names every file. On labels, `label-mug.txt` pairs with `test_the_label_of_a_mug`, and the count of 10 is right.
- Weak: it repeats itself. Invoices prints "60 project errors" on 192 rows for one test. The failed assert is about 150 rows up, outside a 40-row window.
- The invoices suspect is clear only on the last line, where 2026-060.txt lists one test.
- Not needed: the same advice 60 times.

**V** (one line per set of tests that ran at that time)
- Strong: on invoices, its last line names only the guilty test. On site, `receipt-32.txt` had two suspects in the first run.
- Weak: the groups follow time, not cause. One test's 60 files became 6 or 7 lines.
- On site, "receipt-31.txt, reports/week-7-1.csv, reports/week-7-2.csv and 17 more" mixes three tests and never names `site/`.
- Can be read two ways: a separate line looks like a separate problem. Repeat runs gave 2 to 4 lines on site and 4 or 5 on labels.

**W** (one line per folder)
- Strong: site has three lines, for receipts, "2 more in reports/" and "11 more in site/". Each folder points to a test by name.
- Weak: on packages it prints "9 project errors" for two tests, because each `schema.json` is in its own folder.
- Can be read two ways: `site/about/team/` is folded into `site/`, but `packages/cart/` is not folded into `packages/`. The screen does not say why.

**X**
- Strong: on invoices it gives "test_invoices.py:9", left 95, right 90.
- Weak: it says nothing about files. "7 passed" on stock, exit 0, reads as "all is well".
- Not needed: "5 assertions without messages".

**Y**
- Strong: it has the fullest assert, with the source line, "where 95 = discount(100)" and file:line.
- Weak: it is silent on files, exit 0, as X is.

**Z** (one line per kind of harm)
- Strong: on packages it prints two lines for two tests. Invoices fits on 17 rows with the failed assert in view.
- Weak: on site it prints "receipt-31.txt, receipt-32.txt, reports/week-7-1.csv and 18 more" and "1 project error". That is four tests, and `site/` (14 files) is never named.

**All of U, V, W and Z**
- Needed, not printed: a list of tests for removed files. The line is only "was removed: put it back".
- They print no file:line for the assert, and no place in `shop/` that writes the files.

**3. Lines that are almost the same**

- **invoices:** W adds "in invoices/" to Z's line. That told me nothing new, because the three names already show the folder. Both list all six tests, so neither narrows. U and V do narrow, but they cost 192 and 31 rows against 17.
- **labels:** W and Z are identical apart from the seed. All ten listed tests are guilty, so the list is exact, but "1 project error" hides that. V's "and 1 more" hides one name (pan, then tray) and saves no room.
- **stock:** V, W and Z differ only in "in shelf/", which was no help. U spends five lines on the shelf. In all four, `sales.log` says "which test made it", but three tests write it. `test_a_sale_of_a_jug` was not listed on the screens that I read in full.
- **site:** this is where the forms differ most. W's folders led me to three of the four tests by name, and the receipts line to both receipt tests. Z and V hid the largest group. U shows it, but on 73 rows.
- **packages:** U and W are the same nine lines. V has four, with `stock/schema.json` alone only because of timing. Z has two. None narrows: the guilty test is one of two to five.
- **X and Y:** the same silence on files. They differ only on invoices, where Y also shows the source and the call.

**4. My own test**

One test moves five files from `shelf/` to `archive/2026/`. One changes five `package.json` files, two share `thumbs/`, and one removes a package. Two are clean, and one of those makes and deletes its own draft.

- **U:** 24 lines on 77 rows. All correct, hard to scan.
- **V:** 4 lines. Six thumbs are hidden in "archive/… and 8 more"; a second line names the other two.
- **W:** 9 lines. Archive, thumbs, shelf and the removed package are each apart, but `package.json` takes five lines.
- **Z:** 3 lines. `thumbs/` is never named ("and 10 more"). The removed package and the shelf share one line.
- **X, Y:** "7 passed".
- No letter linked "removed from shelf" with "made in archive". The one-at-a-time run did: "the case made … and removed …".
- No letter reported the draft file, which is right, but its test was still listed as a suspect.

**5. Rough edges**

- **The named command works.** `--cases-at-once 1` in a fresh folder gave the exact test every time, with the same wording under U, V, W and Z. It also gives the real repair, "write them in a temporary directory", which the first screen leaves out.
- **The rerun line is a trap.** Pasted with the files still there, stock showed two new false failures ("assert clear_old() == 5", reading 0). Invoices then said "changed … put them back" about files that the run itself had made. The rerun line does not say to clean up first.
- **The runner seems to know more than it prints.** `.purba/failed.q` held only the guilty tests wherever I looked (U, V, W, Z), while the screen listed up to ten suspects.
- **"Put it back" gives no way to do it,** and does not show the old content.
- **Long lines break inside words,** for example "test_the_la / bel_of_a_bowl", so a test name cannot be found or copied whole.
- **My first draft had `assert drop("users")`.** U, V, W and Z refused it with [not-one-comparison], and X and Y ran it. I changed it to a comparison, and the results in part 4 are from that form.

Not checked: why `failed.q` is exact. I read only some of the repeat runs in full; for the others I compared line counts.

Notes are in /tmp/claude-rate-1974-2/rater1/_review/reads.txt and /tmp/claude-rate-1974-2/rater1/_review/scores.txt, and the screens are in /tmp/claude-rate-1974-2/rater1/_review/screens/.
