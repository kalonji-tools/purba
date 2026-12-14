pytest (ORIGINAL_pytest) points at the exact line of every fault through its traceback. The three form ports share one FORM.md, one cases.py and byte-identical test files. Their run.py files differ in only two printed lines (run.py:808-810 and :2786). PORT_M adds the file:line of a fixture's `yield` and of a raise in a stock method. PORT_T swaps the advice for a yielding fixture for a concrete recipe. PORT_Q has neither. PORT_K (oxitest) runs seed 1 with no fault. It prints every cleanup raise as a notice under "32 passed", with no exception type and no line, and exits 0. All seeds ran on copies under `_review/`, with TMPDIR set to `_review/tmp/<copy>`.

**1. Table**

| version | seed 1 | seed 2 | seed 3 | seed 4 |
|---|---|---|---|---|
| ORIGINAL_pytest | no fault | 5 | 5 | 5 (nearest) |
| PORT_K | no fault | 3 (nearest) | 3 (nearest) | 2 (nearest) |
| PORT_M | 5 | 5 | 5 | 5 |
| PORT_Q | 4 | 4 | 4 | 4 |
| PORT_T | 5 | 4 | 4 | 4 |

The pre-fault run of seed 3 (paste only) passed in all five versions: 32 passed, exit 0.

**2. Evidence for each score**

ORIGINAL_pytest
- **Seed 1: no fault.** The seed is the original `conftest.py:15-32`. The run gave "32 passed", exit 0.
- **Seed 2 (5):**
  - Printed: `ERROR at teardown of test_index`, the fixture source, `>       os.unlink(db_path)`, `E FileNotFoundError: [Errno 2] No such file…`, `tests/flaskr/conftest.py:33`. Summary "32 passed, 12 errors", exit 1.
  - It tells the fixture, the phase and the exact line.
- **Seed 3 (5):** `>  db.execute("delete from user where id > ?", (mark,))`, `E sqlite3.OperationalError: no such table: user`, `tests/flaskr/test_blog.py:28`, exit 1.
- **Seed 4 (5, nearest):**
  - pytest has no fingerprint. I wrote a `fingerprint(path, restored)` helper, called it before the yield, and checked `assert fingerprint(path, restored) == before` after the cleanup.
  - The traceback runs `test_blog.py:38` → `test_blog.py:21: raise RuntimeError("seeded")`, with the local `restored = True` shown. Exit 1.

PORT_K
- **Seed 1: no fault.**
  - I made `app` an `@oxi.fixture` generator: mkstemp, yield, then close and unlink.
  - It gave "32 passed", exit 0, and the TMPDIR was empty after the run.
- **Seed 2 (3, nearest):**
  - K's own `app` has no cleanup: it relies on TempDir. So I used the seed-1 fixture with a second unlink.
  - Printed: `fixture 'app' teardown failed during …/test_blog.py::test_index: [Errno 2] No such file or directory: '…/tmp56lqga5v'`, 12 times. These lines come after "32 passed", and the run exits 0.
  - It names the fixture and the phase. It gives no exception type and no line.
- **Seed 3 (3, nearest):**
  - K has no `Checkpoints`, so I made PASTE_fixture an `@oxi.fixture` generator in `tests/flaskr/__fixtures__.py`.
  - Printed: `fixture 'users' teardown failed during …::test_create: no such table: user`, exit 0.
  - Only the database's own message tells what to change.
- **Seed 4 (2, nearest):**
  - Same hand-written fingerprint as for pytest.
  - Printed: `fixture 'users' teardown failed during …::test_create: seeded`, exit 0.
  - That is only the bare word "seeded". Nothing says a RuntimeError came from the fingerprint call, or where.

PORT_M
- **Seed 1 (5):**
  - Printed: `app, the fixture of client through client, yields at tests/flaskr/test_blog.py:35, and the runner runs nothing after a yield: return the value, or make app the fixture of a stock`. Line 35 is `yield app`. 12 refused, exit 1.
  - I followed "return the value" on a copy: 32 passed, and the case's temporary directory was removed. The advice is correct.
