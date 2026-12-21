All five versions report all six seeds as faults, so no cell is "no fault". Every run exits non-zero: 1 in most cases, 2 for the original at seed 4, and 3 for Q at seed 4.

K, M and T share the same FORM.md, NOTES.md, cases.py and test files (same md5). Only run.py differs, in how it handles Python's own suggestion and the notes from `add_note`:
- **K** adds Python's "Did you mean: 'x'?" to the error line and prints notes.
- **M** removes that text and prints it as an order, "write X, not Y". It also prints notes.
- **T** prints neither the suggestion nor the notes.

Seed 6 is the one case where Python's guess is wrong: it says 'patch' for 'fetch'. I followed the guess in copies of M and of the original. Both runs pass, and test_author_required's check reads a "405 Method Not Allowed" page. Q (oxitest) names the fixture when a fixture fails, but gives no file, no line, no exception type and no note. When the import fails, Q names no file at all.

**Where each seed sits.** In the original, seeds 1, 2, 4 and 5 go in conftest.py. In K, M and T they go in tests/flaskr/test_blog.py, and seed 5 uses `self.path` inside `App.sample`. In Q they go in tests/flaskr/__fixtures__.py. For seed 6, K, M and T have no read inside an assert, because the port moved the request into the act. The nearest line is test_blog.py:111, `index = client.get("/")`, and I seeded that line. Each run was the RUN.md command on a copy that had first run clean (exit 0), with its own TMPDIR.

## 1. Scores

| version | s1 | s2 | s3 | s4 | s5 | s6 |
|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 5 | 5 | 4 | 5 | 5 | 3 |
| PORT_K | 5 | 5 | 5 | 5 | 5 | 3 |
| PORT_M | 5 | 5 | 5 | 5 | 5 | 2 |
| PORT_T | 4 | 4 | 4 | 4 | 3 | 4 |
| PORT_Q | 3 | 3 | 4 | 2 | 2 | 4 |

The scale I used:
- **5:** the lines say what broke, where it is (a file and line, or a token that occurs once in a named file), and the fix, with nothing misleading.
- **4:** what and where, but the fix is left to the tester.
- **3:** a piece is missing or misleads.
- **2:** only a fragment.

## 2. Evidence, one line per seed

**ORIGINAL_pytest**
- s1: "ERROR at setup of test_index … `> return app.test_clint()` … AttributeError: 'Flask' object has no attribute 'test_clint'. Did you mean: 'test_client'? … tests/flaskr/conftest.py:38". This gives the fixture source, the line and the fix.
- s2: "`def app():` … `> get_db().executscript(_data_sql)` … Did you mean: 'executescript'? … conftest.py:26". Everything is there.
- s3: "`def test_index(client, auth):` `> response = clinet.get("/")` E NameError: name 'clinet' is not defined … test_blog.py:7". There is no "Did you mean", but the locals header shows `client = <FlaskClient …>` above.
- s4: "ERROR collecting tests/flaskr … tests/flaskr/conftest.py:6: in <module> from flaskr import create_ap … Did you mean: 'create_app'?". This gives the file, line and fix. Six importlib frames come before it.
- s5: "`> path = app.config["DATABSE"]` E KeyError: 'DATABSE' E create_app sets DATABASE from the test config … conftest.py:23". The note is shown.
- s6: "`> assert b'href="/1/update"' not in client.fetch("/").data` … no attribute 'fetch'. Did you mean: 'patch'? … test_blog.py:37". It points at the right line but suggests a wrong fix. With `patch`, the result is "12 passed".

**PORT_K**
- s1: "! test_index › inputs … project error: client raised AttributeError: … Did you mean: 'test_client'? / raised in client() at tests/flaskr/test_blog.py:54". This gives the fixture, line and fix.
- s2: "App.sample raised AttributeError … Did you mean: 'executescript'? / raised in sample() at test_blog.py:35". Everything is there.
- s3: "✗ test_index › act … the act raised NameError: name 'clinet' is not defined. Did you mean: 'client'? / at tests/flaskr/test_blog.py:76 logged_out = clinet.get("/")". Everything is there, and K gives a suggestion that pytest does not.
- s4: "── tests/flaskr/test_blog.py / ! the file is refused: importing it raised ImportError: cannot import name 'create_ap' … Did you mean: 'create_app'? / so none of its tests runs". This gives the file and the fix, but no line.
- s5: "App.sample raised KeyError: 'DATABSE' / create_app sets DATABASE from the test config / raised in sample() at test_blog.py:32". The note and line are shown.
- s6: "the act raised AttributeError: 'FlaskClient' object has no attribute 'fetch'. Did you mean: 'patch'? / at test_blog.py:111 index = client.fetch("/")". It points at the right line but carries Python's wrong guess.

**PORT_M**
- s1: "…no attribute 'test_clint' / raised in client() at test_blog.py:54 / write test_client, not test_clint". This is the most direct fix of any version.
- s2: "raised in sample() at test_blog.py:35 / write executescript, not executscript".
- s3: "at test_blog.py:76 logged_out = clinet.get("/") / write client, not clinet".
- s4: "the file is refused: … cannot import name 'create_ap' … / write create_app, not create_ap / so none of its tests runs". There is no line.
- s5: Same as K: the note and line 32 are shown.
- s6: "at test_blog.py:111 index = client.fetch("/") / write patch, not fetch". This is a wrong instruction from the runner. I ran it with `patch`: "✓ … not in index.data b'…405 Method Not Allowed…'", "12 passed", exit 0.

