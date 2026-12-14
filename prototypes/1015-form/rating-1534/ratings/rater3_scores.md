All four seeds were run in copies under `/home/snregales/.claude/jobs/6e5a1f96/tmp/eval-lines/blind/rater3/_review/`. Raw output for each run is in `_review/out_<seed>_<version>.txt`, and each file ends with an `EXIT=` line.

The three form ports (M, Q, T) have the same `FORM.md`, the same `cases.py`, the same notes and the same `test_blog.py`. Only `run.py` differs between them, in two messages: the refusal of a fixture that yields (`yields()`, about line 808) and the project-error line (`undo_raised`, about line 2786). Q adds a file:line to both messages. T replaces the vague "make app the fixture of a stock" with a concrete fix.

The original pytest prints the source with a `>` marker and the file:line for every cleanup fault. K (oxitest) puts a cleanup fault in a notice box after a "32 passed" banner. That notice has no exception type and no line, and the run exits 0.

Scoring rule: a missing location or a remedy that needs a look-up in the rules sheet costs one point.

## 1. Scores (criterion 8, "what the line tells")

| version | seed 1 | seed 2 | seed 3 | seed 4 |
|---|---|---|---|---|
| ORIGINAL_pytest | no fault | 5 | 5 | 5 (nearest) |
| PORT_K | no fault | 3 (nearest) | 3 (nearest) | 2 (nearest) |
| PORT_M | 3 | 4 | 4 | 4 |
| PORT_Q | 4 | 5 | 5 | 5 |
| PORT_T | 4 | 4 | 4 | 4 |

## 2. Evidence

**ORIGINAL_pytest**
- Seed 1, no fault: the original conftest already is this fixture. 32 passed, exit 0.
- Seed 2 (exit 1, "32 passed, 12 errors"): `ERROR at teardown of test_index`, then the source of `def app()` with `>       os.unlink(db_path)` and `E FileNotFoundError: [Errno 2] No such file or directory: '…/tmpc6c_38f5'` at `tests/flaskr/conftest.py:33`. It gives the phase, the fixture, the exact line and the exception type.
- Seed 3 (exit 1, 2 errors): `>  db.execute("delete from user where id > ?", (mark,))` / `E sqlite3.OperationalError: no such table: user` at `tests/flaskr/test_blog.py:28`. The setup shown just above creates `users`, so the fix is plain.
- Seed 4 has no counterpart, because pytest has no fingerprint. Nearest thing: a cleanup that runs `assert fingerprint(path, restored) == before` after the delete, with `fingerprint` raising when `restored`. Output (exit 1): `ERROR at teardown of test_create`, a two-frame traceback through `test_blog.py:38`, then `>  raise RuntimeError("seeded")` / `test_blog.py:21: RuntimeError`.

**PORT_K (oxitest)**
- Seed 1, no fault. I kept `@oxi.fixture(lifetime="function")` and made the body a generator that yields the app, as in the original. 32 passed, exit 0. Seed 2 shows that the cleanup after the yield runs.
- Seed 2: K has no cleanup of its own (it uses `TempDir`). Nearest: the seed-1 yield fixture with a second `os.unlink`. Output (exit 0, printed after `32 passed`): `fixture 'app' teardown failed during …/test_blog.py::test_index: [Errno 2] No such file or directory: '…/tmpxbahru_2'`. It names the fixture and the phase, but gives no type, no line, and a green exit.
- Seed 3: K has no `Checkpoints`. Nearest: an oxitest yield-fixture port of `PASTE_fixture.py` in `tests/flaskr/__fixtures__.py`. It passed, exit 0. Faulted (exit 0): `fixture 'users' teardown failed during …::test_create: no such table: user`. The message is enough to find the bad SQL, but nothing marks the run as failed.
- Seed 4: no fingerprint. Nearest: the same post-cleanup fingerprint check as in the original. Output (exit 0): `fixture 'users' teardown failed during …::test_create: seeded`. The line says only "seeded": no `RuntimeError`, no line, and the cleanup holds two steps (the delete and the check).

