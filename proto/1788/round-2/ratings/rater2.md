**1. Criterion 8**

| | vault (STAYS) | export (STAYS) | report (STAYS) | report (ASSERT) | ledger (ASSERT) | mine (STAYS) | mine (ASSERT) |
|---|---|---|---|---|---|---|---|
| U | 4 | 4 | 4 | 3 | 3 | 4 | 3 |
| V | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| W | 3 | 3 | 3 | 4 | 4 | 3 | 4 |
| X | 1 | 1 | 1 | 1 | 1 | 1 | 1 |

**2. Each letter**

**U, STAYS** `[temporary-directory-left]`
- Strong: the name is clear alone. "remove it in the act, or unlock its folder there" gives two concrete steps and the right place.
- "unlock its folder" is the exact fix for vault: `box.chmod(0o700)` before the assert went green.
- Weak: one of the two steps fails on each cause.
  - Vault: removing the key in the act raised PermissionError.
  - Export: a user cannot unlock a root-owned folder. My chmod went green only because docker is a stand-in. `clean(here)` in the act is the real fix, and it went green.

**U, ASSERT** `[reading-not-undone]`
- Strong: "not undone" is the true failure. "what that did to html/page" is accurate for a new file.
- Weak: the name says nothing without the sentence (reading of what?).
- Two readings: "change it in the act" can mean "make the change to html/page in the act" or "edit the assert". Only the first is meant.

**W, STAYS** `[temporary-directory-left]`
- Strong: same name and same facts as U. "make it removable" is true for every cause.
- Weak: it names no step. Chmod of the key itself brought the same line back.
- Two readings: "before it ends" also allows a change after the last assert. I tried that on vault and export, and got `[assert-before-expectation]` and "1 blocked".

**W, ASSERT** `[temporary-directory-changed-in-reading]`
- Strong: the assert is the subject: "assert ledger.report() == "1 page" changed the case's temporary directory". The culprit is clear at once. "make that change in the act" has one reading.
- Weak: "cannot put html/page back" sounds as if the file existed before, or is missing now. It was new.
- The name describes something allowed: an assert that wrote a plain file passed with no line. The error is only that the change cannot be undone.
- "read it alone" is a short stumble: "it" can be the assert or the directory.

**U and W, both**
- Not needed: the two `--random-seed` lines (nothing here is random), and the long temporary path.
- Needed and absent:
  - who owns the file, or the mode of its folder. This is what separates vault from export.
  - a line number for the assert.
  - a plain statement that "blocked" means no verdict.
  - that more than one file stays.
- "project error" does not say whose error it is.

**V and X, both kinds**
- They print "1 passed" and nothing about the leftover or the assert. The screen tells a tester that all is well.
- X adds "1 assertions without messages", which is unrelated.
- After five vault runs in one temporary folder, V had removed the oldest locked folders and kept three, without a word. After two runs, X had kept both.

**3. Where U and W print almost the same line**

STAYS: only the last clause differs.
- **vault:** U's "unlock its folder" led straight to the fix. W cost me two wrong tries: chmod of the file, and chmod after the assert.
- **export:** U's "remove it in the act" led to `clean(here)` in the right place. With W I reached the same call, but "before it ends" first put it after the assert.
- **report:** U's two lines agree on the place ("in the act" twice). W's say "in the act" and "before it ends", which looks like two places.
- **mine:** U's step was right but had to be done twice, once per folder. W left me to find the step.

ASSERT: the name, the subject and the last clause differ.
- **report:** with W I knew the culprit from the first words. With U I read the sentence twice to settle "it".
- **ledger:** this is the only line, so the name carries more, and U's is the weaker. The test already cleans up in its `with`, so W's "put html/page back" is most confusing here. Neither says that the file is gone at the end.
- **mine:** same difference as on report.

The fix was the same for both letters. Moving `report()` before the asserts made ledger green. On report it removed only the ASSERT line, and `clean(here)` in the act was needed too. So the two lines there are two real tasks, not noise.

**4. My two tests** (`test_mine.py`, `shop/toolbox.py`)
- Test 1: the act unpacks an archive whose nested folders are read-only, so the modes come from the archive.
- Test 2: the first assert lists names in memory; only the second, `box.version() == "1.2"`, unpacks.
- **U and W:** test 1 passed plus a STAYS line; test 2 blocked, with an ASSERT line and a STAYS line. Both named only `tools/version`. After I unlocked `tools/`, the line came back for `tools/bin/saw`. Unlocking both folders went green.
- **V and X:** "2 passed".

**5. Rough edges**
- The wrap at 120 columns cuts words ("in the a|ct", "P|ermission denied").
- On report, the count says "2 project errors", but the rerun line says "1 blocked, 1 project error".
- The printed rerun command works, until a run in which all tests pass. Then it gives "cannot read .purba/failed.q".
- **Not fully blind:** the screens and `pyproject.toml` files name the tools (U and W share one), and my session context held notes on some of them. I scored only from what I ran.
- I read the diff of the four copies before the first runs. `reads.txt` was written before I opened `shop/`.
- Not checked: colour, and a truly root-owned file. I removed my trial test files; `_review/reads.txt` and `_review/scores.txt` are in `/tmp/claude-rate-1788-b/rater2/`.