**PORT_T**
- s1: "project error: client raised AttributeError: 'Flask' object has no attribute 'test_clint' / raised in client() at test_blog.py:54". This gives what and where, but no fix.
- s2: "App.sample raised AttributeError: … 'executscript' / raised in sample() at test_blog.py:35". There is no fix.
- s3: "the act raised NameError: name 'clinet' is not defined / at test_blog.py:76 logged_out = clinet.get("/")". There is no fix.
- s4: "the file is refused: importing it raised ImportError: cannot import name 'create_ap' …". This names the file, but gives no line and no fix.
- s5: "App.sample raised KeyError: 'DATABSE' / raised in sample() at test_blog.py:32". T drops the author's note. The diff confirms it: `notes_of` is removed from T's run.py.
- s6: "the act raised AttributeError: … no attribute 'fetch' / at test_blog.py:111". There is no fix, and so nothing misleading.

**PORT_Q**
- s1: "ERROR …test_blog.py::test_index └ Error in fixture 'client': 'Flask' object has no attribute 'test_clint' │ Hint: check the fixture function body for the exception above." There is no AttributeError type, no file, no line and no fix, and nothing is printed "above".
- s2: "Error in fixture 'app': 'sqlite3.Connection' object has no attribute 'executscript'". Again there is no file, line or type.
- s3: "┌ …/test_blog.py:23 │ response = clinet.get("/") └ NameError: name 'clinet' is not defined". This gives what and where, but no fix.
- s4: "collected 0 items … COLLECTION ERRORS … ImportError: cannot import name 'create_ap' from 'flaskr' (…/app/flaskr/__init__.py)". There is no file of the tests, and the only path printed is the code under test.
- s5: "Error in fixture 'app': 'DATABSE'". There is no KeyError type, no note, no file and no line.
- s6: "┌ …/test_blog.py:65 │ assert b'href="/1/update"' not in client.fetch("/").data … └ AttributeError: … no attribute 'fetch'". This gives what and where, and no misleading guess.

## 3. Strong and weak points

**ORIGINAL_pytest**
- Strong: every report has the source with a caret, a `file:line`, and Python's suggestion. For a fixture fault it says "ERROR at setup", and it shows the note at s5.
- Weak:
  - It shows no suggestion for the NameError at s3.
  - It passes on the wrong 'patch' guess at s6.
  - It repeats the fixture fault 12 times: s1 is 200 lines and s2 is 272.
  - At s4 it stops the whole session ("Interrupted"), so loguru's 20 items do not run.

**PORT_K**
- Strong: every line has the fixture or the act line, and Python's suggestion is restored even where pytest has none (s3). The note is shown.
- Weak:
  - At s6 it carries the wrong guess.
  - At s4 there is no line number.
  - A fixture fault shows no source text, only `raised in client() at …:54`.

**PORT_M**
- Strong: "write X, not Y" is the plainest fix line of any version for seeds 1 to 4. The note is shown.
- Weak: at s6 it turns Python's heuristic into the runner's own order. Following it makes the test green on a 405 page. The 405 reading is visible in the ✓ line, but the run passes.

**PORT_T**
- Strong: the location is always exact, and it never misleads (s6 scores 4).
- Weak: it hides two things that the exception carries. Python's suggestion is gone at s1 to s4, and the author's `add_note` is gone at s5.

**PORT_Q**
- Strong: the reports of a fault in a test body (s3, s6) are short (22 lines) and exact, with the source line.
- Weak:
  - Fixture faults name only the fixture, with the exception type removed: s5 is just `'DATABSE'`.
  - The "Hint … the exception above" points at nothing.
  - At s4 no test file is named, and the whole run stops (collected 0, exit 3).

## 4. No sum, no ranking, no weighting.

## 5. Bugs and rough edges (not scored)

- **K, M and T sort test mistakes into different verdicts.** A raise in the act (s3, s6) counts as "✗ … 1 failed". FORM.md says "a failure is the code's" fault, yet the fault is the test's. A fixture raise counts as "12 refused · 12 project errors" for one typo. FORM gives "project error" only to discard, restore, fingerprint and unused suppressions.
- **K, M and T add noise.** Each case says "blocked: the act did not end as the test says" for each check, and "random was seeded … repeats it", even though the fault has nothing to do with random.
- **K, M and T count oddly at s4.** The count line drops to "20 cases" and adds "1 file refused".
- **Q at full verbosity.** `-vv` is "full" and `--tb` defaults to "detail", but a fixture fault still prints no frame.
- **Q's NOTES.md has a wrong path.** It puts the fixtures in `tests/__fixtures__.py`. They are in `tests/flaskr/__fixtures__.py`.
- **Python's suggestion at s6 is a trap.** The test passes with `patch` in both M and ORIGINAL (`_review/M_s6_patch`, `_review/ORIG_s6_patch`).

Everything is in /tmp/rate.1KgT2v/blind/rater2/_review/: the outputs in `out/<V>_s<N>.txt`, which start with the exit code, the seeded copies in `<V>_s<N>/`, and the script that made them, `seed.py`.

I did not run the type checkers. Seed 6 in K, M and T is my nearest equivalent (a line in the act, not in an assert), because those ports have no direct counterpart.
