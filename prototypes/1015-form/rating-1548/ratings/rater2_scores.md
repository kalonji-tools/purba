# Rater 2: the report, as the rater gave it

KEY (not seen by the rater): sketch=Q where=T way-out=K both=M oxitest=W

The four form ports (K, M, Q, T) run the same test files under the same FORM.md. Their runners differ in only three messages: a fixture parameter with no default, a fixture cycle, and a fixture that raises. I confirmed this with `diff` of `run.py`: three hunks, at lines 889–899 and 2668. M adds a file:line and a fix to these messages, T adds only the file:line, K adds only the fix, and Q adds neither. That one difference produces every gap between them on seeds 1–4. On seeds 5 and 6 all four print the same line, and that line gives both the place and the fix. pytest shows a raising fixture best: the source excerpt, the line, and Python's "Did you mean". oxitest (W) gives no file:line in any fixture error, and it drops the exception type. Seed 1 runs with no fault in W, because W injects fixtures by type, not by name.

Every run is a copy under `_review/runs/` with its own TMPDIR. Edits were exact, counted replacements made by `_review/seed.py`. The output and exit code of each run are in `_review/out/<version>-s<n>.txt`. The unseeded baseline passes 32 of 32 in all six versions.

**1. Scores**

| version | s1 | s2 | s3 | s4 | s5 | s6 |
|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | 4 | 5 | 5 | no fault | 4 (nearest) |
| PORT_K | 4 | 4 | 4 | 4 | 5 | 5 |
| PORT_M | 5 | 5 | 5 | 5 | 5 | 5 |
| PORT_Q | 3 | 3 | 4 | 4 | 5 | 5 |
| PORT_T | 4 | 4 | 5 | 5 | 5 | 5 |
| PORT_W | no fault | 3 | 4 | 3 | 4 (nearest) | 4 (nearest) |

Scale: 3 = it says what went wrong and names the fixture or case. 4 = that, plus either the exact place or the change to make. 5 = both the place and the change, stated or plain from the shown source.

**2. Evidence**

ORIGINAL_pytest:
- s1 (4), exit 1: `conftest.py, line 35 … def client(ap): E fixture 'ap' not found > available fixtures: app, auth, capfd, …`. It gives the fault, the fixture and the line. The fix must be picked out of a list of 27 names.
- s2 (4), exit 1: `def client(app, auth):` (line 35) → `def auth(client):` (line 60), then `E recursive dependency involving fixture 'client' detected`. It shows the chain with both def lines, but not which edge to cut.
- s3 (5): `> return app.test_clint()` / `AttributeError: … no attribute 'test_clint'. Did you mean: 'test_client'?` / `conftest.py:38`.
- s4 (5): `> path = app.config["DATABSE"]` / `E KeyError: 'DATABSE'` / `conftest.py:22`.
- s5 (no fault): pytest has no `case(…)`. The seed's target shape is pytest's own parametrize list, which is the original file (32 passed).
- s6 (4, nearest): `client` takes a `use_cookies` fixture, and the test stacks `parametrize("use_cookies", [False])` and `[True]`. Output: `tests/flaskr/test_blog.py::test_create_update_validate: duplicate parametrization of 'use_cookies'`, exit 2, "Interrupted: 1 error during collection". It names the test and the name, but no line, and no test ran.

PORT_K:
- s1 (4): `the parameter app of client has no default, and the runner cannot see which fixture builds it: give app a default, \`app: Flask = use(…)\`, or a value`. It gives the fault and the shape of the fix, but no line for `client`.
- s2 (4): `! validate_create refused tests/flaskr/test_blog.py:167` / `a cycle of fixtures: client → auth → client: drop one use(…) of it`. It does not say which use(…): three sit on line 167 and one at line 70.
- s3 (4): `project error: client raised AttributeError: 'Flask' object has no attribute 'test_clint'`. No line, and Python's "Did you mean" is lost.
- s4 (4): `project error: App.sample raised KeyError: 'DATABSE'`. It names the stock and its method, but no line.
- s5 (5): `! a case of test_format at line 41 has no name, so the run cannot show it: bind each case to a name of its own, \`name = case(test, …)\`, once`. 4 cases were refused and the other 28 ran.
- s6 (5): `validate_create sets the parameters of client twice, at tests/flaskr/test_blog.py:169 and tests/flaskr/test_blog.py:170; the case has one client, so keep one use(client, …) that sets them`. I checked both line numbers.

PORT_M:
- s1 (5): `the parameter app of client at tests/flaskr/test_blog.py:52 has no default … give app a default, \`app: Flask = use(…)\``.
- s2 (5): `client → auth (tests/flaskr/test_blog.py:167) → client (tests/flaskr/test_blog.py:70): drop one use(…) of it`. Line 167 pins the edge the case added.
- s3 (5): K's line plus `raised in client() at tests/flaskr/test_blog.py:54`.
- s4 (5): K's line plus `raised in sample() at tests/flaskr/test_blog.py:31`.
- s5 and s6 (5): the same lines as K.

