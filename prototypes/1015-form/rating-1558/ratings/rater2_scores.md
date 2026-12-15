All four form ports (K, M, T, W) caught every one of the nine seeds. Each printed the fault at the fixture, stock or `use(…)` that holds it, by name, and each run exited 1. The four runners differ only in their wording: a `diff` of the four `run.py` files shows only message strings changed. K has the barest lines. T adds the def's `file:line` to async faults. M adds a remedy ("did you mean app?", "give each value a stock of its own, as a subclass of App", "make sample return the value"). W has both. pytest and oxitest show three of the five seeds at the wrong place: in the consumer (a test or a fixture that uses the faulty one), as a misdescription, or as a warning in a green run. In oxitest, the misspelled fixture name of seed 5 is no fault, because the fixture is injected by its type.

Scale used (mine): 5 = the line names what went wrong, which fixture, where, and how to fix it. 4 = one of "where" or "how" is missing. 3 = both are missing, or the given "how" does not fix the fault. 2 = a symptom at the wrong layer, or a misdescription. 1 = silent.

## 1. Table

| version | s1 | s2 | s3 | s4 | s5 | s6 | s7 | s8 | s9 |
|---|---|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 3 | 2 | 2 | 3 | 3 | not scored | not scored | not scored | not scored |
| PORT_K | 4 | 4 | 3 | 3 | 4 | 4 | 3 | 5 | 5 |
| PORT_M | 4 | 4 | 4 | 4 | 5 | 5 | 4 | 5 | 5 |
| PORT_Q (oxitest) | 3 | 2 | 2 | 2 | no fault | not scored | not scored | not scored | not scored |
| PORT_T | 5 | 5 | 4 | 4 | 4 | 4 | 3 | 5 | 5 |
| PORT_W | 5 | 5 | 5 | 5 | 5 | 5 | 4 | 5 | 5 |

**Seeds I chose for pytest and oxitest:**
- **pytest seed 5:** a misspelled argname in an indirect parametrize that overrides a fixture, `@pytest.mark.parametrize("ap", [None], indirect=True)` on `test_login_required`. pytest cannot scope it to one case.
- **oxitest seeds 1 to 3:** as given, in `tests/flaskr/__fixtures__.py`.
- **oxitest seed 4:** `app` written back as a yield fixture (mkstemp, `yield app`), with the teardown in `async def close_database` and called with no await. A control, the same fixture with a sync teardown, passed 32 and left 0 files.
- **oxitest seed 5:** the input of `client` misspelled, `def client(ap: Fixture[Flask])`.

## 2. Evidence (outputs are in `_review/out_<V>_s<N>.txt`)

**ORIGINAL_pytest**
- s1 (3): The first item says "'test_index' requested an async fixture 'client', with no plugin or hook that handled it. This is an error…", with a docs link. It gives no line and no fix. The other 11 items print a bare `AssertionError` at `_pytest/fixtures.py:1290` (`assert not self._finalizers`). Exit 1.
- s2 (2): `AttributeError: 'coroutine' object has no attribute 'get'` at `test_blog.py:7`, which is in the test. The locals show `client = <coroutine object open_client …>`. 12 failed, exit 1.
- s3 (2): "ERROR at setup", `conftest.py:41` in `client`, `app = <coroutine object load_data …>`, AttributeError `test_client`. This is the consumer, not `app`. A stray "coroutine 'load_data' was never awaited" sits on a loguru PASSED line.
- s4 (3): "32 passed, 12 warnings", exit 0. The warnings summary gives `conftest.py:36: RuntimeWarning: coroutine 'close_database' was never awaited / close_database(db_fd, db_path)`. 12 database files were left in TMPDIR (measured).
- s5 (3): "In tests/flaskr/test_blog.py::test_login_required: function uses no fixture 'ap'". No line, no hint, and collection is interrupted: 0 items ran, exit 2.

**PORT_K**
- s1 (4): "client, the fixture of client, is async, and the runner runs no async fixture yet: make client a sync function". No location. 12 refused before the run.
- s2 (4): "project error: client, the fixture of client, gave a coroutine, … make client return the value". No location.
- s3 (3): "project error: App.sample gave a coroutine, and the runner runs no async method yet". No location, no fix.
- s4 (3): "⚠ project error: App.discard gave a coroutine, and the runner runs no async method yet". The cases pass, the count says "12 project errors", exit 1.
- s5 (4): "use(client, …) gives ap, which is no parameter of client (line 93)". No hint.
- s6 (4): "[stock-parameter-set] use(App, …) sets config, a parameter of the stock App (line 137)". No fix.
- s7 (3): "[value-by-position] … name it: config=… (line 137); [stock-parameter-set] … (line 137)". Following the only fix given leads to the s6 refusal.
- s8 (5): "database, the fixture of client through client → App, yields at tests/flaskr/test_blog.py:24, … return the value, or make database a class of Samples and Fingerprints, with the rest in discard".
- s9 (5): "[value-by-position] use(client, …) gives 1 value by position; name it: app=… (tests/flaskr/fixtures.py:69)". 9 refused, `test_login_required` ran.

**PORT_M**
- s1 (4): Same as K.
- s2 (4): Same as K.
- s3 (4): Adds "…: make sample return the value". No location.
- s4 (4): Adds "…: make discard do its work with no coroutine".
- s5 (5): Adds "…(line 93): did you mean app?".
- s6 (5): Adds "…: give each value a stock of its own, as a subclass of App".
- s7 (4): Both fixes, but both faults sit on one line with nested "; " separators. The first fix is moot once the second is followed.
- s8 (5) and s9 (5): Identical to K (diffed).

