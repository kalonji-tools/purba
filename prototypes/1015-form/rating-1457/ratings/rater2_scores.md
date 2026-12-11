## Rater 2: scores for the original and three ports

All four versions pass in place: 32 items each. They differ in three things:
- **What the type checkers see.** PORT_K's `Fixture[T]` annotations fail both checkers. PORT_Q is the only version that runs clean on both.
- **How much the tester must learn.** PORT_M and PORT_Q both follow a rule sheet (`FORM.md`) of 219 lines. PORT_K needs a frozen dataclass for each set of cases and a message on each assert.
- **How a missing case input is reported.** In the original and PORT_K, a missing case input stops the whole run before any test runs. PORT_M and PORT_Q refuse only that case, name the missing input, and both checkers flag the call.

PORT_M and PORT_Q use the same `run.py`, byte for byte. Their `cases.py` files differ in one flag (line 33: `DEFAULTS = "none"` in M, `"stay"` in Q) and their `FORM.md` files differ in the one rule that flag sets. I ran pyright 1.1.414 and ty 1.4.0. My counts match each folder's `CHECKERS.txt`. All my work is under `rater2/_review/`: `c3/`, `fail/`, `seed_a/`, `seed_b/`, `min/` and `probe/`.

### 1. Scores (5 = best; on criteria 4 and 5, 5 = simplest)

| Criterion | ORIGINAL_pytest | PORT_K | PORT_M | PORT_Q |
|---|---|---|---|---|
| 1 Readability | **4**: files of 87 and 83 lines. Cases are positional tuples (`("a", "Message: {message}", "Message: a\n")`, :9). `writer`/`client` come from a conftest the file does not show. | **3**: the loguru file is 186 lines. A `TYPE_CHECKING`/`else` stand-in (:15-23) and 4 case dataclasses come before or between the tests. Signatures span 3 lines of `Fixture[...]` (test_blog.py:74-76). | **3**: `writer=use(writer)` appears 20 times. Each case is 3–6 lines. The `App` stock class (:22-49) opens test_blog.py. | **4**: one line per case (`exclamation = case(test_format, message="g", …)`). The fixture is visible in the signature (`writer: Writer = use(Writer)`, :45). Stock preamble and bytecode imports at :10-11. |
| 2 Clarity | **3**: no assert says what it checks. IDs are `test_format[e-<lambda>-e]` and `test_invalid_format[format2]`. A failure shows the inputs and a `- g? + g!` diff. | **5**: fields are named, and every assert has an intent message ("a post that does not exist is a 404", :78). A failure shows the case, the values, a caret diff and the message. Cost: `update` names both `/1/update` and `/2/update` in different tests. | **4**: named inputs. Checks are grouped at the end. A failure prints `expected`, `reading`, `why … differ from character 1`, `inputs` and the case line plus the assert line. No messages. | **4**: same failure report as M. The `inputs` line leaves out inputs filled by defaults. |
| 3 Ease of use | **4**: each addition is one tuple; 36 passed. Checkers: no new diagnostics, but none on cases either (seed b: 0 new). | **3**: I had to invent an ID (`update_3`, because `/` is not allowed). A bare assert gives `bare-assert line 2 … aborting (exit 3)`. My flaskr test raised pyright from 26 to 29 errors and ty from 21 to 23. | **4**: each case repeats `client=use(client), auth=use(auth)`. Checkers stay at 11/10. The original `test_index` shape is refused with a clear reason ("an assert ran in the act at …:11"). | **5**: each case is one line. Checkers report 0 errors before and after my additions. Same clear refusals as M. |
| 4 Tester complexity | **4**: `pytest.mark.parametrize`, `pytest.fixture` (autouse, yield), conftest, fixture by name, `pytest.raises`. | **3**: `oxi.parametrize` keyword IDs, a frozen dataclass per set of cases, field-named parameters, `Fixture[T]`, `__fixtures__.py`, `lifetime=`, `TempDir`, `Iterator[None]` (not `Yields`), the strict-mode rules, runtime stand-ins for stub-only types. | **2**: 69 rule bullets in FORM.md. The port uses `case`, `use`, `before`, `raises`, `Samples`, `Fingerprints`, plus rules for act-then-check, a reading that must not act, `match=` required, no defaults in a test with cases, and stock methods. | **2**: same rules as M, minus "a test with cases has no default". |
| 5 Implementation complexity | **4**: the runner is not in the folder. The port works around nothing. | **2**: the runner is not in the folder. The port works around 3 problems: `get_type_hints` at collection (stand-in at :15-23), `Yields[None]` rejected by both checkers, and `Fixture[T]` mistyped by both checkers. | **2**: `run.py` is 3305 lines and `cases.py` 317. It rewrites asserts, tracks the act's paths, forks each case, fingerprints stocks and watches the tree. Port workarounds: bytecode imports (:9-10), and `writer` left unannotated because `Any` breaks the runner's type check. | **2**: same runner. A `TYPE_CHECKING` annotation turns the runner's input type check off without a word (I checked: `format=5` was not refused). |
| 6 Minimum test | **5**: 8 and 11 lines (counts in section 3) | **3**: 13 and 16 lines | **4**: 9 and 16 lines | **4**: 9 and 16 lines |
| 7 Fidelity | (reference) | **5**: every assert keeps its operands and its order (test_blog.py:24-32 against original lines 8-16). 20 + 12 items. Only the IDs, the `TempDir` teardown and the dropped unused `clear`/`runner` differ. | **4**: same inputs and expected values. Five flaskr tests move their checks after the act; `test_create`'s 200 check now runs after the POST (:143). Adds `match=` to `test_invalid_format` (:112) and a stock fingerprint. Resets before each case only (the case forks). | **4**: same changes as M, with `match="Invalid format"` (:110) and an `iterdump` fingerprint. |

