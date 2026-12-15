The four form ports (K, M, Q, W) use the same tests and the same runner. Only the words of five message templates differ. I diffed run.py: K differs from the others only at run.py:836, 875, 882, 2439 and 2447. The differences are two: whether an async-fixture or async-stock line gives the file:line of the definition, and whether a line ends with a fix:
- K gives the location, and a fix on some lines.
- M gives both.
- Q gives the fix but leaves the location out of the async lines.
- W leaves out both on those lines.

On seeds 8 and 9 all four print the same line. pytest and oxitest mostly describe the effect ("'coroutine' object has no attribute…", "async fixture"), not the fixture that is wrong. Both pass seed 4 (exit 0), with only Python's RuntimeWarning.

How I scored: a 5 says what went wrong, names the fixture, stock or `use(…)` with its file:line, and gives a correct change. I took 1 point off for each of these: no location for the faulty definition; no fix, or a fix that points the wrong way; a line that points at a consumer or misdescribes the fault; a mislabel or cascade that hides the real line; exit 0. Every run kept its output and exit code under `/tmp/claude-1558/eval/blind/rater3/_review/out/` (seed sources are in `_review/seeds/`).

**1. Table**

| version | s1 | s2 | s3 | s4 | s5 | s6 | s7 | s8 | s9 |
|---|---|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 3 | 2 | 3 | 3 | 4 | not scored | not scored | not scored | not scored |
| PORT_K | 5 | 4 | 3 | 4 | 4 | 4 | 4 | 5 | 5 |
| PORT_M | 5 | 4 | 4 | 5 | 5 | 5 | 5 | 5 | 5 |
| PORT_Q | 4 | 3 | 3 | 4 | 5 | 5 | 5 | 5 | 5 |
| PORT_T (oxitest) | 3 | 2 | 2 | 3 | no fault | not scored | not scored | not scored | not scored |
| PORT_W | 4 | 3 | 2 | 3 | 4 | 4 | 4 | 5 | 5 |

Every seeded run exited 1, except: pytest s4 (exit 0), oxitest s4 (exit 0) and oxitest s5 (exit 0).

**2. Evidence**

ORIGINAL_pytest
- s1 = 3. The first ERROR says `'test_index' requested an async fixture 'client', with no plugin or hook that handled it… See: https://docs.pytest.org/…#sync-test-depending-on-async-fixture`. That gives what and which fixture, but no file:line, and the fix only through the link. The other 11 errors are pytest's own `assert not self._finalizers` → `AssertionError` (`_pytest/fixtures.py:1290`), and the summary shows `- AssertionError` for 11 of the 12 items.
- s2 = 2. The items show as FAILED in the test body, not as setup errors: `E AttributeError: 'coroutine' object has no attribute 'get'` at `tests/flaskr/test_blog.py:7`, and at `conftest.py:56` (`AuthActions.login`) for 8 items. Only the frame repr `client = <coroutine object open_client…>` and a stray `RuntimeWarning: coroutine 'open_client' was never awaited` hint at the cause. It does not name the `client` fixture and gives no fix.
- s3 = 3. `ERROR at setup of test_index … app = <coroutine object load_data…> … def client(app): > return app.test_client() E AttributeError: 'coroutine' object has no attribute 'test_client' tests/flaskr/conftest.py:41`. It points at the consumer (`client`). The repr names `load_data`. No fix.
- s4 = 3. Exit 0, `32 passed, 12 warnings`. The warnings summary says `conftest.py:36: RuntimeWarning: coroutine 'close_database' was never awaited / close_database(db_fd, db_path)`: the exact site, but no fix, and the run is green. 12 temp DB files were left in my TMPDIR (I counted them).
- s5 = 4. Nearest fault: `def client(ap):` in conftest. Output: `E fixture 'ap' not found / > available fixtures: app, auth, … / conftest.py:35 def client(ap):`. It gives what, which and where. The fix comes only from reading the list; there is no "did you mean".

