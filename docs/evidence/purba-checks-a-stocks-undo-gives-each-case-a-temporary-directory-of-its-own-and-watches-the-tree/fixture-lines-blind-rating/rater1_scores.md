Rater 1 report: criterion 8, what the printed line tells a tester about a wrong fixture

I ran all 54 seeded copies. K, M, Q and W hold the same test files and the same FORM.md. Their runners differ only in about five message strings (run.py lines 836, 875-884, 891, 2448 and 2456). Where they differ, the scores differ.
- K adds a file:line and a fix to each async line, a "did you mean" for a wrong key, and advice for a stock parameter.
- M has the fixes but no file:line on async lines.
- Q has the file:line but none of those fixes.
- W has neither.
- On seeds 8 and 9 all four print the same line, and that line is complete. I checked this: I followed each line's fix, and the run then passed with exit 0.
- pytest and oxitest name the fault, but mostly at the place that used the bad value, not at the fixture itself. Neither suggests a fix.
- oxitest calls a sync fixture that returns a coroutine an "async fixture". It also accepts a misspelt fixture parameter without any error.

All outputs are in `/tmp/claude-1558/eval/blind/rater1/_review/<VERSION>_s<N>/_out.txt`. The seed files are in `_review/seeds/`.

1. Table (5 = best)

| version | s1 | s2 | s3 | s4 | s5 | s6 | s7 | s8 | s9 |
|---|---|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 3 | 3 | 3 | 3 | 3 | not scored | not scored | not scored | not scored |
| PORT_T (oxitest) | 3 | 2 | 2 | 3 | no fault | not scored | not scored | not scored | not scored |
| PORT_K | 5 | 5 | 5 | 5 | 5 | 4 | 4 | 5 | 5 |
| PORT_M | 4 | 4 | 4 | 4 | 5 | 4 | 4 | 5 | 5 |
| PORT_Q | 5 | 5 | 4 | 4 | 4 | 3 | 3 | 5 | 5 |
| PORT_W | 4 | 4 | 3 | 3 | 4 | 3 | 3 | 5 | 5 |

How I scored:
- **5:** the line says what went wrong, names the fixture, stock or `use(…)` with its location, and gives a fix that works.
- **4:** one of those is missing, or the fix is only part of the fix.
- **3:** the line says what and which by name only, with no fix, or with noise that the tester must see past.
- **2:** the line names the wrong thing or describes it wrongly.

Exit codes:
- pytest: s1=1, s2=1, s3=1, s4=0, s5=2.
- oxitest: s1=1, s2=1, s3=1, s4=0, s5=0.
- K, M, Q and W: 1 on every seed.

2. Evidence for each score

**ORIGINAL_pytest** (the seeds are in conftest.py)
- s1 (3): the first error says `'test_index' requested an async fixture 'client', with no plugin or hook that handled it... See: <doc url>`. This tells what and which, with no file:line and no fix. The other 11 errors are a pytest-internal `assert not self._finalizers` failure (`_pytest/fixtures.py:1290`), each with a traceback of about 120 lines. The summary shows `- AssertionError` for those 11.
- s2 (3): `client = <coroutine object open_client …>`, then `E AttributeError: 'coroutine' object has no attribute 'get'` at `test_blog.py:7`, and `RuntimeWarning: coroutine 'open_client' was never awaited`. The tester must work out from the local variable that the fixture is at fault. No fix is given.
- s3 (3): the error points at the fixture that used the value, `client`, at `conftest.py:41`, with `app = <coroutine object load_data …>`. It does not name `app` as the fixture to change.
- s4 (3): the run gives `32 passed, 12 warnings` and exits 0. The warning summary says `conftest.py:36: RuntimeWarning: coroutine 'close_database' was never awaited` and shows the call. The location is exact, but the run is green. 12 temporary database files stayed in TMPDIR (measured).
- s5, nearest fault (3): I added `@pytest.mark.parametrize("ap", [None], indirect=True)`, which names a misspelt fixture for the test's cases. pytest printed `In tests/flaskr/test_blog.py::test_login_required: function uses no fixture 'ap'`. There is no line number and no "did you mean". Collection was interrupted, so 0 of 32 items ran.

**PORT_T (oxitest)** (the seeds are in `tests/flaskr/__fixtures__.py`)
- s1 (3): `async fixture 'client' cannot be used by sync test 'test_login_required' — make the test async def`. The fix it suggests goes the other way: it changes the test, not the fixture. On 9 of the 12 items the line is `sync fixture 'auth' cannot depend on async fixture 'client'`, followed by `Hint: check the fixture function body for the exception above. If using a yield fixture…`, which does not apply. No fixture gets a file:line.
- s2 (2): oxitest prints the same "async fixture 'client'" lines. But `client` is a plain `def`, and `open_client` is never named, so the line describes the fault wrongly.
- s3 (2): `sync fixture 'client' cannot depend on async fixture 'app'`. Again `app` is a plain `def`, and `load_data` is not named.
- s4, nearest fault (3): I made `app` a yield fixture whose teardown calls `close_database(app)` with no `await`. oxitest printed `__fixtures__.py:44: RuntimeWarning: coroutine 'close_database' was never awaited` 12 times, before the progress dots. Then `32 passed`, exit 0.
- s5, nearest fault (no fault): I renamed the parameter to `def client(ap: Fixture[Flask])`. The run gave `32 passed`, exit 0. A second probe with `zz: Fixture[Flask]` also passed, so oxitest finds the fixture by its type, and a misspelt name is not a fault.

