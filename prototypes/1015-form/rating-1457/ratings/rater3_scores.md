I ran everything: the four baselines, the criterion-3 additions, the seeded failures and the minimum tests, each in its own copy under `_review/`. The original pytest files are the shortest and need no workarounds, but their fixtures are invisible in the test file and the type checkers miss a case with a missing value. PORT_K and PORT_M share one runner, a 3305-line `run.py`. They differ only in one flag (`DEFAULTS` in `cases.py`). PORT_M's ports are the cleanest under both type checkers. PORT_Q is the most faithful port and has the best failure messages, but its `Fixture[T]` annotation fails in both checkers. Its strict mode also aborts the whole run on any one problem.

Every baseline matched its `OUTPUT.txt` / `CHECKERS.txt`: 32/32 pass each. The checkers gave pyright 9/11/0/26 errors and ty 9/10/0/21 diagnostics for ORIG/K/M/Q.

## 1. Scores (5 = best; on criteria 4 and 5, 5 = simplest)

| Criterion | ORIGINAL | PORT_K | PORT_M | PORT_Q |
|---|---|---|---|---|
| 1 Readability | **4**: 67/61 non-blank lines; the case table is `test_add_option_format.py:6-16`. `writer`/`client` come unseen from conftest. | **3**: 120/138 non-blank lines; `writer=use(writer)` appears 20×; one case spans 7 lines (`:44-50`). | **4**: 115/131 non-blank lines; one-line cases (`:52-53`); typed `Writer` (`:27-37`). | **3**: 142+26 (loguru), 102+35+17 (flaskr) non-blank lines; 4 frozen dataclasses; 21 `Fixture[...]`; ignore comment over 150 chars (`:170`). |
| 2 Clarity | **4**: table shows inputs and expected; failure shows `assert 'g!\n' == 'g?\n'` and the ID `test_format[g-{message}!-g?\n]`. No intent text. | **4**: failure shows `expected 'g?\n' (str) / reading 'g!\n' / why they differ from character 1 / inputs …` plus the case line and assert line. | **4**: same report; inputs line leaves out the defaulted fixtures (`inputs path='/1/update'`). | **5**: each assert states its intent (`test_blog.py:149 "a post that does not exist is a 404"`); failure shows inputs, left/right with a caret, and the message. IDs `update`/`delete` hide `/2/`. |
| 3 Ease of use | **4**: case = one tuple / one string; checkers unchanged (9/9); misspelled fixture → `fixture 'clint' not found` + list of available fixtures, other tests ran. Seed (b): checkers silent. | **3**: each new case must repeat `client=use(client), auth=use(auth)`; new test needs `@before` + `= use(writer)`; checkers start at 11/10 errors; refusals are exact (`gives no 'writer'…`). | **5**: case = one short line; checkers 0 before and after my edits; seed (b) caught by the runner and both checkers. Weakness: a typo in a fixture name refuses the whole file with no line (`NameError: name 'clint'`); pyright/ty name it at `:127:31`. | **3**: case = one line, fields checked by both checkers; new test aborted (`bare-assert line 86`, exit 3) until I added messages; my 5-line test added +3 pyright / +2 ty errors; `did you mean 'client'?` is useful, but `collected 0 items`. |
| 4 Tester complexity | **4**: three API names (fixture by parameter name, `mark.parametrize`, `raises`), plus conftest/autouse. | **2**: FORM.md has 164 non-blank lines of rules: act/check split, a reading may not act, one path, stocks (`sample`/`discard`/`fingerprint`), each case names each input (`FORM.md:104`). | **2**: same rule set; `:104` swapped for "a case may leave out an input with a default". | **3**: `fixture(lifetime=…, autouse=)`, `__fixtures__.py`, `Fixture[T]`, frozen-dataclass cases, keyword IDs, every assert needs a message, `TempDir`; fewer behaviour rules than K/M. |
| 5 Implementation complexity | **4**: published API only; port needs no workaround. Checker errors come from loguru's private-constructor code (conftest). | **2**: `run.py` 3305 lines (2948 non-blank) + `cases.py` 317: AST rewrite, fork per case, tree watch, double reads. Port works around the `.pyc` watch (`test_blog.py:7-10`) and needs a 28-line stock class. | **2**: identical runner; same `.pyc` workaround (`:10-11`) plus 2× `# type: ignore`. | **2**: 52 public names (`dir(oxitest)`). Port works around `get_type_hints` at collection (`:48-56` runtime stand-in), `Yields` rejected by both checkers, and per-checker ignore pairs (`:170`, `__fixtures__.py:22`). `Fixture[T]` is unsupported by both checkers. |
| 6 Minimum test | **5**: 8 + 4 lines | **4**: 9 + 6 lines | **4**: 9 + 6 lines | **3**: 13 + 8 lines |
| 7 Fidelity | reference | **4**: all 32 cases, same values. Checks moved after the act (same reads). `match=` added (stricter regex, `:112`). Reset teardown dropped. Adds stock fingerprint, tree watch and warnings. | **4**: as K; `match="Invalid format"` (stricter, `:110`); `Writer` drops the unused `clear`. | **5**: 18/18 flaskr asserts with the same operands and order; `raises(TypeError)` unchanged; autouse reset keeps its teardown. Database in `TempDir` instead of `mkstemp`; IDs renamed; `format` renamed `fmt`. |

## 2. Per version

