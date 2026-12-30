My scale: 1 = the screen tells none of "what is wrong / whose fault / what next". 2 = one of them. 3 = two, or a next step that cannot work as written. 4 = all three, with a flaw. 5 = all three, nothing to guess.

**1. Criterion 8**

| | vault (STAYS) | export (STAYS) | report (STAYS) | report (ASSERT) | ledger (ASSERT) | mine (STAYS) | mine (ASSERT) |
|---|---|---|---|---|---|---|---|
| U | 3 | 3 | 3 | 4 | 4 | 3 | 4 |
| V | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| W | 4 | 3 | 3 | 2 | 2 | 4 | 2 |
| X | 2 | 2 | 2 | 3 | 3 | 2 | 3 |
| Y | 1 | 1 | 1 | 1 | 1 | 1 | 1 |

**2. Per letter**

**U**
- STAYS: "the case left vault/key in its temporary directory" says what is wrong and puts it on the test's side. It gives no next step.
- ASSERT: "purba read assert … alone, and cannot undo what that did to html/page" blames the assert. "change it in the act" is the right move: it cleared ledger completely.
- Weak: the name [reading-not-undone] says little alone; "reading" could be reading a file.
- Two readings: "it" can be html/page, the assert or the permission.

**V**
- Prints "1 passed", exit 0, on every file. It says nothing about the folder or the assert, also after five runs in one temporary folder.

**W**
- STAYS: U's line plus "let the test make it removable before it ends". This is the only STAYS line with a next step. On vault and mine, a chmod on the folder before the assert cleared it.
- Weak: "before it ends" reads as "the last line". There, the same runner blocks the test: "[assert-before-expectation] … an assert ran in the act". A passing test then becomes blocked.
- On export, a user cannot make a root-owned folder removable. What works is `clean()` before the assert.
- ASSERT: "purba cannot put the case's temporary directory back after it read assert …" says what purba failed to do. It never says that the assert changed the folder, and gives no next step.
- Two readings: [temporary-directory-not-put-back] can mean that my test should have put it back.

**X**
- STAYS: "purba cannot remove the temporary directory of the case" makes purba the subject. I first suspected the runner or the machine. There is no next step.
- ASSERT: "assert ledger.report() == "1 page" changed the case's temporary directory" is the clearest statement of cause on any screen. [temporary-directory-changed-in-reading] is the only ASSERT name that holds the cause.
- It gives no next step. The one I inferred (move the call to the act) worked.
- Two readings: "read it alone" can mean the directory or the assert.

**Y**
- Prints "1 passed", exit 0, on every file. I did not need "tip 1 assertions without messages".

**U, W and X alike**
- Not needed: the seed line.
- Missing: who owns the entry or which mode blocks it, what "1 blocked" means for the result, and whether "project error" cancels the "passed" above it.
- They name the file (vault/key), but the locked thing is the folder. A chmod on vault/key changed nothing.

**3. Lines that are almost the same**

STAYS, U and W: the only difference is W's last clause.
- vault, mine: it told me where the fix goes and saved a guess. It cost a blocked test when I put the fix last.
- export: it pointed to chmod, which cannot work on a root-owned folder.
- report: it is the only fix on W's screen, so I would use it for both lines. With the assert untouched, cleaning up as the last line or in a `finally` was blocked.

STAYS, X against U and W: same facts, but the subject is purba and not the case. That cost me the "whose fault" on all four files.

ASSERT, U, W and X:
- report: U gives cause and fix, X the cause, W neither. After U's fix, the test passes but the STAYS line remains, and U says nothing about what to do then. It also needed `clean()`.
- ledger: this line stands alone. U's fix cleared everything. X let me infer the same fix. W left me without a direction.
- mine: same pattern as report.

V and Y differ only in layout and in Y's tip.

**4. My two tests**
- Test 1: the act unpacks an archive whose `dark/` folder is stored read-only (0555), so no code sets a mode. Test 2: the second assert, `theme.colour() == "black"`, unpacks that archive at first use.
- U, W, X: test 1 "passed" plus a STAYS line; test 2 "blocked" with an ASSERT and a STAYS line. All name only `dark/colours`, one of three files, and not the folder. A chmod on that file did not help; on `dark/` it did. V and Y: "2 passed".

**5. Rough edges (not scored)**
- Lines break in mid-word at 120 columns, and once inside the assert ("ledger.report() =" / "= "1 page""), so it cannot be copied or searched.
- `purba --help` answers "--help names no test; the nearest is test_mine.py".
- The rerun command works and gives the same errors.
- In the stand-in, `html/` belongs to the test user, so chmod on it worked. I counted that as a failure, as you told me to treat it as root's.

**Limits**
- One `ls` of mine also listed the names of `/tmp/tmp.*`, outside my folder. I opened none of them.
- I tried the fixes in U, W and X only, since V and Y print nothing to act on.
- I left `test_try_*.py`, `test_mine.py`, `shop/theme.py` and `shop/dark.tar` in the copies. Notes and scores are in /tmp/claude-rate-1788/rater2/_review/ (`reads.txt`, `scores.txt`, `screens/`).