**PORT_K**
- s1 (5): `client at tests/flaskr/test_blog.py:52, the fixture of client, is async, and the runner runs no async fixture yet: make client a sync function`.
- s2 (5): `client at …:56, the fixture of client, gave a coroutine, … make client return the value`.
- s3 (5): `App.sample at …:33 gave a coroutine, … make sample return the value`.
- s4 (5): `⚠ project error: App.discard at …:44 gave a coroutine, … make discard do its work with no coroutine`. The count line adds `12 project errors`, and the run exits 1 although all 32 cases passed.
- s5 (5): `use(client, …) gives ap, which is no parameter of client (line 93): did you mean app?`.
- s6 (4): `[stock-parameter-set] use(App, …) sets config, a parameter of the stock App (line 137): give each value a stock of its own, as a subclass of App`. I followed the advice with `class OtherApp(App)` and `app=use(OtherApp)`. The result was `✗ test_create › count == 2 … reading 1 (int)`, because `client` and `auth` still used `App`. The run passed only after I also wrote `client=use(client, app=use(OtherApp))`. So the advice is only half the fix.
- s7 (4): one line holds both faults, joined by `; `. The first says `[value-by-position] … name it: config=… (line 137)`, and the second is the same stock-parameter line as s6.
- s8 (5): `database, the fixture of client through client → App, yields at …:24, and the runner runs nothing after a yield: return the value, or make database a class of Samples and Fingerprints…`. I followed "return the value", and all 32 passed with exit 0.
- s9 (5): `[value-by-position] use(client, …) gives 1 value by position; name it: app=… (tests/flaskr/fixtures.py:63)`. The line points into the other file. I followed the fix, and all 32 passed with exit 0.

**PORT_M**
- s1 to s4 (4 each): the lines are the same as K but have no location. For example: `client, the fixture of client, is async, … make client a sync function` and `App.sample gave a coroutine, … make sample return the value`.
- s5 (5): the same as K, with `did you mean app?`.
- s6 and s7 (4 each): the same advice as K, with the same gap.
- s8 and s9 (5 each): the same as K.

**PORT_Q**
- s1 and s2 (5 each): the same as K, with location and fix.
- s3 and s4 (4 each): `App.sample at …:33 gave a coroutine, and the runner runs no async method yet`. The location is there, but there is no fix.
- s5 (4): `… which is no parameter of client (line 93)`, with no suggestion.
- s6 (3): `[stock-parameter-set] use(App, …) sets config, a parameter of the stock App (line 137)`. The line does not say why this is wrong or what to do instead.
- s7 (3): the value-by-position part gives `name it: config=…`, but the fault that blocks the case gets no fix.
- s8 and s9 (5 each): the same as K.

**PORT_W**
- s1 and s2 (4 each): a fix, but no location.
- s3 and s4 (3 each): `App.sample gave a coroutine, and the runner runs no async method yet`, and `App.discard …` with the same words. No location and no fix.
- s5 (4), s6 (3), s7 (3): the same as Q.
- s8 and s9 (5 each): the same as K.

3. Strong and weak points

- **ORIGINAL_pytest.**
  - Strong: the local-variable dump names the helper (`<coroutine object open_client>`), and the seed 4 warning gives an exact file:line.
  - Weak: no line ever suggests a fix. On seeds 2 and 3 the report is at the fixture or test that used the value, not at the fixture to change. On seed 1, 11 of 12 reports are pytest's own internal error. Seed 4 exits 0 and leaves 12 temporary files.
- **PORT_T (oxitest).**
  - Strong: the lines are short, each item has one, and on seed 1 the fault is named correctly.
  - Weak: on seeds 2 and 3 a returned coroutine is called an "async fixture", and the helper is never named. The "yield fixture" hint is boilerplate that does not apply. No fixture gets a location. Seed 4 exits 0. A misspelt fixture name is not caught.
- **PORT_K.**
  - Strong: each fixture line has a location, the fault, and a fix. Seed 9 gives the location in the other file.
  - Weak: the stock-parameter advice (s6, s7) is half the fix, and following it gives a check failure that blames the app code. Seed 7 puts two faults on one long line. Refusals carry `random was seeded for this case; … repeats it`, although these faults have nothing to do with random.
- **PORT_M.**
  - Strong: the same fixes as K, and "did you mean".
  - Weak: no location on the async lines. "client, the fixture of client" is ambiguous without one.
  - It shares K's stock-advice gap.
- **PORT_Q.**
  - Strong: a location on every line.
  - Weak: no fix for an async stock method, no suggestion for a misspelt key, and no reason or alternative for a stock-parameter fault.
- **PORT_W.**
  - Weak: no location and no fix on async lines, and no suggestion or stock advice.
  - Strong: seeds 8 and 9 are complete, because those lines are the same in all four runners.

4. No sum, ranking or weighting is given.

5. Bugs and rough edges (not scored)

- **pytest 9.2.0:** after the first async-fixture error, the next 11 items fail with an internal `AssertionError` at `_pytest/fixtures.py:1290`.
- **oxitest leaves directories behind:** when a fixture errors, its `app_*` temporary directories stay in TMPDIR. I measured 9, 9 and 12 left for seeds 1, 2 and 3.
- **oxitest NOTES.md** places the fixtures in `tests/__fixtures__.py`. They are actually in `tests/flaskr/__fixtures__.py`.
- **Form runners:**
  - A fixture that gives a coroutine is counted as both `refused` and a `project error`. FORM.md defines a project error only for discard, restore, fingerprint, and a suppression that suppresses nothing.
  - FORM.md has no rule about async fixtures, so the printed line is the tester's only guide.

I did not run the type checkers, because this criterion scores only the runner's output. Outside my folder, I listed only the venv's package names and read no venv source.
