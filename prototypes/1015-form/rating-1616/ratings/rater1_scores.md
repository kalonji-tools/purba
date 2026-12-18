All 16 seed runs failed as the tester meant: every version exited 1 on every seed, so no cell below is "passes". Every version has a counterpart for every seed. The versions differ in four ways: how well the failure text names the cause, how each one expects a raise or a warning, how much each one makes the type checkers complain, and how many rules a tester must learn. All my work is under /tmp/claude-rating-1616-68dc11/blind/rater1/_review/. The raw seed outputs are in out/seed{N}_{VERSION}.txt, and the copies are in seed*/, ease_*/, min_*/ and probe*/.

## 1. Scores

| | pytest (original) | PORT_K | PORT_M | PORT_T |
|---|---|---|---|---|
| 8, seed 1 | 4 | 4 | 4 | 3 |
| 8, seed 2 | 4 | 5 | 5 | 4 |
| 8, seed 3 | 5 | 3 | 5 | 4 |
| 8, seed 4 | 4 | 4 | 4 | 4 |
| 1 Readability | 4 | 3 | 4 | 3 |
| 2 Clarity | 4 | 3 | 4 | 5 |
| 3 Ease of use | 5 | 3 | 4 | 3 |
| 4 Tester complexity (5 = simplest) | 4 | 2 | 2 | 3 |
| 5 Implementation complexity (5 = simplest) | 4 | 2 | 2 | 3 |
| 7 Fidelity | (reference) | 3 | 4 | 5 |

## 2. Evidence

**pytest (original)**
- Seed 1 (exit 1): `Failed: DID NOT RAISE ValueError`, at the `with pytest.raises(ValueError, match=r".* most likely a mistake")` line of test_invalid_format_builtin. The test name tells the cause. The failing call is not shown.
- Seed 2 (exit 1, 5 failures): `AssertionError: - Invalid format, color markups are not balanced / + ...could not be parsed correctly`, with `format = '<red>'`. Both messages show, but the diff does not say which line is the actual one.
- Seed 3 (exit 1): `DID NOT WARN. No warnings of type (<class 'UserWarning'>,) were emitted. Emitted warnings: [].` It is direct.
- Seed 4 (exit 1): `Regex pattern did not match any of the 2 warnings emitted ... Emitted warnings: [UserWarning("The name 'target' is shared by an argument...")]`. The reader must find "used" versus "shared" alone. A warnings summary repeats the message.
- C1: loguru 67 non-blank lines (+22 in conftest), click 18 (+7). The fixtures are invisible from the test file (autouse `reset_logger` and `writer` live in conftest.py). The parametrize tuples are positional.
- C2: raises and warns with match= state the intent. The inputs are unnamed tuples (`("e", lambda _: "{message}", "e")`).
- C3: The NoneType case meant rewriting parametrize into pairs (3 lines) to check `not: 'NoneType'`. Adding a bare `None` checks only the type. The click test took 11 lines. My no-warning test used `simplefilter("error")` with no friction. Result: 25 passed. My additions added no new pyright or ty diagnostics; the 9 conftest errors were already there.
- C4: Five concepts: fixtures by name, autouse, parametrize, raises, warns.
- C5: pytest is not in the folder. The port needs nothing beyond the published API and works around nothing.

**PORT_K**
- Seed 1 (exit 1): `the try at line 161 expects ValueError, and the statement did not raise it / at ...:162 logger.add(writer, format=format)`. It names the call. It then adds `⊘ ... blocked: the act did not end as the test says`.
- Seed 2 (exit 1): `expected '...could not be parsed correctly' / reading '...are not balanced' / why they differ from character 30 / inputs ... format='<red>'`. This was the best of all versions.
- Seed 3 (exit 1): `len(seen) >= 1 expected 1 (int) reading 0 (int) why 0 >= 1 does not hold`, then `reading it raised IndexError: list index out of range`. The word "warning" never appears. On the plus side, the output and exit_code checks still ran and passed.
- Seed 4 (exit 1): `"'target' is used by an argument" in str(seen[0].message)`, with the expected and reading values labeled, and the full new message.
- C1: loguru 130 non-blank lines. `writer=use(writer)` appears 20 times. Each raise takes 5 lines: `got = None` / try / except / `got = str(e)` / assert (tests/loguru/test_add_option_format.py:112-117).
- C2: The named cases help (`markup_crossed`). The raise intent is spelled as control flow. The click test checks a warning only indirectly: `len(seen) >= 1` and `seen[0]` (tests/click/test_options.py:29-30).
- C3: `assert seen[0].category is UserWarning` was refused: `the expected value computes UserWarning ... write a literal, or take it as an input`. I had to switch to `isinstance`. Each `got.endswith` adds one pyright error and one ty error (str | None). A probe that left out `writer=` got `gives no 'writer', an input of test_invalid_format with no default`, and both checkers flagged it. Result: 25 passed.
- C4: FORM.md is 239 lines and 3462 words. Needed rules: case, use, before, the act/check split, check shapes, literal-only expected values, one-path try, the catch_warnings rule, no defaults on a test with cases.
- C5: run.py is 3546 lines (3124 logical, 168 defs). Plus cases.py at 242. It holds AST rewriting, a fork per case, and path tracing.
- C7: The click port drops the UserWarning category check and reads only the first warning. test_invalid_format gains a message check. The builtin check uses `in` where the original used a regex.