**PORT_M**
- Seed 1 (exit 1, 12 refused, 25 refusal lines): `app, the fixture of client through client, yields, and the runner runs nothing after a yield: return the value, or make app the fixture of a stock`. It says what went wrong and names `app`. "Fixture of a stock" sends the tester to the rules sheet, and the line gives no location.
- Seed 2 (exit 1, "12 project errors"): `⚠ project error: App.discard raised FileNotFoundError: [Errno 2] No such file or directory: '…'`. It names the class, the method and the type. It gives no line, and `discard` holds two identical unlinks.
- Seed 3 (exit 1): `⚠ project error: UsersDb.restore raised OperationalError: no such table: user`. Clear, but no line.
- Seed 4 (exit 1, 1 blocked): `⚠ project error: UsersDb.fingerprint raised RuntimeError: seeded after restore`, then `⊘ test_update  blocked: test_create (tests/flaskr/test_blog.py:172) left UsersDb unchecked`. It gives the method, the type and the effect on later cases, but no line.

**PORT_Q**
- Seed 1: the same as M, plus `yields at tests/flaskr/test_blog.py:36`. Line 36 is the `yield app` line. The remedy is still "the fixture of a stock".
- Seed 2: the same as M, plus `raised in discard() at tests/flaskr/test_blog.py:43`, which is the second unlink (checked).
- Seed 3: plus `raised in restore() at tests/flaskr/test_blog.py:47`, which is the `delete from user` line (checked).
- Seed 4: plus `raised in fingerprint() at tests/flaskr/test_blog.py:52`, which is the `raise RuntimeError("seeded")` line (checked). It also has the same `⊘ blocked` line as M.

**PORT_T**
- Seed 1: `…yields, and the runner runs nothing after a yield: return the value, or make app a class of Samples and Fingerprints, with the rest in discard`. This is a concrete fix: it names the bases and where the code after the yield goes, and it is exactly the shape the port started with, which passes. It gives no location.
- Seeds 2, 3 and 4: identical to M (no line).

## 3. Strong and weak points

- **ORIGINAL_pytest.** Strong: every cleanup fault prints the phase ("at teardown of"), the fixture source with a `>` marker, the file:line and the type, and the run exits 1. Weak: it is verbose. Seed 2 produced 355 lines, because the fixture source is printed 12 times. It has no stock concept, so seed 4 needed a check written by hand.
- **PORT_K.** Strong: it names the fixture and the phase ("fixture 'app' teardown failed during <test id>"), and it supports yield fixtures. Weak: a failed cleanup is a notice after the `32 passed` banner, and the run exits 0 (seeds 2, 3 and 4). It drops the exception type and the line, so seed 4 prints only "seeded". It has no checkpoint or fingerprint concept. Its NOTES do admit "an exception in … teardown is only a printed notice … exits 0", and I confirmed that this holds for the flaskr fixtures too.
- **PORT_M.** Strong: `Class.method raised Type: msg` under the case, a project-error count in the summary, exit 1, and in seed 4 a block on the dependent case that names its cause. Weak: no line in any project error. The seed-1 fix needs the rules sheet, and that refusal is repeated 25 times in an odd phrase ("the fixture of client through client").
- **PORT_Q.** Strong: everything M has, plus the exact file:line for the yield and for each raise in a cleanup method. Weak: the seed-1 fix is as vague as M's, and the same 25-line repetition is there.
- **PORT_T.** Strong: the seed-1 refusal says what to build in place of the yield. Weak: seeds 2 to 4 have no line, which matters most in seed 2 (two identical unlinks).

## 4. No sum, ranking or weighting is given.

## 5. Bugs and rough edges (not scored)

- **M, Q, T:** `RuntimeError: seeded after restore` runs the runner's words "after restore" into the exception's own message, so the reader cannot tell where the message ends.
- **M, Q, T:** the seed-1 refusal prints once per path to the fixture (25 lines for one fault). The phrase "the fixture of client through client" repeats the input name as if it were the path.
- **M, Q, T:** "return the value" works, but only because the runner deletes the case's temporary directory. A copy with `return app` and no cleanup passed (32 passed, exit 0, `out_s1r_PORT_M.txt`). The line does not say that the cleanup is then dropped.
- **K:** NOTES.md says the flaskr fixtures are in `tests/__fixtures__.py`. They are in `tests/flaskr/__fixtures__.py`.
- **K:** each teardown notice prints the full absolute test path.
- **The paste:** it writes `/tmp/users-<hash>.db` outside `TMPDIR`, by design. I removed only the 15 exact files my runs made.

Not checked: whether oxitest has a setting that turns a failed cleanup into a failed run. I did not read its source or docs, because they are outside my folder. The nearest-thing setups for K (seeds 2 to 4) and for the original (seed 4) are my own constructions, so their scores rate how each runner reports a fault I wrote, not a native fault.