**ORIGINAL**
- Strong: shortest files; a 7-row parametrize table. A misspelled fixture lists every available fixture, and the other 13 tests still ran.
- Weak: fixtures come by name from conftest, so the 9 pyright errors are all in conftest (`FunctionType` attributes).
- Weak: seed (b) is silent in both checkers, and the collection error stops the whole run (exit 2).

**PORT_K**
- Strong: every input of a case is explicit, and the failure report is the most detailed (`why`, inputs, case line, assert line).
- Strong: a missing input is caught three times: by the runner, pyright and ty.
- Weak: `writer=use(writer)` 20×, and the ported `writer` function leaves 11 pyright errors.
- Weak (verified): `writer: Any` → `TypeError: typing.Any cannot be used with isinstance()`, counted as a code failure.
- Weak (verified): without `import flaskr.auth`, the first run fails on `.pyc` and the second passes.

**PORT_M**
- Strong: one-line cases and a typed `Writer`. Both checkers are clean (pyright 0 errors, 2 warnings; ty all passed).
- Strong: seed (b) is refused at `:67` and flagged by both checkers.
- Weak: the same large runner and rule set as K, with the same `.pyc` workaround.
- Weak: leaving out a fixture input is silent by design (seed (a) passes).

**PORT_Q**
- Strong: most faithful port; the message on each assert states its intent.
- Strong: helpful errors (`did you mean 'client'?`, `annotate it: client: Fixture[<type>]`).
- Weak: `Fixture[T]` breaks both checkers (26/21 errors at baseline).
- Weak: strict abort, or any collection error, runs nothing (`collected 0 items`).
- Weak: dict cases are refused (`dict-parametrize`), so each parametrized test needs a dataclass.

## 3. Minimum working tests

All are in `_review/min_*/tests/*/test_min_*.py`, all pass, and each flaskr test uses that version's shared `client` fixture.

| Version | loguru (non-blank) | flaskr (non-blank) | Imports | Names a tester must know |
|---|---|---|---|---|
| ORIG | 8 | 4 | `pytest`, `loguru.logger` | `pytest.mark.parametrize`, conftest `client` |
| K | 9 | 6 | `cases.case`, `cases.use`, `test_blog.client` | `case`, `use`; every case names `client=use(client)` |
| M | 9 | 6 | same as K | `case`, `use`; `client=use(client)` as a default |
| Q | 13 | 8 | `dataclasses.dataclass`, `oxitest`, `loguru.logger` | `oxi.parametrize`, `@dataclass(frozen=True)`, `oxi.Fixture[...]`, an assert message |

- In K and M, ty reports `import-not-found` for `test_blog`; pyright accepts it.
- In Q, an unannotated parameter and a bare `oxi.Fixture` both fail with `UnannotatedFixtureParamError`. `Fixture[object]` passes at runtime but gives 1 pyright and 1 ty error.
- In Q, strict mode refuses dict cases.

## 4. Seeded failures

**ORIG**
- (a) Cannot be written: the writer and client come from conftest by name, and no case holds them.
- (b) Runner: `in "parametrize" the number of names (3) … must be equal to the number of values (2)`, Interrupted, exit 2. pyright and ty print nothing new (still 9/9, exit 1 from the old errors).

**PORT_K**
- (a) Runner: `! format_bang refused …:68 gives no 'writer', an input of test_format with no default` and the same for `client` at `:131`; 34 passed, 2 refused, exit 1. pyright: `Argument missing for parameter "writer"` / `"client"` (reportCallIssue), exit 1. ty: `missing-argument … required parameter 'writer' of function 'case'` (×2), exit 1.
- (b) Runner: `gives no 'expected'`, 1 refused, exit 1. Both checkers flag `expected`, exit 1.

**PORT_M**
- (a) Already the normal form: the defaults fill both inputs, `✓ bang`, `✓ update_missing_3`, exit 0. pyright 0 errors, ty "All checks passed!", both exit 0.
- (b) Runner: `! bang refused …:67 gives no 'expected'`, exit 1. pyright: `67:8 Argument missing for parameter "expected"`, exit 1. ty: `missing-argument`, exit 1.

**PORT_Q**
- (a) Cannot be written: the dataclass cases hold no fixture field.
- (b) Runner: `collected 0 items … TypeError: FormatCase.__init__() missing 1 required positional argument: 'expected'`, exit 3, and no test in either file ran. pyright: `65:10 Argument missing for parameter "expected"`. ty: `missing-argument`. Both exit 1.

## 5. Bugs and rough edges (not scored)

**K/M runner**
- A check that acts is evaluated more than once. `assert client.post("/1/delete").status_code == 302` reported `✗ reading 404`, because an earlier evaluation had already deleted the post. FORM.md:32 says such a check is refused; it was not.
- `writer: Any` crashes the runner's type check (shown above).
- The `.pyc` tree watch depends on the run order.
- A typo in a fixture name refuses the whole file with no line number.
- Passing `in` checks print the full HTML page.
- The count line has no `skipped` field, though FORM.md:219 says it does.

**Q**
- An exception in a fixture teardown only prints notices; the run exits 0.
- The error text says "Unannotated" for a parameter that is annotated with a bare `oxi.Fixture`.
- NOTES.md gives `tests/__fixtures__.py` and `tests/auth_actions.py`; the files are under `tests/flaskr/` and `tests/loguru/`.

**pytest**
- Two `test_min.py` files in different folders give "import file mismatch". The K runner accepted the same names.

I did not check M's claim that a `TYPE_CHECKING` annotation turns off the runner's input type check, or Q's claim about the unused-fixture check. The `_pytest`/oxitest package sizes I looked at in the venv are not used in any score.
