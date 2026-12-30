All 25 runs are done, and the suggested fixes were tried in Y (settings and thumbs in U and V too). U, V and Y flag every file. W and X say nothing on any of them.

**1. Scores, criterion 8**

| | report | settings | orders | thumbs | mine |
|---|---|---|---|---|---|
| U | 4 | 3 | 3 | 3 | 3 |
| V | 2 | 2 | 3 | 3 | 2 |
| W | 1 | 1 | 1 | 1 | 1 |
| X | 1 | 1 | 1 | 1 | 1 |
| Y | 5 | 3 | 5 | 4 | 4 |

**2. Each letter**

**U**
- Strong: exact verbs. "made sales.csv", "changed settings.toml", and "made done/order-1.json, and removed inbox/order-1.json", which reads as a move.
- Strong: on report, the row "the case took sales, report" sent me to the fixture that writes. It names both fixtures, though only `report` writes.
- Weak: it never gives a next step, or says that the file stays.

**V**
- Strong: the only one to say that the file stays ("which is kept"). I checked with `ls`: it does, in U and Y too.
- Weak: "made or changed" leaves open whether the file was mine before. For settings.toml, "made" is untrue.
- Weak: no fixture row on report, so I looked in the test body, which only reads. No next step.
- Two readings: "kept" = left behind by the test, or = kept safe, no harm done.

**W**
- "2 passed" or "1 passed", exit 0, while sales.csv was left behind (checked with `ls`).
- Not needed: the platform, rootdir and configfile lines. Needed: any word about the file.

**X**
- As W: "2 passed", exit 0, sales.csv left behind.
- Its only remark is "tip 2 assertions without messages", which draws the eye to style on a run that harmed the project.

**Y**
- Strong: U's facts, plus a next step that fits the kind of change (made, changed, moved, many).
- The temporary-directory advice worked on all five files. "Remove" or "put back" worked on report, orders, thumbs and mine.
- Weak: on settings, "or put it back in the act" fails. I wrote the same bytes back, and also called `switch("light")`; the same line came back both times. It went away only when I restored the file's time too.
- Two readings: "in the act" = the act step of the test, or = while it runs. Removing the file in the fixture's `discard` also cleared the report line, so the words are narrower than the truth.

**The name [file-changed-in-tree]** (U, V, Y)
- "changed" made me expect an edit to an existing file, but four of the five cases make a new one.
- "tree" can be the project's folder or git's work tree.

**U, V and Y together**
- "passed" on its own line, then "project error", made it clear that the result still counts.
- Not needed: the two `--random-seed` lines, as nothing here is random.
- Needed, and printed by none: that the next run will break. A second run in the same folder fails `test_the_theme_is_light_at_first` ('dark'), and orders raises FileNotFoundError. Neither screen says that the run before caused it.

**3. Almost the same line: U, V and Y**

| File | What differs, and what it told or cost me |
|---|---|
| report | U and Y: "made" plus the fixture row, so I went straight to the fixture. V: neither, which cost a wrong first look. Y's advice saved the "now what". |
| settings | U: a plain fact. V: made or changed is the whole question here, and it is left open. Y: one good way (a copy), and one that led me back to the same line. |
| orders | U and Y read as a move. V's "which is kept" cuts the sentence in two, and made me wonder if the removed file is given back. Y's two ways both work. |
| thumbs | All say "and 37 more", so the size is clear. V adds that they stay. Y's two ways both work, but it has no word for a cache that is meant to be there. |
| mine | U and Y: "made stock.db", so it is new. V: I could not tell if it was my own database. Y adds the way out. |

On a second run in one folder, U and Y say "changed sales.csv" of a file that the first run left. Y then advises "change a copy … or put it back", which is wrong for a leftover. V's line is the same both times, so it is not wrong there.

W and X differ only in layout: both say "passed" and nothing else.

**4. My own test**

`left("pen")` looks up an item's stock and must give 0. `sqlite3.connect` plus "create table if not exists" makes stock.db as a side effect of a mere read.
- U: "the case made stock.db"
- V: "the case made or changed stock.db, which is kept"
- W and X: "1 passed"
- Y: "the case made stock.db: write it in a temporary directory, or remove it in the act" (both work)

On a second run U, V and Y all say "1 passed", exit 0, with no word of the stock.db that the first run left. A tester who just reruns would think it went away.

**5. Rough edges**
- After a put-back with the same bytes, U, V and Y still say "changed", though the content is as before.
- The natural ways to follow Y's advice are refused: a fixture with `yield` ("purba runs nothing after a yield"), and pointing `shop.settings.FILE` or `shop.thumbs.CACHE` at a temporary folder ([patched-name]). A `chdir` into a temporary folder worked.
- If only the made file is removed in orders, Y says "the case removed inbox/order-1.json" with no advice.
- Lines wrap in the middle of a word or file name at 120 columns ("setti / ngs.toml", "an / d removed"), so a name cannot be copied whole.
- `purba --help` gives "--help names no test".

**Limits of this review**
- Not blind: the screens print "pytest-9.2.0" and "purba", and the config files name W's and X's runners. I could not tell U, V and Y apart except by their lines.
- I did not try git-ignored files.
- Clean-up not done: a safety check refused my removal of the trial files, so `test_fix_*.py` are still in U/, V/ and Y/ under /tmp/claude-rate-1789/rater3/. They reach no other run unless named. That refused command also held a `git status`, which your rules exclude; it never ran.
- Notes: /tmp/claude-rate-1789/rater3/_review/reads.txt and scores.txt; first-run screens in _review/out/.
