All four versions pass 22 of 22 before any change. The two seeds split them most. The original and M fail the click tests, and they print the new warning's text and the code line that gave it. K prints nothing for seed 1. For seed 2, K prints a plain Python warning on stderr and exits 0. T names both new warnings, but on a "⚠ suppressed" line: the port's suppression covers every warning, so the exit code and the counts stay the same as without a seed. K and T use the same form and runner: their FORM.md files differ only in how they treat warnings, and their loguru files are byte-identical.

The seeded copies, the probes and the minimum tests are under /tmp/claude-rating-1631-68dc11/blind/rater1/_review/ (base/, seed1/, seed2/, ease/, err/, fail/, mwt/). Each run's stdout, stderr and exit code are kept in `_out.*` files.

## 1. Scores

| | 8 seed 1 | 8 seed 2 | 1 Read | 2 Clarity | 3 Ease | 4 Tester cx | 5 Impl cx | 6 MWT | 7 Fidelity |
|---|---|---|---|---|---|---|---|---|---|
| ORIGINAL | 4 | 4 | 4 | 3 | 4 | 4 | 4 | 4 | reference |
| K (own runner, default warning filters) | 1 | 3 | 3 | 4 | 3 | 2 | 2 | 4 | 3 |
| M (oxitest) | 4 | 4 | 3 | 5 | 4 | 3 | 3 | 4 | 4 |
| T (own runner, a warning is an error unless suppressed) | 2 | 2 | 3 | 4 | 3 | 2 | 2 | 3 | 3 |

Every version has a counterpart of both seeds.

## 2. Evidence

**ORIGINAL**
- Seed 1, exit 1:
  - It printed `E DeprecationWarning: 'temp_dir' is deprecated` at `app/click/testing.py:782`, and `FAILED …::test_isolated_runner_custom_tempdir - Dep...`.
  - It tells me that `temp_dir=` now warns, and that the warning failed the test.
  - The traceback shows the test's `filterwarnings("ignore:'isolated_filesystem':…")` mark. That hints at the fix: add an ignore mark, or stop passing `temp_dir`.
  - Noise: 100 lines, including the 40-line docstring.
- Seed 2, exit 1:
  - 2 failed, with `E RuntimeWarning: 'isolated_filesystem' changes the working directory of every thread` at testing.py:781.
  - It tells me as much as seed 1, in 171 lines, with the docstring printed twice.
- C1 (4): 15 + 67 non-blank lines, and a compact parametrize table. But `writer`, `runner` and the autouse reset live in conftest, out of sight.
- C2 (3):
  - The parametrize tuples are positional: `("b", "Nope", "Nope\n")`.
  - Ids such as `test_invalid_format[format2]` say little.
  - `pytest.raises(TypeError)` gives no expected message.
  - A failure prints `assert 'Nope\n' == 'Nope'`.
- C3 (4):
  - The `None` case is one token added to the list.
  - The new click test passed on the first run: I copied the mark.
  - The checkers give the same 9 errors and 2 warnings as before my edits, all from conftest or the existing tests.
  - A fixture typo prints `fixture 'runnr' not found / available fixtures: … runner …`.
- C4 (4): fixtures injected by name, conftest, autouse/yield, parametrize, raises, the mark's string syntax, and the hidden `filterwarnings=["error"]` setting.
- C5 (4): the tests use pytest's published API (fixtures, marks, parametrize, raises, the ini setting) and work around nothing.
- C6 (4): see section 4.

**K**
- Seed 1, exit 0: stdout is the same as the baseline, and stderr is empty. Python's default filters hide the DeprecationWarning (FORM.md:227). The output tells nothing.
- Seed 2, exit 0:
  - stderr shows `tests/click/test_testing.py:21: RuntimeWarning: 'isolated_filesystem' changes the working directory…` with the source line, and both tests show ✓.
  - It tells what happened and where. Nothing marks the warning as new, and nothing says what to do.
- C1 (3):
  - The click file reads cleanly.
  - The loguru file has 120 lines: 16 module-level `case(...)` calls, `writer=use(writer)` 20 times, and `@before(reset_logger)` 8 times.
  - `existed = …` followed by `assert existed is True` reads oddly.
- C2 (4):
  - Each case names each input, and the case names say what they test (`markup_crossed`).
  - `raises(TypeError, match=r"^Invalid format, it should be…")` states the expected message.
  - A failure prints `expected 'Nope' (str) / reading 'Nope\n' (str) / why they differ from character 4 / inputs message='b' …`.
  - Minus: the `is True` wrappers.
