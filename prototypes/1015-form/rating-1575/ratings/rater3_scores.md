Rater 3 report, criterion 8 ("what the line tells"), seeds 1 to 4

All five versions catch every seed. They differ in how much of the error they print. The original pytest prints the full traceback: the source line, the exception type, Python's "Did you mean", and any `add_note` text. PORT_K and PORT_T print one compact line per fault that keeps all of that and names the stock class and method. PORT_Q prints the same line but drops the "Did you mean" and the notes. PORT_M (oxitest) prints only the fixture name, the test id and the message, with no exception type and no file:line, under "32 passed", and exits 0.

PORT_K, PORT_Q and PORT_T have the same tests, `cases.py`, FORM.md and NOTES.md. Their `run.py` differs only at lines 2875-2876, in how a project error is printed: K gives suggestion + "after restore" + notes, T gives "after restore" + suggestion + notes, and Q gives neither suggestion nor notes.

All outputs are saved in `/tmp/claude-1575/eval/blind/rater3/_review/out/<VERSION>_s<seed>.txt`, with the exit code on the last line.

1. TABLE (no sum, no ranking, no weighting)

| version | seed 1 | seed 2 | seed 3 | seed 4 |
|---|---|---|---|---|
| ORIGINAL_pytest | 5 | 5 | 5 (nearest) | 5 |
| PORT_K | 5 | 5 | 5 | 5 |
| PORT_M | 3 (nearest) | 3 (nearest) | 3 (nearest) | 2 (nearest) |
| PORT_Q | 4 | 4 | 4 | 3 |
| PORT_T | 5 | 5 | 5 | 5 |

No version ran a seed with no fault. The pasted fixture or stock passed unchanged first in every version (exit 0 everywhere, `*_s2pass.txt`).

Nearest counterparts I ran, named:
- **ORIGINAL seed 3:** pytest has no fingerprint. Nearest: after the cleanup's delete, a read of the rows, `list(db.excute("select id, name from users order by id"))`.
- **PORT_M seed 1:** the port has no `os.unlink`. Its database sits in oxitest's `TempDir` (`tests/flaskr/__fixtures__.py:25-36`). Nearest: I made `app` a yield fixture whose teardown calls `os.unlik(db_path)`. A control run with `os.unlink` passed, exit 0.
- **PORT_M seeds 2-4:** oxitest has no `Checkpoints`. Nearest: `PASTE_fixture.py` as an `@oxi.fixture(lifetime="function")` generator in `tests/flaskr/__fixtures__.py`, taken as `users: Fixture[Path]`. Seed 3 there uses the same row read as the original.

2. EVIDENCE

ORIGINAL_pytest (exit 1 for every seed)
- **Seed 1:** "ERROR at teardown of test_index", then the source of `def app():` with `>       os.unlik(db_path)`, "E AttributeError: module 'os' has no attribute 'unlik'. Did you mean: 'unlink'?" and "tests/flaskr/conftest.py:32". It tells what broke, which fixture, where, and the fix.
- **Seed 2:** "ERROR at teardown of test_create", `>           db.excute("delete from users …")`, "'sqlite3.Connection' object has no attribute 'excute'. Did you mean: 'execute'?" at "tests/flaskr/test_blog.py:28". Complete.
- **Seed 3 (nearest):** the same shape at "test_blog.py:30", with the suggestion. Complete for that nearest case. Nothing says the state of the shared db is now unknown.
- **Seed 4:** "E sqlite3.OperationalError: no such table: user", "E restore deletes the rows that the case added to users", "test_blog.py:29". The note gives the intended table, so the fix is clear.

PORT_K (exit 1 for every seed)
- **Seed 1:** "⚠ project error: App.discard raised AttributeError: module 'os' has no attribute 'unlik'. Did you mean: 'unlink'?" and "raised in discard() at tests/flaskr/test_blog.py:42". The count line reads "12 project errors". It names the stock, the method, the line and the fix.
- **Seed 2:** "UsersDb.restore raised AttributeError: … 'excute'. Did you mean: 'execute'?" and "raised in restore() at …:46". Complete.
- **Seed 3:** "UsersDb.fingerprint raised AttributeError: … 'excute'. Did you mean: 'execute'? after restore" and "raised in fingerprint() at …:54". Below it: "⊘ test_update  blocked: test_create (tests/flaskr/test_blog.py:173) left UsersDb unchecked". It tells the method, when it failed, the fix, and what it blocked.
- **Seed 4:** "UsersDb.restore raised OperationalError: no such table: user", "restore deletes the rows that the case added to users", "raised in restore() at …:47". Complete.

PORT_T (exit 1 for every seed)
- **Seed 1:** the same as K, word for word: "App.discard raised AttributeError: … 'unlik'. Did you mean: 'unlink'?" and "…:42".
- **Seed 2:** the same as K, with the suggestion, at :46.
- **Seed 3:** "UsersDb.fingerprint raised AttributeError: … 'excute' after restore. Did you mean: 'execute'?" and ":54", plus the same ⊘ blocked line as K.
- **Seed 4:** the same as K, note included, at :47.

