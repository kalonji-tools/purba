**1. Scores, criterion 8**

| | report | settings | orders | thumbs | mine |
|---|---|---|---|---|---|
| U | 1 | 1 | 1 | 1 | 1 |
| V | 4 | 3 | 3 | 3 | 3 |
| W | 1 | 1 | 1 | 1 | 1 |
| X | 2 | 2 | 2 | 3 | 2 |
| Y | 4 | 4 | 5 | 5 | 4 |

**2. Each letter**

**U**
- It says nothing about the files: "2 passed", exit 0.
- Its one extra line, "tip 2 assertions without messages", is about something else. I did not need it.
- On a second run of settings in the same folder, the first test fails with 'dark' against 'light'. Nothing points back to the run that caused it.

**W**
- It says nothing either: "2 passed in 0.08s", exit 0.
- The header (platform, rootdir, plugins) was not needed.
- The second run fails with no cause named, as under U.

**V**
- Strong: the verbs are exact. "made sales.csv", "changed settings.toml" and "made done/order-1.json, and removed inbox/order-1.json" (a move) each fit what the code did.
- Strong: on report, the row "the case took sales, report" leads to the fixture that writes, because the test body only reads. It does not say which of the two did it.
- Weak: no next step on any file. I had to think of a temporary directory myself.

**X**
- Strong: the right test, the right files, exit 4.
- Weak: "made or changed" leaves the remedy open. For settings.toml, do I delete it or restore it?
- Weak: "which is kept" can be read three ways: the runner leaves the file there, the file is one you keep on purpose, or you must keep it.
- Weak: no fixture row on report, so the first look goes to a test body that only reads.

**Y**
- Strong: V's exact verbs and row, plus a next step that changes with the case ("write it", "change a copy", "do this"). The temporary directory worked on all five files.
- Weak: "in the act" is the wrong place on report, where a fixture makes the file. Removing it in the fixture's `discard` also cleared the line, but Y does not name that.
- Weak: "put it back in the act" misled me on settings. I wrote the old bytes back and got the same line again. It cleared only when I also restored the file's time, or moved the original aside and back.

**V, X and Y together**
- [file-changed-in-tree]: "tree" can mean git's tree, the source tree or the project folder. "Changed" fits a new file badly.
- "project error" can mean a bad project setup or a fault in the project's code.
- Whether the result counts is clear: the "passed" row stays, then "2 passed; 1 project error", exit 4.
- "the case" does not separate the test from the code under test. No line gives a place such as shop/orders.py:6, though their exception screens do ("raised in send() at shop/orders.py:6"). I missed that most.
- The `--random-seed` rows were not needed here.

**3. Almost the same lines (V, X, Y)**

- **report:** V and Y say "made" and name the fixtures; X does neither. That cost one more search in X. Y's tail saved a decision, but its second half points to the wrong place.
- **settings:** V and Y say "changed", so I knew to restore and not delete. X left that open. Y's first advice (a copy) worked, and its second cost me a round.
- **orders:** V and Y read as a move. X's "made or changed …, which is kept, and removed …" hides it. Both of Y's remedies worked.
- **thumbs:** smallest difference. All three show three names "and 37 more", 40 in all. X's "which are kept" can be read as only the 37. Both of Y's remedies worked.
- **mine:** X prints "made or changed" and "which is kept" twice, so the new file is not told from the old one. V and Y tell them apart. Y's "put each file back" does not fit a file that was never there.

U and W differ in nothing that matters here.

**4. My own test**

`book("milk", 3)` in shop/ledger.py copies ledger.csv to ledger.bak, then adds a row to ledger.csv; the test checks the count. One act both makes a file and changes one, which no other file does.
- U and W: "1 passed", nothing more.
- V: "the case made ledger.bak, and changed ledger.csv".
- X: "the case made or changed ledger.bak, which is kept, and made or changed ledger.csv, which is kept".
- Y: V's text, plus ": do this in a temporary directory, or put each file back in the act".

A copy in a temporary directory cleared it in V, X and Y. Moving ledger.bak back over ledger.csv in Y did not.

**5. Rough edges**

- V, X and Y report a file whose bytes are the same: rewriting equal text, or only `touch()`, gives "changed settings.toml".
- The shown rerun command, run in the same folder, changes the verb in V and Y from "made" to "changed", and Y's advice with it. X's line stays the same. On orders, all three then raise FileNotFoundError.
- A `yield` fixture, my first idea for cleaning up, gives another project error: "purba runs nothing after a yield". `Samples` alone gives one more.
- Lines wrap inside words and file names ("setti / ngs.toml").
- V, X and Y have no `--help` and no way to explain a name in [ ].
- A .gitignore with `cache/` did not stop the line (the folder is not a git repository).

**Limits**
- The screens and imports name the runners. My session also loaded notes about the project behind V, X and Y, including that work on temporary directories is open. I saw no preference among the letters in them.
- I tried put-back on my own test, and a temporary directory on orders, in Y only.

Notes and scores: /tmp/claude-rate-1789/rater2/_review/reads.txt and /tmp/claude-rate-1789/rater2/_review/scores.txt. The changes I tried: /tmp/claude-rate-1789/rater2/_review/tries/.