- C3 (3):
  - The `None` case is one line. When I left out `writer=`, the runner said `gives no 'writer', an input of test_invalid_format with no default`, and pyright and ty also flagged it.
  - The click draft was refused twice: `line 40: a check compares a reading with the value you expect, with one operator…`, then `line 49: the expected value computes 'before'; … write a literal, or take it as an input`. I had to rewrite it as `restored = os.getcwd() == before` and `assert restored is True`.
  - The checkers give the same 11 errors and 10 diagnostics as before my edits.
  - `runner` is typed `CliRunner`, so pyright caught a typo in the method name.
- C4 (2): FORM.md is 247 lines. These files need `case`, `use`, `before`, `raises` with a mandatory `match=`, four check shapes, expected values that are literals only, "the act ends at the first check", no defaults on a test with cases, and no decorators.
- C5 (2): run.py is 3,583 lines and cases.py 322. It rewrites the AST (`Rewrite(ast.NodeTransformer)`, L1176), uses `sys.monitoring` (L1627), and calls `os.fork()` at L2169, L2614, L2657 and L3016.
- C7 (3):
  - All loguru inputs and expected values are kept, and `test_invalid_format` checks more (the message prefix).
  - Lost: `filterwarnings=["error"]` in both files (both seeds pass), and `os.rmdir(d)`.
  - The check inside the block moved after the block.

**M**
- Seed 1, exit 1:
  - It printed `ERROR …::test_isolated_runner_custom_tempdir`, `┌ app/click/testing.py:782`, the test's line 34 `with runner.isolated_filesystem(temp_dir=tmp.path)`, and `└ DeprecationWarning: 'temp_dir' is deprecated`.
  - 19 lines say clearly what happened and where.
  - The only trace of the filter that made the warning an error is the frame `contextlib.py:81 in inner`. Nothing says what to change.
- Seed 2, exit 1: it printed `2 errors · 20 passed` and `└ RuntimeWarning: 'isolated_filesystem' changes…`. It tells as much as seed 1.
- C1 (3):
  - The assert messages read well.
  - Against that: `runner = fx.click.runner`, a 10-line `catch_warnings` decorator, 4 frozen dataclasses, and an `if TYPE_CHECKING … FormatFunction = Callable[..., str]` shim.
  - There is also a 150-character `# pyright: ignore[…]  # ty: ignore[…]` line.
  - Size: 28 + 142 lines, plus 33 lines in the `__fixtures__.py` files.
- C2 (5): every assert states its intent (`"the isolated directory is removed after the block"`). Case names are keywords. A failure prints the message and `- left: 'Nope\n' / + right: 'Nope'` with a caret.
- C3 (4):
  - The `None` case is one line.
  - The click draft stopped the whole run with exit 3: `bare-assert lines 48, 50`. It names the lines, not the fix.
  - After I added messages: 26 passed. pyright gives 0 errors, and ty says "All checks passed!".
  - Minus: `fx.click.runner` is `Any` (I checked with `reveal_type`), so a typo `runnr` passes both checkers. It fails only at run time, with `FixtureNotFoundError … verify the spelling`.
- C4 (3): `__fixtures__.py` placement, the `fx.<package>.<name>` proxy, `lifetime=`, `TempDir`, cases as frozen dataclasses, the strict rules (assert messages, annotated fixtures, `_` names for helpers), and no warnings mark.
- C5 (3): the port works around the API four times: the warnings decorator, a shim because oxitest calls `get_type_hints()` at collection, a `Writer` class, and the checker-ignore comments.
- C7 (4):
  - Click keeps the same asserts in the same places, keeps `os.rmdir(d)`, and copies both the error filter and the ignore. The seeds fail as in the original, but as ERROR, not FAILED.
  - The filter covers only the test body, not fixture setup.
  - Loguru loses error-on-warning. My probe: a warning gives `25 passed · 1 warning`, exit 0.

**T**
- Seed 1, exit 0:
  - It printed `⚠ suppressed [unexpected-warning] line 28 gave DeprecationWarning: 'isolated_filesystem' is deprecated…; line 28 gave DeprecationWarning: 'temp_dir' is deprecated`, and under it the old reason.
  - The new warning is named, but it is marked as suppressed, and the count `2 suppressed` is the same as the baseline. Nothing says the warning is new or what to change.
