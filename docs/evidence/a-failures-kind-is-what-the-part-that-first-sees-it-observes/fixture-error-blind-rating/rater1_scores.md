# Rater 1: the report, as the rater gave it

KEY (not seen by the rater): sketch=M where=Q way-out=W both=K oxitest=T

## Rater 1: what each version prints when a fixture, stock or case is written wrong

K, M, Q and W are one form. Their test files, FORM.md and NOTES.md are byte-identical. Only `run.py` differs, in three message templates (run.py:889-899 and 2667-2668):
- **K** has the file:line and a fix hint on the missing-default and cycle messages, plus a "raised in" line on a fixture that raises.
- **Q** has the file:line and "raised in", but no fix hint.
- **W** has the fix hints, but no file:line and no "raised in".
- **M** has none of these.

So K, M, Q and W print the same text on seeds 5 and 6, and differ on seeds 1 to 4. T (oxitest) tells the least: it never prints a fixture's file:line. On seed 4 it drops the exception type, and on seed 2 it prints a wrong cycle path. pytest shows the source and Python's "Did you mean", and repeats the same error once per test (12 times).

Each seed was run alone, in a copy under `_review/`, with its own `TMPDIR`. Raw output is in `_review/out/<VERSION>_s<N>.txt` and the seeded files are in `_review/seeds/`. All six unchanged versions pass: 32 of 32, exit 0.

### 1. Scores

| version | s1 | s2 | s3 | s4 | s5 | s6 |
|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | 4 | 5 | 5 | no fault (nearest) | 4 (nearest) |
| PORT_K | 5 | 5 | 4 | 4 | 5 | 5 |
| PORT_M | 3 | 3 | 3 | 3 | 5 | 5 |
| PORT_Q | 4 | 4 | 4 | 4 | 5 | 5 |
| PORT_T | no fault | 2 | 3 | 2 | no fault (nearest) | 4 (nearest) |
| PORT_W | 4 | 4 | 3 | 3 | 5 | 5 |

### 2. Evidence for each score

**ORIGINAL_pytest**
- s1 (`def client(ap)`), exit 1, 12 errors: `def client(ap): E fixture 'ap' not found > available fixtures: app, auth, …` at conftest.py:35. It names the fixture and the bad name, and the list shows `app`. It does not say "rename".
- s2 (`client(app, auth)`), exit 1: `recursive dependency involving fixture 'client' detected`, with the chain `def client(app, auth):` at conftest.py:35 and `def auth(client):` at :60. Both edges are shown with their source. There is no fix.
- s3, exit 1: `> return app.test_clint()` `E AttributeError: … Did you mean: 'test_client'?` at conftest.py:38. It tells what, where and the fix.
- s4, exit 1: `> path = app.config["DATABSE"]` `E KeyError: 'DATABSE'` at conftest.py:22. The printed source has `"DATABASE"` two lines above, so the fix is visible.
- s5: no counterpart. Nearest: a list comprehension spliced into the parametrize list. 32 passed, exit 0, no fault.
- s6: no counterpart. Nearest: two stacked `parametrize("client", [...], indirect=True)` on the test. Exit 2: `test_blog.py::test_create_update_validate: duplicate parametrization of 'client'`. It names the test and the fixture, with no line. The run was interrupted, with 0 of 20 collected items run.

**PORT_K**
- s1, exit 1, 12 refused: `the parameter app of client at tests/flaskr/test_blog.py:52 has no default, … give app a default, \`app: Flask = use(…)\`, or a value`. It tells what, where and the exact fix.
- s2, exit 1, 1 refused: `! validate_create refused …:167` / `a cycle of fixtures: client → auth (…:167) → client (…:70): drop one use(…) of it`. Line 167 marks the `use(auth)` on the case line.
- s3, exit 1: `project error: client raised AttributeError: 'Flask' object has no attribute 'test_clint'` / `raised in client() at …:54`. The location is exact, but Python's "Did you mean" is dropped.
- s4, exit 1: `App.sample raised KeyError: 'DATABSE'` / `raised in sample() at …:31`. It names the stock and the exact line. No source is shown.
- s5, exit 1, 4 refused: `! a case of test_format at line 41 has no name, … bind each case to a name of its own, \`name = case(test, …)\`, once`. It tells what, where and the fix.
- s6, exit 1: `validate_create sets the parameters of client twice, at …:169 and …:170; the case has one client, so keep one use(client, …) that sets them`. It tells what, both lines and the fix.