**PORT_M**
- Seed 1 (exit 1): `the raises at line 154 expects ValueError matching '.* most likely a mistake', and the statement did not raise it`. It shows the `with` line, not the call.
- Seed 2 (exit 1): `expects ValueError matching '^...could not be parsed correctly$', and it raised '...are not balanced'`, with the inputs.
- Seed 3 (exit 1): `the warns at line 24 expects UserWarning matching "'target' is used by an argument", and the statement did not warn it`, followed by 2 blocked lines.
- Seed 4 (exit 1): `... and it warned "The name 'target' is shared by an argument..." (x2)`, followed by notes with the source of each warning (`⚠ app/click/core.py:1371`).
- C1: loguru 120 lines and click 21. raises and warns read like pytest. It has the same case boilerplate as K (20 times).
- C2: Named inputs, an explicit `@before(reset_logger)`, and match= on each raise.
- C3: `as caught` plus `assert str(caught.value).endswith(name)` worked. The click test is pytest-shaped. `catch_warnings(record=True)` plus `assert not seen` is allowed. Result: 25 passed, and no new checker diagnostics (pyright 11, ty 10, as at baseline). A type-only `raises` was refused with a hint that gives both fixes: `add match=r"…", or check caught.value`.
- C4: FORM.md is 247 lines and 3643 words: K's rules plus the rules of raises and warns.
- C5: run.py is 3565 lines (3142 logical). Plus cases.py at 320.
- C7: Everything the original checks is kept. test_invalid_format gains a match= the original did not have (forced by the form; a comment at :111 says so).

**PORT_T**
- Seed 1 (exit 1): `└ Expected ValueError to be raised`. The block opens with oxitest's own frame (`_bridge/_raises.py:40 raise AssertionError(msg)`) before the test line :185.
- Seed 2 (exit 1): `Pattern '^...$' not found in 'Invalid format, color markups are not balanced'`, with `fmt = '<red>'` and the case name `unclosed_tag`. The internal frame comes first.
- Seed 3 (exit 1): `No warning of type 'UserWarning' was raised`, with the internal frame and a contextlib.py frame.
- Seed 4 (exit 1): `Pattern "'target' is used by an argument" not found in any 'UserWarning' warning messages. Got: [...]`.
- C1: loguru 142 lines (+26 in __fixtures__). It has 4 frozen case dataclasses, a `TYPE_CHECKING`/else stand-in (:15-23), and the ignore comment `# pyright: ignore[...]  # ty: ignore[...]` (:137, __fixtures__.py:22).
- C2: Every assert carries an intent message, for example "markup inside a field's format spec is the field's output, never parsed as color". A plain assert failure shows the inputs and a left/right diff with a caret (probeT4).
- C3: Adding a field and the 4 cases worked. `match=f"not: '{name}'$"` worked. Result: 25 passed. Each test that takes `oxi.Fixture[CliRunner]` adds one pyright error (`Cannot access attribute "invoke" for class "Fixture"`) and one ty error (`invalid-type-form`). A missing assert message aborts the run: `bare-assert line 195`, exit 3. A missing Fixture annotation gives a helpful hint.
- C4: Needed: parametrize with frozen dataclasses, `Fixture[T]`, `fixture(lifetime, autouse)`, the `__fixtures__.py` file, strict-mode rules, raises and warns, and the get_type_hints caveat.
- C5: oxitest is not in the folder. It is Rust-backed (`oxitest env`), exports 55 public names, and `run --help` is 137 lines. The port works around three things: stub-only types fail at collection, `Yields` is rejected by both checkers, and ty ignores `# type: ignore[code]`. A fourth problem, `Fixture[T]`, is left unfixed.
- C7: Every check is kept, with the same regexes and the same warns. A raising teardown in a fixture only prints a notice and the run exits 0; I verified this in probeT3.