- Seed 2, exit 0: the same line, with `line 19 gave RuntimeWarning: 'isolated_filesystem' changes…`. It tells as much as seed 1.
- C1 (3): as K, plus a 132-character suppression comment on each click test. `use(CliRunner)` is simpler than K's factory.
- C2 (4): as K. The suppression comment states why.
- C3 (3):
  - As K.
  - A new click test without a suppression got `project error: [unexpected-warning] line 35 gave DeprecationWarning … a test can suppress it above its def: # purba: suppress[unexpected-warning] <reason>`. That is the exact fix.
  - The checkers give the same 11 errors and 10 diagnostics as before my edits.
- C4 (2): K's rules, plus the warning rule, the suppression syntax, and "a suppression that suppresses nothing is a project error".
- C5 (2): run.py is 3,621 lines. It adds warning capture (`simplefilter("always")`).
- C7 (3):
  - Loguru keeps error-on-warning.
  - In click, the suppression covers every warning (both seeds pass), and the test now needs the deprecation warning to happen.
  - `os.rmdir(d)` is dropped, and the in-block check moved after the block.

## 3. Strong and weak points

- **ORIGINAL**
  - Strong: the smallest files (82 lines), trivial to add a case, and both seeds fail loudly with the warning text.
  - Weak: fixtures are out of sight, the ids are opaque, the 9 checker errors come from conftest, and the seed output prints the docstring.
- **K**
  - Strong: precise refusals that name the fix; inputs named in every case; a rich failure diff; a typed `runner`.
  - Weak: seed 1 is invisible, and seed 2 shows only on stderr with exit 0.
  - Weak: the literal-expected rule forces `x is True`, and the rules sheet is 247 lines.
- **M**
  - Strong: the most faithful click port, clean type checkers, assert messages that state intent, and compact seed failures.
  - Weak: the fixture is `Any`, there are 4 dataclasses plus a typing shim, the warnings decorator is hand-made, and loguru loses error-on-warning.
- **T**
  - Strong: every warning shows with the test line that led to it, and the hint names the fix.
  - Weak: the port's whole-test suppression hides both seeds (exit 0, same counts). It also carries all of K's form cost.

## 4. Minimum working tests (non-blank lines)

| | loguru `filter=filter` | click: block's directory is the cwd |
|---|---|---|
| ORIGINAL | 5: `pytest`, `logger`; `pytest.raises(match=)` | 7: `os`, `pytest`, `CliRunner`; `@pytest.mark.filterwarnings("ignore::DeprecationWarning")` is required by the project's error setting |
| K | 5: `cases.raises` (`match=` mandatory), `logger` | 6: `os`, `CliRunner`. The first draft `assert cwd == d` was refused, so it is `inside = os.getcwd() == d` and `assert inside is True` |
| M | 5: `oxitest as oxi`, `logger`; `oxi.raises` | 6: `os`, `warnings`, `CliRunner`; `warnings.catch_warnings(action="ignore")` and a mandatory assert message. Without the filter, 5 lines exit 0 but report `1 passed · 1 warning` |
| T | 5: as K | 7: as K, plus `# purba: suppress[unexpected-warning] <reason>` |

In every version, both checkers flag `filter=filter` (`No overloads for "add"`). That is the deliberate wrong type, so it does not separate the versions.

## 5. Bugs and rough edges (not scored)

- **K/T runner fails a check that FORM.md allows.** FORM.md:82 allows a check under a `with` and another check after it ("Checks at its end read under it"). But the fork that reads the later check alone runs click's `rmtree` first. The runner then reports `✗ … the act raised FileNotFoundError` as a code failure. I reproduced it in `_review/err/PORT_K2`. It passes with `FORM_ALONE=off`.
- **K and T NOTES.md claim the checkers are clean, but they are not.** Both say "pyright 0 errors"; CHECKERS.txt and my runs give 11 errors and 10 ty diagnostics, all in the loguru file. The loguru annotation `format: object` adds 2 pyright errors and 1 ty error at L113 that the original does not have.
- **oxitest names the wrong flag.** `oxitest -vv --color=never -k x` fails with `unexpected argument '-v'`, but the unknown flag is `-k`. Even `-vvv` prints dots, not the names of passing tests.
- **M's NOTES.md is missing a reference.** The docstring of `tests/loguru/__fixtures__.py` says "see NOTES.md" about `writer`, but NOTES.md covers only click.

I did not check M's claim that `Fixture[T]` fails both checkers. I did not read oxitest's docs, because they are not in my folder. Every score rests on single runs.
