V, X and Y each report every problem; they differ in whom the line blames and whether it gives a next step. U and W print only "passed" on all five files.

**1. Scores, criterion 8**

| | vault (STAYS) | export (STAYS) | report (STAYS) | report (ASSERT) | ledger (ASSERT) | mine (STAYS) | mine (ASSERT) |
|---|---|---|---|---|---|---|---|
| U | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| V | 2 | 2 | 2 | 2 | 2 | 2 | 2 |
| W | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| X | 3 | 3 | 3 | 3 | 3 | 3 | 3 |
| Y | 4 | 3 | 3 | 4 | 4 | 4 | 4 |

**2. Per letter**

**U**
- STAYS and ASSERT: only "1 passed", exit 0. Nothing says that a folder stays or that an assert writes files.
- Not needed: "tip 1 assertions without messages".
- On ledger the silence costs least, because the test cleans up after itself.

**V**
- STAYS, strong: it gives the path and the reason, "vault/key: Permission denied".
- STAYS, weak: "purba cannot remove the temporary directory of the case" reads as the runner's or my machine's fault. It names the directory first; I ran chmod on that directory and got the same line. No next step.
- ASSERT, strong: it quotes the assert.
- ASSERT, weak: it never says the assert wrote html/page. [temporary-directory-not-put-back] can mean a folder that was moved, or contents not restored.

**W**
- STAYS and ASSERT: "1 passed in 0.01s", exit 0, no hint of either problem.
- Not needed: the platform, rootdir and configfile lines.

**X**
- STAYS, strong: "the case left vault/key in its temporary directory" says whose doing it was, and the name uses the same verb.
- STAYS, weak: no next step. In "cannot remove it", "it" can be the file or the directory.
- ASSERT, strong: [temporary-directory-changed-in-reading] and "assert … changed the case's temporary directory" state the cause outright.
- ASSERT, weak: no next step. "cannot put html/page back" sounds as if a file was lost, but it was new. In "read it alone", "it" can be the assert or the directory.

**Y**
- STAYS, strong: X's sentence plus a step, "let the test make it removable before it ends".
- STAYS, weak: the step is only half right.
  - "it" points at vault/key. chmod on that file changed nothing; chmod on its folder worked.
  - "before it ends" invites a line after the assert. The runner refuses that with [assert-before-expectation], so the step must go before the asserts.
  - On export and report the file is root's, so the user cannot make it removable. Only the container's `clean` can.
- ASSERT, strong: "change it in the act" is the right fix, and ledger was clean after one edit.
- ASSERT, weak: [reading-not-undone] means little without its sentence, and "what that did to html/page" is vague. "change it" can mean the file, the assert or the code.

**V, X and Y alike**
- Needed, not printed: the line number of the assert, and what "blocked" means (no result for this test).
- Not needed here: the "rerun" and "--random-seed" lines.
- "1 passed; 1 project error" does show that the result still counts.

**3. Lines that are almost the same**

- **X and Y, STAYS:** identical up to Y's last clause.
  - vault: the clause told me the fix belongs in the test. It cost one failed try (the file, not the folder).
  - export and report: it suggests a chmod, which would fail on root's file.
  - mine: the named path is the folder itself, so the clause was exact.
- **V and X, STAYS:** same name, same facts. Only the subject differs ("purba cannot" against "the case left"). On all four files that decided whether I looked at the runner or at the test.
- **V, X and Y, ASSERT:** three names for one event.
  - V tells the runner's failure, X the cause, Y the cause (less plainly) plus the fix.
  - report: Y's fix removes the ASSERT line, but the STAYS line remains. No letter says that the two lines share one cause.
  - ledger: Y's fix ends it.
  - mine: Y's fix, done literally, made the first assert fail (expected 3, reading 2), because the act now changes that state too. Reading the stamps before the post fixed it.
- **U and W:** no difference on these problems.

**4. My two tests (`shop/post.py`, a drop box with mode 0300 that nobody can list)**

- `test_a_letter_costs_a_stamp`: the act posts a letter, and the box stays.
- `test_an_office_with_stamps_posts`: only the second assert, `office.post("hello") == "posted"`, makes the box.
- U and W: "2 passed".
- V, X and Y: "1 passed, 1 blocked; 3 project errors". Test 1 gets a STAYS line. Test 2 gets an ASSERT line and a STAYS line. Each names `dropbox`.
- V: "purba cannot remove…" and "purba cannot put … back". X: "the case left dropbox" and "changed the case's temporary directory". Y: the same facts plus its two steps.

**5. Rough edges (not scored)**

- The terminal breaks words in the middle ("tempor / ary"), which hurts these long lines in V, X and Y.
- `purba --help` answers "--help names no test; the nearest is test_vault.py".
- `@.purba/failed.q` with another seed is refused, but the message says what to pass.
- The `docker` stand-in lets the user chmod html/, so a chmod fix "passes" on export here. With a real root container it should not.

**Limits**

- The scores are my judgment from one run of each given file per letter.
- I ran the fixes under X and Y, and only the report and mine fixes under V. I tried none under U or W.
- The runners were not fully blind to me: the screens name themselves, and my loaded instructions include notes on the purba project. Those notes named no preferred wording.
- My extra `test_fix_*.py` files are still in V/, X/ and Y/.
- Notes: /tmp/claude-rate-1788/rater1/_review/reads.txt and /tmp/claude-rate-1788/rater1/_review/scores.txt