**PORT_M**
- s1: `the parameter app of client has no default, and the runner cannot see which fixture builds it`. It gives the fixture and the parameter, but no line and no fix.
- s2: `a cycle of fixtures: client → auth → client`. Only the case header (`:167`) locates it. There is no fix.
- s3: `client raised AttributeError: … 'test_clint'`. It names the fixture, but gives no line and no "Did you mean".
- s4: `App.sample raised KeyError: 'DATABSE'`. It names the stock, with no line.
- s5 and s6: the same text as K.

**PORT_Q**
- s1: K's text with the line (`client at …:52`) but without the fix.
- s2: `client → auth (…:167) → client (…:70)`, with no hint.
- s3: `raised in client() at …:54`, with no "Did you mean".
- s4: `raised in sample() at …:31`.
- s5 and s6: the same text as K.

**PORT_W**
- s1: `the parameter app of client has no default, … give app a default, \`app: Flask = use(…)\`, or a value`. It gives the fix but no line.
- s2: `client → auth → client: drop one use(…) of it`. It gives a fix, and the location comes only from the case header.
- s3 and s4: the same as M, with no line.
- s5 and s6: the same text as K.

**PORT_T**
- s1 (`ap: Fixture[Flask]`): 32 passed, exit 0. oxitest still built the app; it seems to resolve the fixture by type. No fault.
- s2 (`client(app, auth)`), exit 1, 12 errors: `FixtureCycleError: fixture cycle detected: auth → client → client`. The path is wrong: it shows client taking client. There is no file:line, and the hint is generic: "break the cycle by removing a dependency…".
- s3: `Error in fixture 'client': 'Flask' object has no attribute 'test_clint'`. It names the fixture, but gives no type, no line and no "Did you mean".
- s4: `Error in fixture 'app': 'DATABSE'`. The KeyError type is lost, and there is no line. A tester must guess what `'DATABSE'` means.
- s5: no counterpart. Nearest: a comprehension bound to `format_strings` and spread with `**{f"string_{i}": c …}` into `oxi.parametrize`. 32 passed, no fault.
- s6: no counterpart, because a case cannot set a fixture's input. Nearest: two stacked `oxi.parametrize(…=oxi.partial(Route, path=…))`. Exit 3, `collected 0 items`: `TypeError: parametrize: field overlap between layers: ['path']. Each layer must provide disjoint fields.` The traceback points at test_blog.py line 107, under oxitest-internal frames.

### 3. Strong and weak points

- **ORIGINAL_pytest**
  - Strong: it prints the source of the failing line, keeps Python's suggestion (s3, 12 of 12 errors), and shows each fixture signature in a cycle chain (s2).
  - Weak: it never states a fix in its own words. One fault prints 194 to 230 lines (12 repeats). On s6 one collection error stops all 20 tests.
- **PORT_K**
  - Strong: every refusal gives what, where and how (s1, s2, s5, s6). Fixture and stock raises name the exact line (s3 :54, s4 :31).
  - Weak: it drops "Did you mean" (s3: 0 hits).
  - Weak: every fixture error carries the irrelevant line `random was seeded for this case; python run.py --seed N … repeats it` (12 of 12).
- **PORT_M**
  - Strong: the case-level messages (s5, s6) are as complete as K's.
  - Weak: on fixtures (s1 to s4) it gives neither a line nor a fix.
- **PORT_Q**
  - Strong: every fixture message has its line.
  - Weak: it never says what to write (s1, s2).
- **PORT_W**
  - Strong: it gives fix hints (s1, s2).
  - Weak: there is no location on any fixture message, and a raise inside a fixture gives no line (s3, s4).
- **PORT_T**
  - Weak: it never prints a fixture's file:line (0 hits in s2, s3 and s4).
  - Weak: it loses the exception type (s4).
  - Weak: its cycle path is wrong (s2).
  - Weak: s1 passes silently, because a renamed parameter still resolves.
  - Weak: its hints are generic boilerplate.
  - Weak: one collection error drops every test in the run (s6, `collected 0 items`, loguru tests included).

### 5. Bugs and rough edges (not scored)

- In the four form runners, a fixture or `sample` raise counts twice: `20 passed · … · 12 refused · … · 12 project errors` for 32 cases. FORM.md defines "project error" only for `discard`, `restore` and fingerprint.
- In the form runners, s5 prints one `!` line ("a case … has no name") while the count says `4 refused`. The four cases are not listed. The line also sits above the `test_format` header, not under it.
- In PORT_T, `-vv` lists no test names (the output is dots only). Its paths are absolute and very long.
- PORT_T's NOTES.md says the fixtures live in `tests/__fixtures__.py`, but they are in `tests/flaskr/__fixtures__.py` and `tests/loguru/__fixtures__.py`.

I did not run pyright or ty on the seeded files; only the runner output was rated. The "nearest" cells for s5 and s6 in pytest and T rest on my choice of nearest construct, and another rater may pick a different one.