### 2. Per version

**ORIGINAL_pytest**
- Strong: the shortest files. Minimum tests are 8 and 11 lines.
- Weak: cases are positional and asserts say nothing about intent.
- Weak: the checkers cannot see a broken case. Seed (b) gave 0 new diagnostics, and the run stopped at collection with exit 2.
- Weak: 9 checker errors come from the conftest as it is.

**PORT_K**
- Strong: the most faithful port, and every assert carries an intent message.
- Weak: the `Fixture` docstring says checkers resolve `Fixture[T]` as `T`. Measured, they do not: 26 pyright errors and 21 ty errors, and each new fixture parameter adds more.
- Weak: one collection error collects 0 items for the whole run (exit 3).

**PORT_M**
- Strong: the best error messages. A refusal names the case line and the missing input, and the other cases still run. Both checkers flag a missing case input.
- Weak: `use(...)` is repeated in every case (20 times in loguru).
- Weak: 11/10 checker errors remain from the untyped `writer` (left that way because `Any` breaks the runner).

**PORT_Q**
- Strong: zero checker errors. Cases are one line, and inputs filled by defaults are left out.
- Weak: the same large rule set as M.
- Weak: a fixture input left out of a case is silently filled, by design.
- Weak: the runner's own type check can be off without notice.

### 3. Minimum working tests

| Version | loguru: lines / imports | flaskr: lines / imports | Names to know |
|---|---|---|---|
| ORIGINAL | 8 / 2 | 11 / 4 | `pytest.mark.parametrize`, `tmp_path` |
| K | 13 / 3 | 16 / 6 | `oxi.parametrize`, `@dataclass(frozen=True)`, keyword case IDs, field-named parameters, assert message (strict), `TempDir` |
| M | 9 / 2 | 16 / 7 | `case`, cases bound to module-level names, act-then-check |
| Q | 9 / 2 | 16 / 7 | same as M |

- All of them pass, with 0 pyright and 0 ty errors.
- M and Q flaskr include `import flaskr.auth` and `import flaskr.blog`. Without them, the first run on a fresh tree failed with "the case made or changed app/flaskr/__pycache__/auth.cpython-312.pyc".
- A 15-line M/Q variant that puts the request inside the check also passed, although FORM.md forbids that.

### 4. Seeded failures

**(a) leave out the input a fixture fills**
- ORIGINAL: cannot be written. Fixtures come in by parameter name, and the cases hold no fixture.
- K: cannot be written. loguru's writer is built in the test body. flaskr's `client` is a `Fixture[...]` parameter, outside the `Route` case.
- M:
  - Runner: `! format_exclamation refused … gives no 'writer', an input of test_format with no default`, and the same for `client`. Result: 34 passed · 2 refused, exit 1.
  - pyright: `Argument missing for parameter "writer"` (68:22) and `"client"` (131:28). 13 errors, exit 1.
  - ty: `missing-argument … 'client' of function 'case'`, and the same for writer. 12 diagnostics, exit 1.
- Q: leaving the fixture out is the normal way to write a case. Runner: 36 passed, exit 0. pyright: 0 errors, exit 0. ty: "All checks passed!", exit 0.

**(b) leave out `expected`**
- ORIGINAL:
  - pytest: `in "parametrize" the number of names (3) … must be equal to the number of values (2)`, then "Interrupted", exit 2.
  - pyright: no new diagnostic (9 errors, exit 1). ty: no new diagnostic (9 diagnostics, exit 1).
- K:
  - oxitest: `collected 0 items`, then a traceback ending in `TypeError: FormatCase.__init__() missing 1 required positional argument: 'expected'`, exit 3.
  - pyright: `65:17 Argument missing for parameter "expected"` (30 errors, exit 1).
  - ty: `missing-argument … 'expected'` (24 diagnostics, exit 1).
- M:
  - Runner: `! format_exclamation refused … gives no 'expected'`. Result: 35 passed · 1 refused, exit 1.
  - pyright: missing `"expected"` at 68:22 (12 errors, exit 1).
  - ty: missing-argument (11 diagnostics, exit 1).
- Q:
  - Runner: `! exclamation refused …:67 gives no 'expected'`, exit 1.
  - pyright: `67:15 Argument missing for parameter "expected"`, its only error (exit 1).
  - ty: its only diagnostic (exit 1).

### 5. Rough edges (not scored)

- **M/Q tree watch:** bytecode written by a case fails it, so the first run on a fresh tree fails and the second passes.
- **M/Q acting reading:** a check that makes a request is accepted (`assert b"Log In" in app.test_client().get(path).data` passed).
- **Q type check off:** `format=5` was not refused. It failed in the act with `TypeError` and counted as "failed", not "refused". Both checkers caught it.
- **M/Q output:**
  - Each passing `in` check on bytes prints the whole page, with the middle cut out.
  - The count line has no `skipped` field, although FORM.md says it does.
  - "(1 checks held)".
- **K output:**
  - `oxitest -vv` prints only dots on a passing run, with no test IDs.
  - loguru's default stderr handler output showed up in the run output; pytest captured it.
- **K NOTES.md** names `tests/__fixtures__.py` and `tests/auth_actions.py`. The files are under `tests/loguru/` and `tests/flaskr/`.

I did not read the source of oxitest or pytest; my request to list the venv's site-packages was denied, and the brief limits reading to this folder. Criterion 5 for those two therefore rests on their public API (52 and 91 public names) and on the ports' workarounds. I also did not verify PORT_K's claims about teardown errors and the strict-mode unused-fixture check.