PORT_Q (exit 1 for every seed)
- **Seed 1:** "App.discard raised AttributeError: module 'os' has no attribute 'unlik'" and "…:42". No "Did you mean". The typo is visible, but the fix is left to the reader.
- **Seed 2:** "UsersDb.restore raised AttributeError: … no attribute 'excute'" at :46. No suggestion.
- **Seed 3:** "UsersDb.fingerprint raised AttributeError: … 'excute' after restore" at :54, plus the ⊘ blocked line. No suggestion.
- **Seed 4:** "UsersDb.restore raised OperationalError: no such table: user" and "raised in restore() at …:47". The tester's note is dropped, so the intended table "users" is not in the output.

PORT_M (exit 0 for every seed; the summary says "32 passed")
- **Seed 1 (nearest):** "fixture 'app' teardown failed during …/tests/flaskr/test_blog.py::test_index: module 'os' has no attribute 'unlik'". It names the fixture and the test. No exception type, no file:line, no suggestion. The path given is the test's file, not `__fixtures__.py`.
- **Seed 2 (nearest):** "fixture 'users' teardown failed during …::test_create: 'sqlite3.Connection' object has no attribute 'excute'". The same gaps.
- **Seed 3 (nearest):** the same text as seed 2. It cannot tell the delete apart from the read after it.
- **Seed 4 (nearest):** "fixture 'users' teardown failed during …::test_create: no such table: user". No OperationalError, no note, no location.

3. STRONG AND WEAK POINTS

ORIGINAL_pytest
- **Strong:** the full source with a caret, the exception type, the suggestion and the notes, plus file:line (for example `conftest.py:32`). Exit 1.
- **Weak:** it is noisy. Seed 1 printed the 17-line fixture 12 times, 355 lines in all. Each failing test is listed twice, "test_create PASSED" and then "test_create ERROR". The short summary cuts the line: "sqlite3.OperationalError: no s...". The header says "ERROR at teardown of test_x" and does not name the fixture; only the listing shows it. There is no counterpart of a check after the cleanup, so a later test that takes the db is never warned.

PORT_K
- **Strong:** one line names Class.method, the type, the suggestion and the notes, then "raised in method() at file:line". The count line adds "N project errors" and the run exits 1. Seed 3 also blocks the later case that takes the stock and names the case that left it unchecked.
- **Weak:** the seed 3 order reads oddly: "Did you mean: 'execute'? after restore". The type prints without its module ("OperationalError", not sqlite3.). The ⚠ lines sit between very long bytes readings that print even when the check holds (the K NOTES say so too).

PORT_T
- **Strong:** the same content as K: suggestion and notes kept, file:line, exit 1, and the ⊘ blocking line in seed 3.
- **Weak:** in seed 3, "after restore" is spliced into Python's message ("no attribute 'excute' after restore. Did you mean…"), so it can be read as part of the exception text. It shares the bytes-reading noise and the missing module prefix with K.

PORT_Q
- **Strong:** the same location, Class.method, type, exit code, count line and seed-3 blocking as K and T.
- **Weak:** it drops Python's "Did you mean" (seeds 1-3) and every `add_note` line (seed 4). On seed 4 the one line that said what restore must do is lost.

PORT_M
- **Strong:** it names the fixture ('app' or 'users') and the full test id. The shipped port removes the hand-written unlink entirely, because `TempDir` cleans up, so seed 1 cannot happen in the port as written.
- **Weak:** a teardown error does not change the verdict. The summary says "32 passed" and the run exits 0 (confirmed for all four seeds), so CI would stay green. It drops the exception type, the suggestion, the notes and the fixture's file:line. M's NOTES say the same for loguru's teardown ("only a printed notice"). I confirmed it for the flaskr fixtures too.

4. No sum, no ranking, no weighting is given.

5. BUGS AND ROUGH EDGES (not scored)
- **K/Q/T:** after a restore that raised (seeds 2 and 4), the later case `test_update` still ran and was not blocked. Only a fingerprint that raises blocks a later case (seed 3). This matches FORM.md:190 but is easy to miss.
- **PORT_M NOTES** says the flaskr fixtures are in `tests/__fixtures__.py`. They are in `tests/flaskr/__fixtures__.py`.
- **The pastes write outside the folder.** They create `/tmp/users-<key>.db`, which is outside the folder I was allowed to write in. My runs made 20 of them, and I removed exactly those 20 paths afterwards.
- **K/Q/T test files were identical,** so every score difference among them comes from `run.py:2875-2876` alone.

I did not check the type checkers (pyright, ty), the loguru file, or any oxitest flag outside RUN.md that might turn a teardown error into a failure. The three M scores marked "nearest" (and pytest seed 3) score code I wrote, not the shipped port.
