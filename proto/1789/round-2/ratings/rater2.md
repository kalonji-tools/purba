**1. Scores, criterion 8**

| | report | settings | orders | thumbs | drafts | mine |
|---|---|---|---|---|---|---|
| U | 4 | 5 | 4 | 4 | 4 | 4 |
| V | 3 | 4 | 3 | 3 | 3 | 3 |
| W | 3 | 3 | 3 | 3 | 2 | 3 |
| X | 1 | 2 | 2 | 1 | 2 | 1 |
| Y | 1 | 2 | 2 | 1 | 2 | 1 |

W, X and Y tie on drafts only by rounding: W does name the cause on run 1.

**2. Each letter**

**U**
- Strong: it separates the repair now from the repair for good: "delete it, then write it in a temporary directory". On settings, "put it back" also repairs the theme test that fails on run 2.
- Weak: on run 2 of report, thumbs and mine it says "put it back" / "put them back" about files that run 1 left. Those should be deleted.
- Two readings: "put it back, then change a copy" can be a one-time repair by hand, or steps for the test's code. "undo this" can mean "undo your edit".

**V**
- Strong: the shortest line, with one clear act: "write it in a temporary directory".
- Weak: it never says the project is still altered. I followed it on settings, and the theme test still failed ('dark'). On drafts, the repaired test raised FileNotFoundError. On report, `sales.csv` stayed, with no word about it.
- Run 2, "change a copy", treats a stray file as a real project file.

**W**
- Strong: a second way out. It worked on orders (rename back), and on report and thumbs (remove) in a clean folder.
- Weak: "or put it back in the act" failed on settings. I added `switch("light")`, and the same line came back. Only a copy that keeps the file's time (`copy2`) was accepted.
- Weak: drafts stops at "the case removed drafts/old.txt", with no next step. I put the file back with `write_bytes` and got "changed drafts/old.txt: … or put it back in the act", which I had just done.
- After run 1 of report, the "remove it in the act" repair gave one bare "the case removed sales.csv".
- Two readings: "in the act" is the call under test, or "caught in the act". The screen does not define it.

**U, V and W together**
- Good: all name the file, what happened to it and the case. "passed" stays visible beside the problem.
- Needed, not printed:
  - The line of `shop/` that wrote the file. A raise does get this: "raised in send() at shop/orders.py:6".
  - How to get a temporary directory.
  - On run 2 of orders and drafts, any link to run 1.
- The row "the case took sales, report" helps, but it does not say which of the two did it. `sales` is innocent.
- Not needed: the "--random-seed … repeats any random values" row.
- [file-changed-in-tree]: "tree" can be the source folder or git's tree. "changed" covers made and removed in the name, but only rewritten in the line.
- "project error" can read as a fault in the project's setup.

**X**
- Run 1 prints "passed" with exit 0 on every file. Report, thumbs and mine stay silent on run 2 too.
- Settings run 2, "assert 'dark' == 'light'", blames the innocent test.
- Orders and drafts run 2 show the shop line, but under a screen of library source. I put the order back by hand: one green run, then the same failure.

**Y**
- As silent as X on run 1. The run 2 trace is shorter and reaches `shop/orders.py:6`, but a library path stands on top.
- "tip 2 assertions without messages" was not needed, and points away from the problem.

**3. Almost the same lines: U, V and W differ only after the colon**

- **report:** U adds "delete it, then". That saved me a stray file, which V and W do not mention. On run 2 all three mislead.
- **settings:** U's "put it back, then" repaired both problems. V's lack of it cost me a second search. W has the words "put it back", but as a code change, and that cost me a failed repair.
- **orders:** U "undo this, then do it", V "do this", W "do this …, or put each file back in the act". Only U says the order is still in `done/`. W's second way works. "Put back" is odd for a file that was made.
- **thumbs:** U "delete them, then write them". V and W leave 40 files unmentioned. All count correctly ("and 37 more").
- **drafts:** U gives both steps. V gives one, and without the restore the test raises. W gives none.
- **mine:** as orders on run 1, as thumbs on run 2.

X and Y differ only in layout. That told me nothing more on any file.

**4. My own test**

`rotate()` turns a log over: it renames `shop.log` to `shop.log.1`, writes a new empty `shop.log`, and removes `shop.log.2`. The test checks only the returned name, so it passes on both runs.

- U, V and W, run 1: "the case made logs/shop.log.1, and changed logs/shop.log, and removed logs/shop.log.2". All correct. The endings were "undo this, then do it in a temporary directory" (U), "do this in a temporary directory" (V), and V's plus "or put each file back in the act" (W).
- U, V and W, run 2: "changed logs/shop.log, logs/shop.log.1", with U's "put them back" wrong for the second file.
- X and Y: "1 passed", both runs.

I did not try a repair on this one.

**5. Rough edges**

- The rerun command, typed as shown after orders, raises FileNotFoundError and does not repeat the project error.
- Lines wrap inside paths ("sales.cs|v"), so a path cannot be copied whole.
- A fixture that yields a temporary directory was refused in U: "purba runs nothing after a yield". The message was clear, but this is the first repair many testers will try.
- `purba --help` answers "--help names no test".
- The test files import their runner by name, so the letters were not fully hidden from me.
- One of my commands was refused by a safety check because it removed a scratch file. I ran it again without the removal.

**Not checked:** repairs in Y; in X only the by-hand restore. My `test_fix_*.py` files are still in U, V and W. Notes and scores: `/tmp/claude-rate-1789-b/rater2/_review/reads.txt` and `/tmp/claude-rate-1789-b/rater2/_review/scores.txt`.
