**1. Scores, criterion 8**

| | vault (STAYS) | export (STAYS) | report (STAYS) | report (ASSERT) | ledger (ASSERT) | mine (STAYS) | mine (ASSERT) |
|---|---|---|---|---|---|---|---|
| U | 5 | 3 | 3 | 4 | 4 | 5 | 4 |
| V | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| W | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| X | 4 | 3 | 3 | 4 | 4 | 4 | 4 |

**2. Each letter**

**U, STAYS** `[temporary-directory-left]`
- Strong: it names the file ("left vault/key"), the reason ("Permission denied") and the place of the fix. "unlock its folder there" is the exact cure for vault: `box.chmod(0o700)` in the act cleared it.
- Strong: the advice adapts. For my folder that nobody can list, it says "unlock **it** there", not "its folder".
- Weak: on export and report, "unlock its folder" sends you the wrong way, because root owns `html/`. The stand-in let my chmod through, but by your rule I do not count that. "remove it in the act" is right only through `clean(here)`; `shutil.rmtree` raised PermissionError.
- Needed, not printed: the owner (root), and the call that left the file.

**U, ASSERT** `[temporary-directory-changed-in-reading]`
- Strong: the assert is the subject ("assert ledger.report() == "1 page" changed the case's temporary directory"), so the blame is clear. "make that change in the act" worked on ledger (exit 0).
- Weak: the name says too much. An assert that wrote a plain file passed, so a change is no error; only the failed undo is.
- Weak: "cannot put html/page back" reads as if the file had been there before. The assert made it.

**X, STAYS** (same name as U)
- Strong: "let the test make it removable before it ends" makes no chmod promise that fails on root's files. It also covers a clean-up in a `with` that ends after the assert, which passed for me.
- Weak: it does not say how. A chmod of the file alone changed nothing.
- Two readings: "before it ends" can mean "after the assert". That gave `[assert-before-expectation]` and a blocked test.

**X, ASSERT** `[reading-not-undone]`
- Strong: the name states exactly the error. "cannot undo what that did to html/page" is true for a new file as well as a changed one.
- Weak: "purba read…, and cannot undo" makes the runner the subject, so the line first looks like the runner's own failure.
- Two readings: in "change it in the act", "it" can be html/page or the assert. "what that did" does not say created, changed or locked.

**U and X, both kinds**
- Not needed: the long temporary path, which wraps mid-word, and the `--random-seed` line.
- Needed: "blocked" is not explained as "no verdict on your code".

**V**
- STAYS and ASSERT: silent. "1 passed", exit 0. The only hint is "1 assertions without messages", which I did not need.

**W**
- STAYS and ASSERT: silent. "1 passed in 0.01s", exit 0.

**3. Almost the same line (U and X)**
- **vault:** only the ending differs. U's "unlock its folder" gave me the fix at once. X's left me to find what makes the file unremovable.
- **export:** the same ending cost me a wrong try under U (a chmod of root's folder). X cost no wrong try, but gave no lead.
- **report:** both print an ASSERT line and a STAYS line about the same html/page. Neither says whether that is one problem or two. Moving `report()` into the act cleared only the ASSERT line; the STAYS line went away only with `clean(here)` too. U's two endings ("make that change in the act", then "remove it in the act") put both steps in one place. X's differ ("in the act", then "before it ends").
- **ledger:** one ASSERT line each, and the same fix worked in both. U told me faster who did it; X told me more exactly what the error is. Neither says that nothing stays here because the `with` block cleans up.
- **mine:** U changed to "unlock it there", which was right. X's words were the same as everywhere.
- **V and W:** both silent on every file, so there is no difference to report.

**4. My two tests** (`test_mine.py`, `shop/cache.py`)
- `test_a_closed_cache_says_so`: the act calls `close()`, which sets the cache folder to mode 000, so nobody can even list it.
- `test_a_cache_gives_a_price_and_closes`: only the second assert, `assert cache.close() == "closed"`, does that.
- U and X: the first test passed plus a STAYS line on `cache`; the second was blocked with an ASSERT line and a STAYS line. A chmod in the act cleared the STAYS line in both. V and W: "2 passed", nothing more.

This is also a permission lock, like vault, but on a folder that cannot be listed. I found no safe cause without "Permission denied".

**5. Rough edges (not scored)**
- U and X, on report: the count says "2 project errors" but the footer says "rerun 1 blocked, 1 project error". On mine it is 3 against 2.
- U and X: "passed" and "project error" stand on two lines for one test, with exit 4. The line does not say whether the pass still counts.
- U and X: rerunning `@.purba/failed.q` with another seed is refused with a clear message.
- The screens name their runners (W prints "pytest-9.2.0"; U and X print "purba"), so only U against X was blind for me.

**Not checked:** V's `--tips`, and a file that root really owns. I ran the fixes only in U and X, because V and W gave no line to act on. My extra files (`test_try_*.py`, `test_probe.py`, `shop/probe.py`) are still in U/ and X/. Notes: `/tmp/claude-rate-1788-b/rater1/_review/reads.txt`; scores: `/tmp/claude-rate-1788-b/rater1/_review/scores.txt`.
