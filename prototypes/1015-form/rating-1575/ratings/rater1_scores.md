pytest, Q and T give the tester everything on all four seeds: which fixture or method failed, the exception type, Python's "Did you mean" hint, any `add_note` note, and the exact `file:line`. The run exits 1 in each. M prints the same stock, method and `file:line` and exits 1, but it drops Python's hint and every note, so it loses most on seed 4. K names the fixture and says its teardown failed, but gives no exception type, no line, no hint and no note. K's run also ends "32 passed" with exit 0. M, Q and T share the same `FORM.md`, `cases.py` and test files byte for byte. Their `run.py` files differ only at lines 2875–2876, inside `undo_raised`, which prints the project-error line. So their scores differ only by what that one line prints.

**1. Scores (5 = best)**

| version | seed 1 | seed 2 | seed 3 | seed 4 |
|---|---|---|---|---|
| ORIGINAL_pytest | 5 | 5 | 5 (nearest) | 5 |
| PORT_K | 3 (nearest) | 3 (nearest) | 2 (nearest) | 2 (nearest) |
| PORT_M | 4 | 4 | 4 | 3 |
| PORT_Q | 5 | 5 | 5 | 5 |
| PORT_T | 5 | 5 | 5 | 5 |

No cell is "no fault". Every version passed before each fault went in: the unchanged runs, the seed-2 runs before the typo, and K's seed-1 run with `os.unlink` all gave 32 passed, exit 0. Every seed then raised in every version. In each version that prints a line number, it points at the faulty line.

**2. Evidence**

**ORIGINAL_pytest** (exit 1 on all four seeds)
- **S1:** prints "ERROR at teardown of test_index", then the source of `def app():` with "> os.unlik(db_path)", then "E AttributeError: module 'os' has no attribute 'unlik'. Did you mean: 'unlink'?" and "tests/flaskr/conftest.py:32". The fixture, the line and the fix are all there.
- **S2:** "> db.excute("delete from users…")", then "…no attribute 'excute'. Did you mean: 'execute'?" and "tests/flaskr/test_blog.py:28".
- **S3:** pytest has no fingerprint step, so there is no counterpart. The nearest thing I built: the `users` fixture records the rows at setup and, after its delete, asserts that a read-back matches them. The read-back calls `db.excute` when `restored=True`. The output shows two frames: "> assert fingerprint(path, restored=True) == before" (line 38), then "> return list(db.excute(…))" with "Did you mean: 'execute'?" (line 23). It shows that the check after the cleanup failed, not the cleanup itself.
- **S4:** "E sqlite3.OperationalError: no such table: user", then "E restore deletes the rows that the case added to users" and "tests/flaskr/test_blog.py:29".

**PORT_K** (RUN.md command; exit 0 and "32 passed" on all four seeds)
- **S1:** no counterpart. `app` (`tests/flaskr/__fixtures__.py:24-36`) returns its value, and oxitest's `TempDir` deletes the file. Nearest thing: I made `app` a yield fixture that calls `os.unlik(db_path)` after the yield. It prints "fixture 'app' teardown failed during …/test_blog.py::test_index: module 'os' has no attribute 'unlik'" 12 times. That names the fixture and the phase, but gives no type, no line and no hint.
- **S2:** there is no `Checkpoints`. Nearest thing: `PASTE_fixture.py` written as an `@oxi.fixture` yield fixture in `__fixtures__.py`. It prints "fixture 'users' teardown failed during …::test_create: 'sqlite3.Connection' object has no attribute 'excute'".
- **S3:** nearest thing is the same read-back as in pytest. The printed line is word for word the seed-2 line. You cannot tell the cleanup from the check after it, and there is no line number to settle it.
- **S4:** "fixture 'users' teardown failed during …::test_create: no such table: user". It says neither `OperationalError` nor the note, and gives no line. The flags `--tb=detail --show-internals --show-locals` add nothing.

**PORT_M** (exit 1 on all four seeds; count line says "· N project errors")
- **S1:** "⚠ project error: App.discard raised AttributeError: module 'os' has no attribute 'unlik'", then "raised in discard() at tests/flaskr/test_blog.py:42". It names the stock, the method and the line, but gives no hint.
- **S2:** "UsersDb.restore raised AttributeError: 'sqlite3.Connection' object has no attribute 'excute'", then "raised in restore() at …:46".
- **S3:** "UsersDb.fingerprint raised AttributeError: … 'excute' after restore", then "raised in fingerprint() at …:54". It also prints "⊘ test_update blocked: test_create (tests/flaskr/test_blog.py:173) left UsersDb unchecked".
- **S4:** "UsersDb.restore raised OperationalError: no such table: user", then "raised in restore() at …:47". The note is gone: 0 hits for "restore deletes" in the output. The line does not say that the table should be `users`.

