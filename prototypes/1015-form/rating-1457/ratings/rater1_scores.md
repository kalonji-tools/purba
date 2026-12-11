I ran all four versions and changed copies of each one. K and Q use the same runner: `run.py` is identical in both, and `cases.py` differs only at line 33 (`DEFAULTS = "none"` in K, `"stay"` in Q). In K, every case must name every input, fixtures too. In Q, a case may leave out an input that has a default. M is oxitest under `strict = "abort"`. All four versions pass 32/32. The forms differ most in three places: the type checkers (Q 0/0, M 26/21, K 11/10, pytest 9/9), what happens when a case leaves out an input, and how many rules a tester must learn.

**1. Scores (pytest = ORIGINAL)**

C1 Readability
- pytest 5: loguru 87 lines, flaskr 83. The parametrize table (loguru:6-16) sits above the test.
- K 3: 155/183 lines. `writer=use(writer)` appears 20 times, and lines run up to 102 chars, e.g. `format_message = case(test_format, message="a", …, writer=use(writer))`.
- M 3: the loguru file is 186 lines, with 4 frozen case dataclasses, a `TYPE_CHECKING`/`else` stand-in (loguru:48-56) and messages on 24 asserts. The flaskr file (129 lines) reads close to the original.
- Q 4: 153/175 lines. Case lines show only what varies, e.g. `no_field = case(test_format, message="b", format="Nope", expected="Nope\n")`. `@before(reset_logger)` appears 8 times.

C2 Clarity
- pytest 4: the rows show inputs and expected values. A failure prints `assert 'a\n' == 'a'` with a diff. But ids such as `test_invalid_format[format2]` carry no meaning, and `writer` is defined off-file.
- K 4: cases have names, and each check prints `✓ format_message › writer.read() == expected 'Message: a\n'`. A failure prints `expected 'a' (str) / reading 'a\n' (str) / why they differ from character 1`. But `def writer() -> Any` (line 22) and the parameter `writer` have no type.
- M 5: each assert states its intent, e.g. `"only the author may update a post"`. The failure box shows `- left: 'a\n' + right: 'a'` and then the message. A passing run shows only dots, and the ids `update`/`delete` hide the `/2/` in the path.
- Q 5: the same report as K, plus a typed `Writer` class.

C3 Ease of use
- pytest 4: each case was a one-line edit, and each new test took 5–6 lines. The checker counts stayed at 9/9. But a row with a value missing is invisible to both checkers.
- K 4: each case had to name its fixtures again: `writer=use(writer)`, and in flaskr `client=use(client), auth=use(auth)`. Each new test needed `@before` and a `use()` default. The checker counts stayed at 11/10, and the error messages were precise.
- M 2: a case is one keyword argument, but the id must be a Python name (`update_third`). My new test without a message aborted the whole run: `bare-assert line 196`, exit 3. My new flaskr test added 3 pyright and 2 ty errors (now 29/23).
- Q 5: one short line per case, e.g. `third_missing = case(test_exists_required, path="/3/update")`. Pyright stayed at 0 errors and ty at "All checks passed!" after both additions.

C4 Complexity for the tester
- pytest 4: fixtures by name from conftest, autouse, parametrize, and `raises`.
- K 2: FORM.md is 219 lines and 3021 words, with 59 top-level rules. The port shows these: checks only at the end (flaskr:75), "a reading does not act" (:108), `match=` required (loguru:111), a stock class with `sample/discard/fingerprint` (flaskr:22-49), the bytecode pre-imports (flaskr:7-10), and no defaults in a test with cases.
- M 3: `oxi.fixture(lifetime=, autouse=)`, `__fixtures__.py`, `Fixture[T]`, `oxi.parametrize` with a frozen dataclass, and the strict rules. A probe with dict cases was refused: `dict-parametrize`, exit 3. Also `TempDir`, and `Iterator` instead of `Yields`.
- Q 2: the same sheet as K. Only the defaults rule is different.

C5 Complexity of the implementation
- pytest 4: the runner is not in the folder. The original needs no workaround.
- K 2: `run.py` is 3305 lines with 112 top-level defs, plus `cases.py` at 317 lines. It holds an AST assert rewrite, a fork per case, path tracking, a tree watch and stock fingerprints. The port works around the bytecode watch and a runner bug with `Any`.
- M 2: `oxitest` exports about 50 public names. The port works around a `NameError` from `get_type_hints` on the stub-only `FormatFunction` (loguru:48-56), `Yields` rejected by both checkers, and per-checker ignore comments (loguru:170). `Fixture[T]` gives no type.
- Q 2: the same runner as K. The port needs the pre-imports and two `# type: ignore`.

C6 Minimum working test: pytest 5, K 3, M 3, Q 3. The counts are in section 3.

C7 Fidelity (the original is the reference)
- K 5: every original assert is kept. `test_invalid_format` checks more: `match=r"^Invalid format, it should be a string or a function, not: "`. The requests moved into the act and the checks moved after them, but the values are the same. The reset after each test is dropped; each case runs in its own process.
- M 5: same asserts, same order. Checks that make requests stay inline (flaskr:129-138), and `raises(TypeError)` stays type-only. The database lives in `TempDir` instead of `mkstemp`, and the ids change (`[create]`, not `[/create]`). A probe that made the setup raise errored all 22 loguru items, so the autouse fixture is wired.
- Q 5: the same as K, with `match="Invalid format"`. The unused `clear` is dropped.

