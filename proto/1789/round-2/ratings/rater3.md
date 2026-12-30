**1. Scores, criterion 8**

| | report | settings | orders | thumbs | drafts | mine |
|---|---|---|---|---|---|---|
| U | 3 | 2 | 3 | 4 | 2 | 3 |
| V | 1 | 1 | 2 | 1 | 2 | 1 |
| W | 4 | 3 | 3 | 4 | 3 | 3 |
| X | 1 | 1 | 2 | 1 | 2 | 1 |
| Y | 4 | 4 | 4 | 4 | 4 | 4 |

(r1 = first run, r2 = the same file again in the same folder.)

**2. Each letter**

**U**
- Strong: it names the file and the verb. "made done/order-1.json, and removed inbox/order-1.json" shows a move at once.
- Weak, settings: "or put it back in the act" sent me the wrong way. I wrote the same text back in the test, and the same line came again, with the same advice. It went away only when I also restored the file's old time (`shutil.copy2`).
- Weak, drafts: "the case removed drafts/old.txt" stops there, with no advice, in the case where a file is lost. I recreated the file in the test and got "changed drafts/old.txt … or put it back in the act".
- Two readings: "the act" can be the call in the test, the whole test body, or the code under test. In report, a fixture does the write, so "in the act" points away from it.

**W**
- Strong: one fix, and it worked in a fresh copy on all six files. It is the shortest to read.
- Weak: it never says that the folder is already damaged. I fixed the settings test and ran again in the same folder: no project error, but "expected 'light' reading 'dark'" stayed. Orders still raised FileNotFoundError. After the report fix, `sales.csv` stayed behind and no line said so.

**Y**
- Strong: it is the only one that treats the damage of now and the cause as two steps. I followed "put it back, then change a copy in a temporary directory" exactly for settings and drafts, and both were green in the same folder.
- Weak, r2 of report and thumbs: "put it back" and "put them back" have no meaning there. The files are leftovers of r1, so there is no earlier version.
- Two readings: "delete it, then write it in a temporary directory" can mean that I delete it now, or that the test should. I took the first on a second look.

**V**
- r1 is silent on every file, and both runs of report, thumbs and mine are silent.
- Settings r2 fails `test_the_theme_is_light_at_first`, which is not the test at fault, and names no file. I made the change it suggested (assert "dark"). r2 passed, but the fresh copy failed.
- Orders and drafts r2 give a usable trace to the line in `shop/`, but not the cause.
- Not needed: "tip 2 assertions without messages".

**X**
- The same silence and the same wrong turn as V on settings.
- Orders and drafts r2 show the call in the test and in `shop/`, but also the source of `pathlib`, which I did not need.

**U, W and Y together**
- **Name:** [file-changed-in-tree] is loose for a made or removed file. "Tree" can be the project folder or the git tree. I guessed the project folder.
- **Kind:** "project error" can read as "my project's configuration is wrong".
- **Whose fault:** "the case" blames the test. No line names the function that wrote the file, and I had to open `shop/` for it. "the case took sales, report" helped, because it made me suspect the fixture, rightly.
- **Does the result count:** "passed" plus "1 project error" suggests yes, but no words say so.
- **r2:** the settings failure is printed above the project error that explains it, and nothing joins the two. In orders and drafts r2, only "raised" shows, with no word on r1.
- **Not needed:** the long seed, printed on two lines.

**3. Where U, W and Y differ**

Only the text after the colon differs.
- **report:** U offers two ways out, W one, Y one plus "delete it". Y's extra words removed the leftover problem. U's second way worked, in the test body.
- **settings:** the largest difference. U's extra half cost me a failed fix. W left the theme test red without a reason. Y fixed both.
- **orders:** U's "put each file back in the act" worked (rename back). W left the order in `done/`. Y's "undo this" covers it.
- **thumbs:** U's "remove them in the act" worked, W is enough, and Y adds "delete them". In r2 all three talk of "copies" of files that are only leftovers.
- **drafts:** U says nothing, W gives the fix, Y gives the fix and the repair.
- **mine:** as orders.

V and X differ only in layout, and in more code on X's screen. That told me nothing more about the cause.

**4. My own test**

`note()` in `shop/log.py` starts a new log: it moves `log.txt` over `log.1.txt`, then writes a new `log.txt`. The test checks only that the new log has 1 line, so it passes in both runs, and r2 destroys the original log.
- U, W and Y r1: "the case made log.1.txt, and changed log.txt:", then U "do this in a temporary directory, or put each file back in the act", W "do this in a temporary directory", Y "undo this, then do it in a temporary directory".
- U, W and Y r2: "changed log.1.txt, log.txt". By then the old log is gone, so U's and Y's "put them back" comes too late. Only Y's r1 warned me in time.
- V and X: "1 passed" twice, while data was lost.
- U's move-back and the temporary directory (W, Y) both made the line go away.

**5. Rough edges**
- The line judges a file by more than its content. Settings r2 says "changed" although the text was "dark" before and after.
- After U's thumbs fix, an empty `cache/` stayed, and no line said so.
- Wrapping splits names: "sales.cs / v", "or / der-1.json". I could not search for them or copy them.
- No screen says how to mark a write as intended, for example a real cache.
- The shown rerun command works. For drafts it reruns into the FileNotFoundError, because the file is gone.
- `purba --help` answers "names no test; the nearest is test_orders.py…".

**Not checked, and limits**
- A safety check refused one command with an `rm` in a throwaway copy, so I did not delete a leftover by hand and run again. A fresh copy stands in for that state.
- I tried Y's "put it back" by hand only on settings and drafts, and W's fix in an already used folder only on report, settings and orders. For V and X I tried a change only on settings.
- This was not fully blind. Imports and screens show runner names, and my context held project notes that mention this feature. I scored from the screens and my tries only.
- `_review/reads.txt`, `_review/scores.txt` and `_review/screens/` are in /tmp/claude-rate-1789-b/rater3/. The original tests are back in place. Helper files of mine (`fixed/`, `orig/`, `samefolder.sh`, `test_settings2.py`) remain in some copies.
