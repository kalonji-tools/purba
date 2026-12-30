V, W and Y each print a STAYS line and an ASSERT line. U and X print neither. V and Y put the blame for what stays on the case, and only V adds a next step there. For the assert, only W says what to change, and that change worked.

**1. Scores, criterion 8**

| | vault (STAYS) | export (STAYS) | report (STAYS) | report (ASSERT) | ledger (ASSERT) | mine (STAYS) | mine (ASSERT) |
|---|---|---|---|---|---|---|---|
| U | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| V | 4 | 3 | 3 | 3 | 3 | 4 | 3 |
| W | 2 | 2 | 2 | 4 | 4 | 2 | 4 |
| X | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| Y | 3 | 3 | 3 | 2 | 2 | 3 | 2 |

**2. Per letter**

**U**
- STAYS and ASSERT: silent. "1 passed", exit 0, on every file. With a kept base folder, `vault/key` was still on disk after the run.
- Not needed: platform and plugin header. Missing: any word on the leftover, or on the assert that writes a file.

**V**
- STAYS, strong: "the case left vault/key" blames the right side. "let the test make it removable before it ends" is a next step.
- STAYS, weak: "it" reads two ways.
  - Read as `vault/key`: chmod on that file changed nothing.
  - Read as the directory: chmod on the folder `vault/` solved it.
- STAYS, weak: "before it ends" made me put the chmod after the assert, which gave `[assert-before-expectation]`. It must stand before the assert.
- STAYS, export and report: a user cannot make root's file removable. Calling `clean(here)` before the assert solved it.
- ASSERT, strong: "assert … changed the case's temporary directory" is the clearest statement of what happened.
- ASSERT, weak: no next step. "cannot put html/page back" sounds as if the page was moved or deleted, but it was new. "in-reading" can mean that the test read a file.

**W**
- STAYS, weak: "purba cannot remove the temporary directory of the case" reads as the runner's or my machine's trouble. It never says that the case made the file so, and gives no next step. It does give path, file and reason.
- ASSERT, strong: "change it in the act" is the only next step on any ASSERT line, and it worked. ledger went green; report and mine went from blocked to passed.
- ASSERT, weak: `[reading-not-undone]` meant nothing to me before the sentence. "change it in the act" can mean "change html/page in the act part" (right) or "change the assert". It also needs the reader to know "act" as a part of a test.

**X**
- STAYS and ASSERT: silent. "1 passed", exit 0.
- Not needed: "tip 1 assertions without messages", which is about style and draws the eye away. Missing: the same as U.

**Y**
- STAYS, strong: "the case left vault/key … and purba cannot remove it" blames the right side. Weak: no next step, but also nothing that sends you wrong.
- ASSERT, weak: `[temporary-directory-not-put-back]` and "purba cannot put the case's temporary directory back after it read assert …" read as the runner's own failure. It never says that the assert changed anything. I would have reported a bug in purba. "it" can be purba or the directory. No next step.

**V, W and Y together**
- Needed and present: "passed" on its own line beside the STAYS error, and "1 blocked" for the ASSERT. So I knew whether the result counts.
- Not needed: the `--random-seed` value twice, since nothing here is random.
- Missing: on report, two errors look like two problems. Nothing says that they have one cause.

**3. Lines that are almost the same**

*STAYS, V against Y:* the same sentence; V adds "; let the test make it removable before it ends".
- vault: the clause points at the right kind of fix. It cost me two failed tries (wrong object, wrong place).
- export and report: the clause points at chmod, which cannot work on root's file. What is left of its worth is "the test must do it, before the end".
- mine: chmod is the right kind of fix again.

*STAYS, W against V and Y:* same name, same facts, other subject ("purba cannot remove" against "the case left"). On all four files this changed whom I blamed first.

*ASSERT, on report, ledger and mine:*
- V says that the assert changed the directory, but not what to do.
- W says what to do, and less clearly what happened ("what that did to").
- Y says neither.
- On ledger, W's change solved everything. On report and mine it solved the ASSERT line, and the STAYS line remained; W's STAYS line then gave no help.

U and X differ only in X's style tip.

**4. My two tests**
- Cause: `shop/release.py` unpacks a tar whose folders are read-only, with three files in two folders. In test 1 the act installs it. In test 2 only the second assert, `release.install() == 3`, does.
- U and X: "2 passed".
- V, W and Y: STAYS on both tests, ASSERT on test 2, and all name only `app/bin/run`. A chmod on `app/bin` brought the same line back for `app/bin`. A chmod on all three folders solved it.

**5. Rough edges (not scored)**
- Lines wrap in the middle of a word at 120 columns ("t / emporary", "P / ermission").
- My first draft hit `[computed-expected]`, because I compared to a constant; I changed it to a literal.
- The printed rerun command worked in V. I did not run it in W or Y.
- `purba --help` answers "names no test".
- The `docker` stand-in lets a chmod on `html/` pass. I did not count that as a fix.
- The runner names itself on screen, and my session came with general project notes that mention purba. They did not say which letter anyone prefers, and I did not open `runners/`.
- My extra files (`test_try_*.py`, `test_fix.py`, `test_mine_fix.py`, and `U/keep/`) are still in the copies.

Notes and scores: /tmp/claude-rate-1788/rater3/_review/reads.txt and /tmp/claude-rate-1788/rater3/_review/scores.txt
