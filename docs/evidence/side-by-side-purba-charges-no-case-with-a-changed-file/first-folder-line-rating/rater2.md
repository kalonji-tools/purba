**1. Scores, criterion 8**

| | invoices | labels | stock | mine |
|---|---|---|---|---|
| U | 2 | 4 | 3 | 3 |
| V | 3 | 3 | 4 | 3 |
| W | 4 | 3 | 4 | 2 |
| X | 2 | 1 | 1 | 1 |
| Y | 2 | 1 | 1 | 1 |

**2. Each letter**

**U**
- Strong: it names every file. On labels each line pairs by name with one suspect ("label-cup.txt … test_the_label_of_a_cup"), and "10 project errors" is the true number of tests.
- Weak: on invoices, one test gives "60 project errors" over about 187 rows. The discount failure scrolls far out of a 40-row window.
- Not needed: the same advice 60 times.
- Missing: "shelf/old-1.txt was removed: put it back" comes five times and never names a test.

**V**
- Strong: on invoices its last line often names the culprit alone: "043.txt … and 15 more were made while test_a_year_has_an_invoice_for_each_order ran" (4 of 6 runs). Everything fits in one window.
- Weak: the groups follow timing, not cause. Invoices gave 6 or 7 errors and labels 3 to 6, for the same code.
- Two readings: "label-fork.txt, label-tray.txt were made while…" reads as one test making both. It was two tests.

**W**
- Strong: on invoices, "2026-003.txt and 57 more were made" with "1 failed; 1 project error" is the right number of problems, in 14 rows.
- Weak: it lists all six tests as suspects and singles out none, though one test made every file.
- Two readings: on labels, "and 7 more were made while [all ten] ran" could be one test or ten. "See which test made them" points to one, which is wrong.

**X**
- Strong: the discount failure is clear: "where 95 = discount(100)", with file and line.
- Missing: any word about files. Labels and stock say "10 passed" and "7 passed", exit 0, while the project folder was changed.
- Not needed: platform and plugin versions.

**Y**
- Strong: "left: 95 / right: 90" with file and line.
- Missing: the same silence about files, exit 0.
- Not needed: "tip 5 assertions without messages (--tips to expand)". Adding `--tips` printed the same screen.

**U, V and W: what the next step did**
- `--cases-at-once 1` worked every time and was the same in all three. It names the exact test and the repair: "the case made label-mug.txt: delete it, then write it in a temporary directory".
- The printed "rerun … @.purba/failed.q" line misleads if nothing is put back first. Stock then showed two new failures ("clear_old() == 5 … reading 0"). Invoices and labels said "the case changed … put them back" about files that should be deleted. After a clean-up (tried on stock) it gave the right answer.

**3. Near-identical lines: U, V, W**

The wording is the same. Only the grouping differs: U prints one line per file, V one per identical suspect list, W one per kind of change.
- **Invoices:** U and V can show the lone suspect, but at the bottom. U costs about 170 extra rows and V about 15. W loses that clue but gets the count right. The serial run gives 1 error.
- **Labels:** U's count (10) matches the serial run. V's and W's do not, and "1 more" / "7 more" hide files I had to delete.
- **Stock:** V and W print the same three lines for three kinds of change. U prints seven. U does list all five removed files, which I needed to put them back; V and W say "and 2 more".
- **Stock, all three:** "sales.log … see which test made it" reads as one test, but three write to it. test_a_sale_of_a_jug was missing from the suspects on every screen I checked. The serial run names all three.
- **Mine:** see below.

X and Y differ only in layout. Neither cost me more than the other.

**4. My own test**

Six tests: one makes five menu files, one makes four receipts, one rewrites five shelf files, one renames prices.json to prices.bak, and two are clean. That is four problems.
- **U:** 16 errors in 57 rows. Every file is named, and the names point to the tests. The top scrolls out.
- **V:** 5 errors. "a-receipt-1.txt, a-receipt-2.txt, a-receipt-3.txt and 6 more" never mentions a menu file. prices.bak has its own line.
- **W:** 3 errors. "a-receipt-3.txt and 7 more" hides the menus and prices.bak, so three tests' files read as one test making ten receipts.
- **U, V and W:** "prices.json was removed" names no test, and nothing links it to prices.bak. The serial run does: "the case made prices.bak, and removed prices.json".
- **X and Y:** "6 passed", exit 0.

**5. Rough edges (not scored)**
- Lines wrap in the middle of test and file names ("test_the_la / bel_of_a_bowl"), which breaks searching and copying.
- No U, V or W screen shows how to list what "and N more" hides.
- `--cases-at-once 1` is given without the full command. `--help` answers "names no test; the nearest is test_mine.py", and two file names in one command give a usage error.
- My first version of the archive test, `assert archive_prices()`, was blocked in U, V and W by "[not-one-comparison]". I rewrote it. The counts above are from the second version.
- In that first run the summary said "15 project errors" but the rerun line said "14".

**Limits**
- The screens are not fully blind: U, V and W print "purba" and X prints "pytest". Background notes loaded into my session also name purba as the user's project. I did not open `runners/` or any notes file.
- The suspect lists depend on timing. I ran each given file six times under U, V and W, but only once under X, and once under Y apart from the `--tips` run.

Files: /tmp/claude-rate-1974/rater2/_review/reads.txt and /tmp/claude-rate-1974/rater2/_review/scores.txt