PORT_K
- s1 = 5: `client at tests/flaskr/test_blog.py:52, the fixture of client, is async, and the runner runs no async fixture yet: make client a sync function`.
- s2 = 4: `what project error: client at tests/flaskr/test_blog.py:56, the fixture of client, gave a coroutine, …: make client return the value`. Everything is there, but a refused (`!`) case is labelled "project error". The count line is `12 refused · … · 12 project errors`, and a `--seed N … repeats it` line appears that does not apply.
- s3 = 3: `project error: App.sample at tests/flaskr/test_blog.py:33 gave a coroutine, and the runner runs no async method yet`. Where, but no change, and the same mislabel.
- s4 = 4: `⚠ project error: App.discard at tests/flaskr/test_blog.py:45 gave a coroutine, and the runner runs no async method yet`. Exit 1 with `32 passed · … · 12 project errors`. The label is correct here. No change.
- s5 = 4: `use(client, …) gives ap, which is no parameter of client (line 93)`. Does not give the right name.
- s6 = 4: `[stock-parameter-set] use(App, …) sets config, a parameter of the stock App (line 137)`. No change.
- s7 = 4: `[value-by-position] use(App, …) gives 1 value by position; name it: config=… (line 137); [stock-parameter-set] … (line 137)`. Both faults at once, but a fix for the first only.
- s8 = 5: `database, the fixture of client through client → App, yields at tests/flaskr/test_blog.py:24, … return the value, or make database a class of Samples and Fingerprints, with the rest in discard`.
- s9 = 5: `[value-by-position] use(client, …) gives 1 value by position; name it: app=… (tests/flaskr/fixtures.py:67)`.

PORT_M: the same lines as K, plus fixes.
- s1 = 5 and s2 = 4: the same lines as K.
- s3 = 4: adds `: make sample return the value`. Still has the mislabel.
- s4 = 5: adds `: make discard do its work with no coroutine`.
- s5 = 5: `… (line 93): did you mean app?`
- s6 = 5: `… (line 137): give each value a stock of its own, as a subclass of App`.
- s7 = 5: both faults, each with a fix.
- s8 = 5 and s9 = 5: the same lines as K.

PORT_Q
- s1 = 4: `client, the fixture of client, is async, …: make client a sync function`. No file:line.
- s2 = 3: `project error: client, the fixture of client, gave a coroutine, …: make client return the value`. No location, plus the mislabel.
- s3 = 3: `project error: App.sample gave a coroutine, …: make sample return the value`.
- s4 = 4: `⚠ project error: App.discard gave a coroutine, …: make discard do its work with no coroutine`.
- s5 to s7 = 5: the same lines as M. The `use(…)` lines keep `(line N)`.
- s8 = 5 and s9 = 5: the same lines as K.

PORT_W
- s1 = 4 and s2 = 3: the same lines as Q.
- s3 = 2: `project error: App.sample gave a coroutine, and the runner runs no async method yet`. No location, no change, plus the mislabel.
- s4 = 3: `⚠ project error: App.discard gave a coroutine, and the runner runs no async method yet`.
- s5 to s7 = 4: the same lines as K.
- s8 = 5 and s9 = 5.

PORT_T (oxitest)
- s1 = 3. Two lines. On 3 items: `async fixture 'client' cannot be used by sync test 'test_login_required' — make the test async def`. On 9 items: `Error in fixture 'auth': sync fixture 'auth' cannot depend on async fixture 'client' │ Hint: check the fixture function body for the exception above. If using a yield fixture, the error is in setup (before yield).` There is also a RuntimeWarning from `oxitest/_bridge/executor.py:257`. It names `client`, but gives no file:line, and the fix points at the test, not at the fixture.
- s2 = 2. The same two lines: it calls a plain `def client` (which returns `open_client(app)`) an "async fixture". The fix points the wrong way, and `open_client` is never named.
- s3 = 2: `sync fixture 'client' cannot depend on async fixture 'app'`, with the same generic Hint, 12 times. Right fixture, wrong description (`app` is a plain def). No fix, and `load_data` is not named.
- s4 = 3. Nearest fault: I made `app` a yield fixture whose teardown calls `async close_database(app)` with no await. Control, with a sync `close_database`: 32 passed, no warning. Seeded run: exit 0, `32 passed`, and 12 raw `__fixtures__.py:45: RuntimeWarning: coroutine 'close_database' was never awaited / close_database(app)`.
- s5 = no fault. Nearest fault: `def client(ap: Fixture[Flask])`. Result: 32 passed, exit 0, because oxitest resolved `ap` by its type. In a probe I did not score, `ap: Fixture[str]` gave `fixture 'ap' not found. Hint: declare it with @oxi.fixture…`.