## 3. Strong and weak points

- **pytest.** Strong: the fewest lines, the most direct seed 3 message, and frictionless additions. Weak: the fixtures are invisible from the test file, the inputs are positional tuples, and the seed 2 diff is unlabeled.
- **PORT_K.** Strong: the seed 2 report pinpoints the first differing character, and it keeps checking after a failure. Weak: the try/got idiom costs 5 lines and a type error per use. The click check is indirect (seed 3 never says "warning"). The category check is lost, and `is UserWarning` was refused.
- **PORT_M.** Strong: the raises and warns failure sentences are the clearest on seeds 2 and 3, refusals give their fix, and my additions added no checker errors. Weak: a 247-line rules sheet, the case boilerplate, and a 3.5k-line runner.
- **PORT_T.** Strong: assert messages carry intent, the assert-failure display is good, and fidelity is the closest. Weak: the documented `Fixture[T]` annotation breaks both checkers (the docstring claims it works), raises and warns failures lead with internal frames, and it is the longest loguru file.

## 4. Minimum working tests (in _review/min_*/tests/min/)

| Version | loguru | click | Names to know |
|---|---|---|---|
| pytest | 5 lines; imports pytest, logger | 7 lines; imports click, pytest, CliRunner | pytest.raises, pytest.warns, match= |
| K | 7 lines; imports logger only | 9 lines; imports warnings, click, CliRunner | one-path try, `in` check, catch_warnings(record=True), seen[0].message, isinstance check |
| M | 5 lines; imports cases.raises, logger | 7 lines; imports click, cases.warns, CliRunner | raises, warns, match= (required) |
| T | 5 lines; imports oxitest, logger | 7 lines; imports click, oxitest, CliRunner | oxi.raises, oxi.warns, match= |

- All of them passed. K's and M's click tests failed on their first run (see rough edge 1) and passed on the second.
- Passing the builtin `filter` gives a no-matching-overload error in every version, as expected. K's loguru test also gets pyright "got is possibly unbound".

## 5. Bugs and rough edges (not scored)

1. In K and M, a fresh copy fails `[file-left-in-tree] the case made or changed app/click/__pycache__/_textwrap.cpython-312.pyc`, because Python writes bytecode for a lazily imported module of the code under test. The second run passes, so the first run fails for no real reason.
2. K's run.py still holds raises/warns handling (`EXPECTERS = {"raises", "warns"}`, run.py:140), but K's cases.py does not export them.
3. K's own `got = None` idiom is a type error in both checkers (CHECKERS.txt :117, :165).
4. In T, `-vv` prints only dots.
5. T's `UnannotatedFixtureParamError` fires for a parameter annotated `CliRunner` and calls it "unannotated".
6. T's NOTES.md has two errors. It puts the reset fixture in `tests/__fixtures__.py`; it is in `tests/loguru/`. "ty and pyright are clean" holds for the loguru file only: the click file has 1 error in each checker.
7. K and M print "random was seeded ... --seed N repeats it" on every failure, even though no test uses random.
8. K labels the `len(seen) >= 1` failure as "expected 1".

I did not read the pytest or oxitest source: C5 rests on the folders, the published API docstrings and the CLI. The C8 scores are my own reading of the printed lines.

## Criterion 6, asked for after the report

The report gave no score for criterion 6. Asked for that row alone, from its own counts, the rater answered:

| | pytest (original) | PORT_K | PORT_M | PORT_T |
|---|---|---|---|---|
| 6 Minimum working test | 5 | 3 | 4 | 5 |

- pytest, 5: 5 lines (loguru) and 7 lines (click), `pytest.raises` / `pytest.warns` and `match=`; both passed on the first run.
- PORT_K, 3: 7 lines and 9 lines; the raise check takes a 4-line `try` of one path, and the warning type needs its own `isinstance` check, because the form refuses `... is UserWarning`. pyright adds `"got" is possibly unbound`. The first run failed with `[file-left-in-tree] … app/click/__pycache__/_textwrap.cpython-312.pyc`; the second passed.
- PORT_M, 4: 5 lines and 7 lines, `raises` / `warns` and `match=`, as short as pytest; the first run failed with the same cache-file line, and the second passed.
- PORT_T, 5: 5 lines and 7 lines, `oxi.raises` / `oxi.warns` and `match=`; both passed on the first run under strict mode.