PORT_Q:
- s1 (3): `the parameter app of client has no default, and the runner cannot see which fixture builds it`. No line and no fix.
- s2 (3): `validate_create refused …:167` / `a cycle of fixtures: client → auth → client`. No edge places and no fix.
- s3 and s4 (4): the same lines as K.
- s5 and s6 (5): the same lines as K.

PORT_T:
- s1 (4): `…app of client at tests/flaskr/test_blog.py:52 has no default, and the runner cannot see which fixture builds it`. It gives the place but no fix.
- s2 (4): `client → auth (…:167) → client (…:70)`. Both edges are placed, but there is no fix.
- s3 and s4 (5): the same lines as M (`raised in client() at …:54`, `raised in sample() at …:31`).
- s5 and s6 (5): the same lines as K.

PORT_W:
- s1 (no fault): with `def client(ap: Fixture[Flask])` the run gives `32 passed`, exit 0. oxitest filled `ap` with the Flask app.
  - Unscored probe, `app: Flask` without `Fixture[…]`: `Error in fixture 'client': client() missing 1 required positional argument: 'app'` plus `Hint: check the fixture function body`. The hint points at the body, but the fault is in the signature.
- s2 (3), exit 1: `FixtureCycleError: fixture cycle detected: auth → client → client`, with a generic hint "break the cycle by removing a dependency…". There is no file or line. The chain is printed in the wrong order and reads as if `client` needs itself.
- s3 (4): `Error in fixture 'client': 'Flask' object has no attribute 'test_clint'`. No exception type and no line.
- s4 (3): `Error in fixture 'app': 'DATABSE'`. The KeyError type is dropped, only the bare key shows, and there is no line.
- s5 (4, nearest): oxitest has no `case(…)`. Nearest: a list comprehension of `FormatCase`, passed as `@oxi.parametrize(*string_formats, …)`. Output: `line 60 … TypeError: parametrize() takes 0 positional arguments but 4 were given`, exit 3, `collected 0 items`. It gives the place, and the fix is implied.
  - Another shape: a dict comprehension unpacked as `**{…}` runs with no fault (32 passed).
- s6 (4, nearest): a case cannot set a fixture's input. A plain `use_cookies: bool = True` on `client` runs with no fault. Nearest "set twice": two stacked `oxi.partial(Validate, use_cookies=…)` layers. Output: `line 113 … TypeError: parametrize: field overlap between layers: ['use_cookies']. Each layer must provide disjoint fields.` It names the field and the rule but only one of the two lines. Exit 3, and no test ran.

**3. Strong and weak points**

- **pytest.**
  - Strong: a raising fixture gets its source line and a caret (s3, s4), and "Did you mean" is kept. The cycle shows each def line.
  - Weak: no fix in s1 or s2. The 27-name fixture list is noise. A collection error stops the whole run (s6).
- **K.**
  - Strong: the s1 fix gives the exact syntax. s5 and s6 give both the place and the fix.
  - Weak: no file:line in s1, in the s2 edges, in s3 or in s4. "drop one use(…)" does not say which one.
- **M.**
  - Strong: every seed gives the place, and every refusal also gives a fix. s2 places each edge.
  - Weak: s3 and s4 print "random was seeded for this case; python run.py --seed N … repeats it", which has nothing to do with a fixture fault. This happens in all four form ports, 12 times per run.
- **Q.**
  - Strong: s5 and s6 match the others, and the case header in s2 still points at line 167.
  - Weak: s1 and s2 give neither a place nor a fix, and s3 and s4 give no line.
- **T.**
  - Strong: a line for every seed (`:52`, `:167`/`:70`, `:54`, `:31`).
  - Weak: no fix in s1 or s2.
- **W.**
  - Strong: each fixture error names the fixture and shows the item's case values (`path = '/create'`). Injection by type makes a rename harmless (s1). The s6 overlap message states the rule.
  - Weak: no file:line in any fixture error. The exception type is dropped (s4). The cycle chain is wrong. The generic hint repeats 12 times. Paths are absolute. A collection error stops the whole run (s5, s6).

**4.** No sum, no ranking and no weighting is given.

**5. Bugs and rough edges (not scored)**

- W prints the cycle as `auth → client → client` (12 times) for `client(app, auth)` ↔ `auth(client)`.
- W drops the exception type: KeyError in s4 and AttributeError in s3.
- W runs with `strict = "abort"` (the pyproject comment says "fixtures are annotated"). It still let the unannotated fixture parameter `app: Flask` through, which then failed at run time.
- W's NOTES.md puts the fixtures in `tests/__fixtures__.py` and `tests/auth_actions.py`. They are in `tests/flaskr/`.
- In the form ports, each fixture raise counts twice in the count line ("12 refused · 12 project errors"). In s5 one line ("a case … at line 41") stands for 4 refused cases and does not say four.
- pytest (s6) and W (s5, s6) stop the whole run on one collection error. The form ports refuse only the faulty cases and run the rest (s5: 28 passed).

I did not run the type checkers, because the criterion is the runner's lines. W seed 1 gets no score, as the rules say. The nearest-thing seeds (pytest s6, W s5 and s6) are my choices, and a different choice could score differently.