- **Seed 2 (5):** `⚠ project error: App.discard raised FileNotFoundError: [Errno 2] …` / `raised in discard() at tests/flaskr/test_blog.py:43`. Line 43 is the second unlink. The count line says "12 project errors", exit 1.
- **Seed 3 (5):** `UsersDb.restore raised OperationalError: no such table: user` / `raised in restore() at tests/flaskr/test_blog.py:46`. Line 46 is the delete. Exit 1.
- **Seed 4 (5):**
  - Printed: `UsersDb.fingerprint raised RuntimeError: seeded after restore` / `raised in fingerprint() at tests/flaskr/test_blog.py:51`. Line 51 is the raise.
  - Also printed: `⊘ test_update  blocked: test_create (tests/flaskr/test_blog.py:171) left UsersDb unchecked`. Exit 1.

PORT_Q
- **Seed 1 (4):** `… yields, and the runner runs nothing after a yield: return the value, or make app the fixture of a stock`. It gives no line. To act on "stock" you need FORM.md "Stocks".
- **Seed 2 (4):** `App.discard raised FileNotFoundError: [Errno 2] …`. It names the method, but not which of its two unlink lines.
- **Seed 3 (4):** `UsersDb.restore raised OperationalError: no such table: user`. This is enough to fix it, because restore holds one statement. It gives no location.
- **Seed 4 (4):** `UsersDb.fingerprint raised RuntimeError: seeded after restore`, plus the same blocked line as M. It gives no location.

PORT_T
- **Seed 1 (5):** `… yields, … : return the value, or make app a class of Samples and Fingerprints, with the rest in discard`. It names the base classes and where the code after the yield goes. It gives no line, but the fixture is named and has one yield.
- **Seeds 2-4 (4 each):** these outputs are identical to Q's apart from temporary paths and the seed. I checked this with a diff.

**3. Strong and weak points**

- **ORIGINAL_pytest**
  - Strong: the source with a `>` marker, the exception type and file:line on every seed. In seed 4 the chain runs through the helper, with its locals.
  - Weak: seed 2 printed 355 lines, 12 full tracebacks for one fault. With no fingerprint, test_update is not blocked: it errors again.
- **PORT_K**
  - Strong: a yield fixture with cleanup works as in pytest (seed 1). Each notice names the fixture, the phase and the test.
  - Weak:
    - The notices come after the "32 passed" banner, and the run exits 0. The NOTES claim that a teardown exception is "only a printed notice" holds for flaskr too.
    - The notices drop the exception type and the line, so seed 4 says only "seeded".
    - `oxitest run --help` says `--tb` defaults to "detail", yet no teardown traceback was printed.
- **PORT_M**
  - Strong: every seed gets the exact file:line. I verified all four lines (35, 43, 46, 51). The count line and exit 1 flag the project errors, and the blocked line names the case and the stock.
  - Weak: "the fixture of a stock" needs FORM.md. Seed 1 also has the repetition shared by the three forms (below).
- **PORT_Q**
  - Strong: it names the class, the method and the exception type, with the same verdict and blocking as M.
  - Weak: no location anywhere, and the stock advice is jargon.
- **PORT_T**
  - Strong: seed 1's advice is the recipe that the shipped port itself uses.
  - Weak: no location on any seed. On seeds 2-4 it equals Q.
- **All three form runners:**
  - Seed 1 prints 25 refusal lines for one `yield`: one line for each route through `client`, `auth` and `app`.
  - The wording "the fixture of client through client" is hard to parse.
  - "seeded after restore" glues the context onto the exception message.

**5. Bugs and rough edges (not scored)**

- PASTE_stock.py and PASTE_fixture.py write to a hard-coded `/tmp/users-<key>.db`, which ignores TMPDIR. Ten such files were created; I removed those exact paths with `_review/cleanup_dbs.py`.
- PORT_K's NOTES name `tests/__fixtures__.py` and `tests/auth_actions.py`. The files are in `tests/flaskr/`.
- PORT_K's `-vv` printed only dots, no line for each test.
- The NOTES.md of M, Q and T are word for word the same.

I did not run the type checkers on any seeded copy. For K and pytest, seeds 2-4 have no built-in counterpart in seed 4's fingerprint, so those scores rest on the nearest code I wrote, as named above.