**PORT_T**
- s1 (5): "client at tests/flaskr/test_blog.py:52, the fixture of client, is async, … make client a sync function".
- s2 (5): "client at tests/flaskr/test_blog.py:56 … gave a coroutine … make client return the value".
- s3 (4): "App.sample at tests/flaskr/test_blog.py:33 gave a coroutine…". No fix.
- s4 (4): "App.discard at tests/flaskr/test_blog.py:44 gave a coroutine…". No fix.
- s5 (4), s6 (4), s7 (3): Same as K.
- s8 (5) and s9 (5): Identical to K.

**PORT_W**
- s1 (5) and s2 (5): Same as T.
- s3 (5): "App.sample at …:33 gave a coroutine … make sample return the value".
- s4 (5): "App.discard at …:44 … make discard do its work with no coroutine".
- s5 (5) and s6 (5): Same as M.
- s7 (4): Same as M.
- s8 (5) and s9 (5): Same as K.

**PORT_Q (oxitest)**
- s1 (3): Three items get "async fixture 'client' cannot be used by sync test 'test_login_required' — make the test async def". Nine get "Error in fixture 'auth': sync fixture 'auth' cannot depend on async fixture 'client'", plus "Hint: check the fixture function body for the exception above…", but no exception is printed above it. No location. The fix moves the async up to the tests instead of removing it from `client`.
- s2 (2): The same lines call `client`, which is a sync `def`, an "async fixture". `open_client` is not named, and "make the test async def" points away from the fault.
- s3 (2): "Error in fixture 'client': sync fixture 'client' cannot depend on async fixture 'app'" ×12. It frames the error in `client`, calls `app` async (it is not), and gives no fix.
- s4 (2): The report says "32 passed", exit 0. Only raw Python warnings show the fault: "__fixtures__.py:47: RuntimeWarning: coroutine 'close_database' was never awaited" ×12, before the progress dots. The summary line has no warning count. 12 database files were left.
- s5 (no fault): 32 passed, exit 0. `ap: Fixture[Flask]` still received the app, so injection goes by type.

## 3. Strong and weak points

- **ORIGINAL_pytest**
  - Strong: the tracebacks' locals name the coroutine's source (`open_client`, `load_data`), which no form port does. The s4 summary gives the exact `file:line` and the call.
  - Weak: s2 and s3 surface in a consumer as an AttributeError. In s1, 11 of 12 items show a pytest-internal AssertionError. s4 is green with leaked files. s5 stops the whole session with no line.
- **PORT_K**
  - Strong: every seed is caught at the right fixture or `use`, with exit 1. s8 and s9 are complete, including the fixture trail and a location in another file.
  - Weak: no def location for async faults, no fix for an async method or a stock parameter, no "did you mean" in s5.
- **PORT_M**
  - Strong: a concrete fix on every seed.
  - Weak: no def location on s1 to s4. The two faults of s7 share one line.
- **PORT_T**
  - Strong: a def location on every async seed (`:52`, `:56`, `:33`, `:44`, all verified correct).
  - Weak: no fix for s3, s4 and s6, and no hint for s5.
- **PORT_W**
  - Strong: both the location and the fix. The only gap is the s7 layout.
- **All four form ports**
  - Weak: one fixture fault is repeated 12 times, once per case. s2 and s3 are marked "!" (refused) and also "project error", and the count line counts both ("12 refused · … · 12 project errors"). A fixture fault prints "random was seeded … repeats it", though random plays no part. s8 reads "the fixture of client through client → App", naming `client` twice. None names the inner async function.
- **PORT_Q**
  - Strong: oxitest knows about async, and s1 names both the async fixture and its sync consumer.
  - Weak: a sync `def` that returns a coroutine is called an async fixture. The fixes point at the tests. A generic Hint refers to an exception that is not printed. Fixtures get no `file:line`. s4 is silent in the report, and s5 is not a fault.

## 4. No sum, ranking or weighting is given.

## 5. Bugs and rough edges (not scored)
- **pytest 9.2.0:** after the first async-fixture error, the next 11 items fail on pytest's own `assert not self._finalizers` (`_pytest/fixtures.py:1290`).
- **oxitest left temporary directories:** when a fixture downstream fails, its `TempDir` folders stay in TMPDIR (9, 9 and 12 `app_*` folders in s1, s2 and s3). The baseline and the s4 control left 0. This contradicts PORT_Q NOTES ("oxitest removes the directory at the `app` fixture's boundary").
- **oxitest stray warning:** s1 prints a raw "coroutine 'client' was never awaited" from `oxitest/_bridge/executor.py:257`.
- **PORT_Q NOTES paths are wrong:** they give `tests/__fixtures__.py` and `tests/auth_actions.py`; the files are under `tests/flaskr/`.
- **Form ports' "project error" label:** a fixture that gives a coroutine is labelled "project error", but FORM.md:191 and :216 define project errors only as a raising discard, restore or fingerprint, and a suppression that suppresses nothing.
- **FORM.md:230 and the K/T hint:** the rule promises "a misspelled or missing input (with a hint)", but K and T print no hint for the misspelled fixture key of s5.
- **FORM.md:229 omits async fixtures:** the runner refuses them before the run, but the list of pre-run refusals does not name them.
- **Seed 9 is accepted:** a fixtures module imported with `from fixtures import …` runs with no fault. No rule says where fixtures live (NOTES finding 5 holds).

Not done: I did not run the type checkers, and I did not read oxitest's own docs, because they are outside my folder (reading the venv was denied). Because of that, my oxitest seeds 4 and 5 are inferred from behaviour. A per-case fixture override in oxitest, if one exists, could be a nearer seed 5.

All my seeded files, run scripts and outputs are under `/tmp/claude-1558/eval/blind/rater2/_review/`.