**PORT_Q** (exit 1 on all four seeds)
- **S1:** M's line plus ". Did you mean: 'unlink'?".
- **S2:** M's line plus ". Did you mean: 'execute'?".
- **S3:** "UsersDb.fingerprint raised AttributeError: … 'excute' after restore. Did you mean: 'execute'?", then "…:54", plus the same "⊘ … blocked" line.
- **S4:** "UsersDb.restore raised OperationalError: no such table: user", then "restore deletes the rows that the case added to users", then "raised in restore() at …:47".

**PORT_T** (exit 1 on all four seeds)
- **S1, S2, S4:** the same text as Q.
- **S3:** "… no attribute 'excute'. Did you mean: 'execute'? after restore", then "…:54", plus the "⊘ … blocked" line.

**3. Strong and weak points**

**ORIGINAL_pytest**
- **Strong:** it shows the fixture's source with a caret on the failing call, the full exception with Python's hint and notes, and the `file:line`. The phase is named ("ERROR at teardown of test_create"). The summary says "32 passed, 2 errors" and the run exits 1. For S3 it shows the whole call chain, two frames deep.
- **Weak:** it never names the fixture in words; you read it from the shown `def users():`. For S1 it repeats a block of about 24 lines 12 times (354 output lines). The short summary cuts the message off: "AttributeError: module 'os' has...". It has no built-in check after cleanup, so seed 3 needed code I wrote. Nothing stops later tests from using a dirty shared database.

**PORT_K**
- **Strong:** it names the fixture and the phase in one short box: "fixture 'users' teardown failed during <test id>".
- **Weak:**
  - A teardown fault does not change any outcome. The run says "32 passed" and exits 0. This confirms the NOTES claim "Looser: … only a printed notice".
  - It prints no exception type, no `file:line`, no "Did you mean" and no `add_note` note, so seeds 2 and 3 print the same words.
  - Its own `app` has no cleanup code, and there is no fingerprint step, so every seed needed a nearest counterpart.
  - The node ID is an absolute path.

**PORT_M**
- **Strong:** it names the stock class and the method (`App.discard`, `UsersDb.restore`, `UsersDb.fingerprint … after restore`), the exception type and the line of the raise. The run exits 1 with "· N project errors". In seed 3 it blocks the later case and names the case that left the stock unchecked.
- **Weak:** it drops Python's suggestion and every exception note. Seed 4 loses the tester's own explanation.

**PORT_Q**
- **Strong:** everything M does, plus the suggestion and the notes, each note on its own indented line before "raised in …".
- **Weak:** in S3 the runner's words "after restore" sit inside Python's message, before the suggestion: "'excute' after restore. Did you mean…". That reads as if it were Python's text. It is harmless here.

**PORT_T**
- **Strong:** the same as Q.
- **Weak:** in S3, Python's message stays whole, but "after restore" is left hanging after a question mark: "…'execute'? after restore". It is harmless here.

**Common to M, Q and T:** the case keeps "✓" and the count line says "32 passed" while the run exits 1. That matches `FORM.md` ("the case keeps its verdict"). The ⚠ lines sit among very long "✓ … in response.data" lines, each of which prints the whole HTML page. This confirms the NOTES claim and makes the ⚠ lines harder to spot.

**4.** No sum, ranking or weighting is given.

**5. Bugs and rough edges (not scored)**
- **K:** a teardown exception never fails the run (exit 0). Extra traceback flags show nothing more.
- **M, Q and T:** the only difference between them is the project-error formatter at `run.py:2875-2876`. Q and T put "after restore" in different places, and each placement reads a little oddly.
- **pytest:** the short-summary lines are cut off before the message.
- **The paste:** it writes `/tmp/users-<key>.db`, outside `TMPDIR`. I removed exactly the 20 files that my runs created, by their computed paths.

Every output and exit code is in `/tmp/claude-1575/eval/blind/rater1/_review/out_<seed>_<version>.txt`. The modified sources are in `_review/src/`, and each run copy is in `_review/<seed>_<version>/`.

Not checked: I ran neither type checker on the seeded copies. I ran each seed once, apart from one rerun of Q's seed 3, which repeated the block. The pytest and K scores for seed 3, and every K score, rest on counterparts I built myself, so another rater may build them differently.