**3. Strong and weak points**

- **ORIGINAL_pytest.**
  - Strong: s5 names the conftest file:line and lists the fixture that exists. The repr in s2 and s3 leaks the helper's name (`open_client`, `load_data`).
  - Weak: it describes effects at the consumer (`test_blog.py:7`, `conftest.py:41`, `:56`). In s1 a cascade of pytest-internal AssertionErrors follows one good line. s4 is green and leaves 12 DB files behind.
- **PORT_K.**
  - Strong: every fixture or stock line gives the file:line of the definition (`:52`, `:56`, `:33`, `:45`, `fixtures.py:67`). s7 reports both faults in one pass.
  - Weak: there is no fix on the async stock-method lines (s3, s4), on the misnamed key (s5), or on stock-parameter-set (s6, s7).
- **PORT_M.**
  - Strong: location and fix on every line. `did you mean app?` and `make discard do its work with no coroutine` go straight to the edit.
  - Weak: s2 and s3 carry the "project error" label on a refused case. No form port names the async helper itself (`open_client`, `load_data`, `close_database`); each names the fixture or method that returned the coroutine.
- **PORT_Q.**
  - Strong: the fixes are the same as M's.
  - Weak: the async lines name `client` or `App.sample` only by name. Here that is a one-grep step, but with fixtures imported from another module (seed 9's layout) the name alone tells less.
- **PORT_W.**
  - Strong: the `use(…)` lines and seeds 8 and 9 match K.
  - Weak: s3 and s4 give neither location nor fix: `App.sample gave a coroutine, and the runner runs no async method yet`.
- **PORT_T.**
  - Strong: it names a fixture in every line, and the probe's not-found Hint is concrete.
  - Weak: it calls a sync fixture that returns a coroutine "async" (s2, s3). "make the test async def" points away from the fixture. The Hint refers to "the exception above" when there is none. It gives no file:line, and s4 passes.

**4.** I give no sum, ranking or weighting.

**5. Rough edges (not scored)**
- All form runners: in s2 and s3, a refused case is labelled "project error" and counted twice (`12 refused · 0 blocked · 12 project errors`). A `random was seeded… --seed N repeats it` line is printed under fixture-build refusals, where `random` plays no part.
- All form runners, s8: the trail wording `database, the fixture of client through client → App` reads as if `database` were the fixture of `client`.
- pytest 9.2.0, s1: after the first async-fixture error, the next 11 items crash inside pytest (`_pytest/fixtures.py:1290 assert not self._finalizers`).
- pytest s2: the RuntimeWarning text is spliced into the middle of a traceback line.
- oxitest: it injects by type when the name is unknown, so a misspelled fixture input with the right type is accepted silently. s1 prints a RuntimeWarning from oxitest's own `executor.py:257`.
- PORT_T `NOTES.md` puts the fixtures at `tests/__fixtures__.py` and `tests/auth_actions.py`. They are actually in `tests/flaskr/`.

I did not run the type checkers, because criterion 8 covers only runner output. The seeds for pytest s5, oxitest s4 and oxitest s5 are my own choice of "nearest fault", and the oxitest s4 seed also turns `app` into a yield fixture. The other raters may have chosen different seeds there.