**2. Per version**

- **pytest**
  - It is the shortest version, and a case is one row.
  - The checkers never see a row with a value missing (9/9 unchanged).
  - A collection error stops every file: exit 2, 0 tests run.
  - The fixtures are hidden in conftest, and ids like `[format2]` mean nothing.
  - The baseline 9/9 errors all come from loguru's conftest writer.
- **K**
  - It has the best failure report, and it refuses only the bad case: 34 others ran.
  - Both checkers flag a case that leaves out an input.
  - The fixtures repeat on every case line (20× `use(writer)`).
  - The writer is untyped, because `writer: Any = use(writer)` crashed the runner. I reproduced this: `TypeError: typing.Any cannot be used with isinstance()`.
  - The checkers report 11/10 errors, and the rules sheet is heavy.
- **M**
  - The messages explain intent, the case ids are good, and it is the most literal port.
  - `Fixture[T]` breaks both checkers: 26/21 errors, all in flaskr.
  - Strict mode aborts the whole run for one assert without a message.
  - It adds boilerplate: a dataclass for each parametrized test, and stand-ins for types that exist only in stubs.
- **Q**
  - Case lines are minimal, and both checkers are clean.
  - It has the same report and refusals as K.
  - By design, a case that leaves out a fixture input passes silently.
  - It has the same heavy rules sheet as K, plus the bytecode workaround.

**3. Minimum working tests** (in `_review/min_<V>/tests/`, all passing)

| Version | loguru | flaskr | Names a tester must know |
|---|---|---|---|
| pytest | 8 lines, 2 imports | 11 lines, 4 imports | `pytest.mark.parametrize`, `tmp_path` |
| K | 9 lines, 2 imports | 16 lines, 7 imports | `case` (bound to a module name), checks last, per-case `tempfile`, two bytecode pre-imports |
| Q | 9 lines, 2 imports | 16 lines, 7 imports | identical files to K |
| M | 13 lines, 3 imports | 16 lines, 6 imports | `oxi.parametrize`, `@dataclass(frozen=True)`, a message on each assert, `tmp: TempDir` with `.path` |

K and Q's flaskr minimum failed on its first run from a fresh tree: `the case made or changed app/flaskr/__pycache__/auth.cpython-312.pyc, which is kept`. Adding `import flaskr.auth` and `import flaskr.blog` fixed it.

**4. Seeded failures**

(a) A case leaves out an input that a fixture fills:
- **pytest:** no way to write it. Fixtures come by name, never in a row.
- **K:** the runner refused 2 cases and passed 34, exit 1: `! format_exclaim refused … gives no 'writer', an input of test_format with no default`, and the same for `'client'`.
  - pyright: 13 errors (2 new), `Argument missing for parameter "writer"` at :158 and `"client"` at test_blog:186, exit 1.
  - ty: 12 (2 new), `missing-argument`, exit 1.
- **M:** no way to write it. Fixtures come by annotation, and the case dataclass holds only plain values.
- **Q:** 36 passed, exit 0. The case takes `use(Writer)` and `use(client)`. pyright 0 errors (exit 0), ty clean (exit 0). This is by design.

(b) A case leaves out `expected`:
- **pytest:** exit 2, `the number of names (3) … must be equal to the number of values (2)`, and the collection error stopped the whole run. pyright 9 and ty 9, both only the baseline with nothing on the row, exit 1.
- **K:** 1 refused and 35 passed, exit 1: `gives no 'expected', an input of test_format with no default`. pyright 12 errors (+1 at :158), ty 11 (+1), both exit 1.
- **M:** exit 3, `collected 0 items`, `TypeError: FormatCase.__init__() missing 1 required positional argument: 'expected'`. The flaskr file did not run either. pyright 30 (+1 at :65), ty 24 (+1), both exit 1.
- **Q:** 1 refused, exit 1, the same message as K. pyright `1 error` at :156, ty `Found 1 diagnostic`, both exit 1.

**5. Bugs and rough edges (not scored)**

- **K/Q:** the bytecode watch, reproduced above. The `app/instance` directory that a case makes is not reported.
- **K/Q:** a check that acts is accepted despite the rule. `assert b"Log In" in app.test_client().get(path).data` gave ✓.
- **K/Q:** ty's hint says "Parameter declared here → cases.py:72", the `case` function, not the test.
- **K/Q:** the count line has no "skipped" field, though FORM.md says it does.
- **M:** a passing run names no item, even with `--verbose=full`.
- **M:** loguru's DEBUG lines to stderr leak into the run output.
- **M:** NOTES.md names `tests/__fixtures__.py` and `tests/auth_actions.py`. The real paths are `tests/loguru/__fixtures__.py`, `tests/flaskr/__fixtures__.py` and `tests/flaskr/auth_actions.py`.

Everything I wrote is under `<eval>/blind/rater1/_review/`: the copies `c3_*`, `sa_*`, `sb_*`, `min_*` and `probe_*`, and the raw output in `out/`.

I did not verify three claims from the notes: that M only prints an error raised in a teardown, that Q's `TYPE_CHECKING` types silently switch off the runtime type check, and that M ignores an unused fixture in strict mode.
