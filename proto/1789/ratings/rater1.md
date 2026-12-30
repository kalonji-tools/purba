All runs were done under all five letters. I tried fixes for every test file.

**1. Scores, criterion 8**

| | report | settings | orders | thumbs | mine |
|---|---|---|---|---|---|
| U | 1 | 1 | 1 | 1 | 1 |
| V | 1 | 1 | 1 | 1 | 1 |
| W | 5 | 3 | 4 | 4 | 4 |
| X | 2 | 2 | 2 | 2 | 2 |
| Y | 4 | 3 | 3 | 3 | 3 |

**2. Each letter**

**U**
- It prints only "2 passed" or "1 passed", exit 0, and nothing about any file.
- Not needed: "tip 2 assertions without messages".
- Cost: a second run in the same folder fails with "left: 'dark'". It blames `test_the_theme_is_light_at_first`, not the test that wrote the file. Orders then gives FileNotFoundError.

**V**
- Same silence: "2 passed in 0.08s", exit 0. The second run fails in the same two places.
- Not needed: the platform and rootdir header.

**W**
- Strong: it says what happened and gives two next steps. Example: "the case made sales.csv: write it in a temporary directory, or remove it in the act". On report, the row "the case took sales, report" led me to the right fixture.
- Strong: the advice fits the event (write it / change a copy / do this / put each file back).
- Weak, settings: "put it back in the act" sent me the wrong way. I wrote the old text back, then tried `switch("light")`. The write-back left a byte-identical file (checked with `cmp`), and the same line came back both times. Only `shutil.copy2`, which also restores the file's time, cleared it.
- Two readings: "the act" can mean the whole test or the part before the assert. Only the second works; an unlink after the assert is refused by another rule.

**X**
- Strong: the file names are right, and it alone says the file stays.
- Weak: "made or changed sales.csv" does not say which, so I had to look at the disk. There is no next step. On report it does not name the fixtures.
- "which is kept" can be read three ways: left on disk (true), saved for you, or kept safe and unchanged. On settings the last reading is the opposite of the truth.

**Y**
- Strong: exact and short, with "made", "changed" or "removed" always right on a first run. "made done/order-1.json, and removed inbox/order-1.json" reads at once as a move. Report has the same fixture row as W.
- Weak: no next step on any file.

**W, X and Y together**
- Needed, not printed: which code wrote the file (`write_report`, `switch`, `send`, `draw`), and that the next run starts from the changed files.
- The name [file-changed-in-tree] reads as "changed" even when the file is new. "Tree" can mean the git tree or the project folder.
- "project error" can be read as bad project setup, when the fault is in the test or its code.
- "passed" plus "1 project error" and exit 4 did tell me that the result counts but the run is red.
- Not needed: the two seed lines, since nothing here is random.

**3. Almost the same line: W, X, Y**

Y's line is W's line without the advice. X has "made or changed" and "which is kept", and no fixture row.

- **report:** The row in W and Y pointed at the `report` fixture. In X I had to open the test to find it. Both of W's fixes worked: a temporary directory, and an unlink before the assert.
- **settings:** W and Y say "changed", so I knew an existing file was edited. X left that open. W's extra text gave one good fix (a copy) and one that failed, so it helped and cost me about equally.
- **orders:** W and Y show a move. X's "made or changed …, which is kept, and removed …" hides it. W's two fixes both worked.
- **thumbs:** All three cap the list well ("and 37 more"). W and Y say the 40 files are new; X does not. Removing `cache/` in the act worked, and so did a temporary directory.
- **mine:** "made shop.db" (W, Y) told me that a read creates the file. X's "made or changed" did not.

Fixes that made the line go away:
- report, orders, thumbs: in W.
- settings: on a copy, in W, X and Y.
- thumbs: also in Y.
- mine: in Y.

**4. My own test**

`count()` in `shop/customers.py` only reads the number of customers, but `sqlite3.connect("shop.db")` creates the file.
The test asserts `got == 0` and passes. The fix is `count(":memory:")`.

- U: "1 passed".
- V: "1 passed in 0.08s".
- W: "the case made shop.db: write it in a temporary directory, or remove it in the act".
- X: "the case made or changed shop.db, which is kept".
- Y: "the case made shop.db".

**5. Rough edges (not scored), W, X and Y unless named**

- **The rerun command:** on orders, `purba @.purba/failed.q …` gives FileNotFoundError instead of the project error, because the first run moved the file. Nothing warns of this.
- **Leftover files on a second run:** W and Y say "changed sales.csv" although the bytes are the same. W then advises "change a copy … or put it back", when the leftover should be deleted. The leftover `shop.db` gets no line at all.
- **Following "temporary directory":** a `yield` fixture and a hand-patched `settings.FILE` are both refused by other rules. What worked was `tempfile.mkdtemp()` with a path argument or `os.chdir`. No screen hints at that.
- **Wrapping:** lines break inside words at 120 columns ("setti / ngs.toml", "order / -1.json"), so a file name cannot be copied whole.
- **Blinding:** V's header names its runner, and so do the imports and `pyproject.toml` in each copy, so the letters are not blind.

**Not checked:** a deliberate, allowed write (such as a wanted cache), and files that git ignores. Notes and scores are in `/tmp/claude-rate-1789/rater1/_review/` (`reads.txt`, `scores.txt`, `fix/`).
