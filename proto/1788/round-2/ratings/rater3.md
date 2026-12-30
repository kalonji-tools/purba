**1. Scores, criterion 8**

| | vault (STAYS) | export (STAYS) | report (STAYS) | report (ASSERT) | ledger (ASSERT) | mine (STAYS) | mine (ASSERT) |
|---|---|---|---|---|---|---|---|
| U | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| V | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| W | 3 | 2 | 2 | 3 | 3 | 2 | 3 |
| X | 4 | 3 | 3 | 4 | 4 | 3 | 4 |

**2. Per letter**

**U**
- STAYS and ASSERT: only "1 passed", exit 0. On vault, `tmp…/vault/key` stayed on disk and nothing said so.
- Not needed: "tip 1 assertions without messages".
- Needed: any word about the leftover or the writing assert.

**V**
- STAYS and ASSERT: "1 passed", exit 0. `-ra -vv` on vault added nothing. Six runs in one temporary folder, on vault and on export, also printed nothing, though folders stay.
- Not needed: the platform and plugin header.

**W**
- STAYS, strong: "the case left vault/key", the full path and "Permission denied" say what and where. The "passed" line above shows that the result counts.
- STAYS, weak: "let the test make it removable before it ends" sent me to the end of the test. A chmod after the assert, or in a `finally`, gave "[assert-before-expectation] … an assert ran in the act" and "1 blocked". So the advice turned a passed test into a blocked one. The same chmod before the assert passed.
- STAYS, two readings: "it" is `vault/key`, but a chmod of that file changes nothing; the folder is locked.
- STAYS on export: a user cannot make root's page removable. Only the container can remove it, and the line does not hint at that.
- ASSERT, strong: it quotes the assert and names the file. Moving the call before the asserts removed the line.
- ASSERT, weak: the name [reading-not-undone] told me nothing until I had read the sentence. "cannot undo" sounds like the runner's own trouble. "change it in the act" reads two ways: change the file, or change the assert.

**X**
- STAYS, strong: "in the act" is the place that works. "unlock its folder there" is the exact vault fix, and it passed at the first try.
- STAYS, weak: the first advice, "remove it in the act", raises PermissionError on vault if you unlink the file. On export it is the reverse: "remove it" is right (through the container), and "unlock" cannot work on root's folder. The line does not say which case you are in, or who owns the file.
- STAYS, two readings: "its folder" is `vault/` or the temporary directory. Unlocking the second changed nothing.
- ASSERT, strong: the assert is the subject ("assert ledger.report() == … changed the case's temporary directory"), so the fault is clear. "make that change in the act" gave me the fix at once.
- ASSERT, weak: the name [temporary-directory-changed-in-reading] says too much. An assert that writes a plain, removable file passes with no line, so the error is "cannot be put back", not "changed". "put html/page back" sounds as if the page was there before; it was new. "as purba read it alone" can mean the assert or the directory.

**Needed from both W and X, and not printed**
- That a blocked case has no verdict. With a false first assert (`total() == 8`), both print the same line and never mention it.
- In report, that the two lines have one cause.
- Who owns the file.

Not needed: the two `--random-seed` lines.

**3. Lines that are almost the same**

U and V: both silent, so no difference on this criterion.

W and X, STAYS: the same name and the same text up to the last clause.
- vault: X's clause led to a pass. W's led to a blocked test first.
- export: X's "remove it" is the right verb, W's "make it removable" is not.
- report: X sends both lines to one place, the act. W sends one to "the act" and one to "before it ends".
- ledger: no STAYS line in either, because the `with` block cleans up.
- mine: after the first unlock, both name `theme/img` itself. X's "its folder" still points right (`theme`). W's "make it removable" points at a folder that is already unlocked.

W and X, ASSERT: the name, the subject and the last clause differ.
- report, ledger and mine: the same difference on all three. X's name gave me the subject before the sentence did, and "make that change" was plain. W's name is closer to the real condition ("not undone"), but does not say of what. The fix was the same, and worked in both.

**4. My two tests**
- Test 1: the act unpacks a theme archive that ships its folders as read-only (0555), so the files stay.
- Test 2: only the second assert, `front.style() == "body {}"`, unpacks that archive.

What each letter said:
- U and V: "2 passed".
- W and X: test 1 passed with a STAYS line; test 2 was blocked with an ASSERT and a STAYS line. All name only `theme/img/logo`, one of five entries, and not the sheet that the test is about. Three folders had to be unlocked. Following the line one folder at a time takes three rounds, because it never says "and more".

**5. Rough edges (not scored)**
- Lines wrap in the middle of a word at 120 columns ("in the a / ct", "= / =").
- `rerun … @.purba/failed.q --random-seed N` from an earlier screen is refused once another file has run. The message explains why.
- In W and X, a writing assert that comes first, with a pure one after it, passes with no line. Swapping the two asserts makes the ASSERT line go away.
- The `docker` stand-in lets a chmod of `html/` work. I did not count that as a fix.
- The screens print product names, so W and X are visibly one product. I scored only the text.
- One command of mine listed the name of a `/tmp/pytest-of-…` folder outside my folder. I opened nothing in it.

Notes and scores are in `/tmp/claude-rate-1788-b/rater3/_review/reads.txt` and `/tmp/claude-rate-1788-b/rater3/_review/scores.txt`. My trial files are `test_try_*.py` in `W/` and `X/`. I tried the fixes only in W and X, since U and V suggest none.
