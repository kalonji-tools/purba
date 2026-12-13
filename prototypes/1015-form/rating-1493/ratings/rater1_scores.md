All four versions pass 25 of 25 items as delivered. The main differences show up when you add a case, write a minimal test, or break a reset.
- **pytest (the original)** stays the shortest and its setup errors are the clearest.
- **PORT_K and PORT_M** run the same runner. `run.py` and `cases.py` are byte-identical in both. Only their FORM.md reset rule differs. Their failure reports are very precise. But their "expected value must be a literal" rule makes you write out the 12 default ignore entries each time. PORT_M's module-top reset turns a reset error into a file refusal with no line number.
- **PORT_Q** (oxitest) is the closest port to the original and is the only one with no type-checker findings. Its fixture-error line leaves out the exception type and the location.

All runs and probes are under `<eval>/blind/rater1/_review/`.

1. SCORES (5 = best; on 4 and 5, 5 = simplest)

| Crit | ORIGINAL_pytest | PORT_K | PORT_M | PORT_Q |
|---|---|---|---|---|
| 1 Readability | 4: 67+22 / 85 non-blank lines; tuple table; reset hidden in conftest (autouse, conftest:7) | 3: 120 / 119 non-blank; `@before(reset_logger)` ×8; `writer=use(writer)` ×20; the 12 defaults written 3× | 3: 110 / 114 non-blank; no decorators; still `use(writer)` ×20 and the list 3×; the reset is one line (`reset_logger()` at :18), and why it covers each case is not visible | 4: named dataclass cases, a local `Writer()`; but 4 case dataclasses and a `TYPE_CHECKING` stand-in (:15-23); 142+26 / 105 non-blank |
| 2 Clarity | 3: cases are unnamed tuples; ids like `test_format[a-Message: {message}-Message: A\n]`, `[ignorelist0]`; good diff | 4: failure shows `why  they differ from character 9` plus inputs; freezegun `['ignore']: [14]: … character 6`; the literal list hides "defaults + ignorelist" | 4: same output as K | 4: messages state intent (`"format {fmt!r} should render…"`); failure shows case name, inputs and a caret; a mock failure opens at `mock.py:949` |
| 3 Ease of use | 5: each case is 1 line; new tests 4 lines; checkers unchanged (pyright 9E/2W, ty 9, all in conftest) | 3: loguru case 1 line; freezegun case 18 lines; forgetting `@before` is silent (probe: `reading 1`, expected 0); good refusals (see 3a); checkers unchanged 11E/10 | 3: same as K minus `@before`; checkers unchanged 9E/9 | 4: each case 1 line; a bare assert aborts the whole run (`bare-assert line 193`, exit 3); checkers 0/0 |
| 4 Tester complexity | 4: parametrize, name-injected fixture, conftest+autouse, xunit hooks, `raises` | 2: `case`, `use`, `before`, `raises` plus a 164-line FORM (literal expected, one comparison, act/check split, cases take no defaults, try shape, `match=` required, `object` for wrong types) | 2: same, with "module-top reset" in place of `@before` | 3: `oxi.parametrize`, frozen dataclass, `oxi.fixture(lifetime, autouse)`, `__fixtures__.py`, `Iterator[None]`, strict rules (message, no module-level `def`) |
| 5 Impl complexity | 4: no runner in the folder (pytest site-packages are 33,344 non-blank lines); the port needs no workarounds | 2: the folder holds run.py (2,948 non-blank) + cases.py (238): AST rewrite, a fork per case and per check, a branch watch, stocks; workarounds: literal lists, mock assert split into 3 checks, `Any` bug | 2: identical runner | 3: Rust runner not in the folder; 52 public names; 3 workarounds (runtime stand-in for a stub-only type, `Yields`→`Iterator`, an ignore comment per checker) |
| 6 Min test | 5: 6 / 5 lines | 3: 6 / 19 lines | 3: 6 / 19 lines | 4: 6 / 5 lines, but each assert needs a message |
| 7 Fidelity | n/a | 4: all 25 items; `assert_called_once_with` → 3 equal checks; adds `match=` to test_invalid_format; expected list now a literal input; teardown dropped; `==` is type-strict | 4: as K; the reset runs once per module import (each case forks from it); a module's top-level state reaches later modules | 5: same bodies, computed expected kept, setup and teardown kept, same `raises(TypeError)`; adds messages; IDs renamed |
| 8a | 5 | 5 | 2 | 3 |
| 8b | 5 | 5 | 2 | 3 |

3a. Error help I hit while adding:
- **K, case without writer:** `! format_bang refused … gives no 'writer', an input of test_format with no default`. pyright says `Argument missing for parameter "writer"` and ty also flags it.
- **K, computed expected:** `gives expected_ignore_list=…, an expected value, which computes freezegun.config.DEFAULT_IGNORE_LIST; an expected value is a literal…`.
- **M:** the same runner and messages; I ran only the passing additions there.
- **pytest:** I hit no errors.

2. PER VERSION

**ORIGINAL_pytest**
- Strong: compact, and adding a case is one line.
- Strong: a setup error names the hook and the raising line (`conftest.py:10`).
- Weak: the reset and the writer are implicit in conftest.
- Weak: item ids are raw tuples.
- Weak: 9 pyright errors, all in conftest (function attributes, `loguru._logger`).

**PORT_K**
- Strong: the most precise failure "why" lines.
- Strong: its refusals name the rule and the fix.
- Strong: the `@before` error names the function and its line (8a/8b).
- Weak: the literal-expected rule forces the 13-item list 3× (and 19 lines for the minimal test).
- Weak: 11 `@before` decorators, and forgetting one is silent (probe `test_without_before`: `reading 1 (int)`).
- Weak: pyright reports 11 errors (`format: object` at :113 adds 2).

**PORT_M**
- Strong: same checks and output as K, with no per-test decorator.
- Weak: a raising reset becomes `! the file is refused: importing it raised RuntimeError: seeded`, with no line or function. The file's 20 items drop out of the count.
- Weak: FORM.md:208 says only `@skip`/`@skip_if` decorators are allowed, but the identical runner accepts `@before`.
- Weak: module-top state crosses files. My probe set `'leak'` in `aa/test_leak.py` and `aa/test_reader.py` read `'leak'`.

**PORT_Q**
- Strong: closest to the original, with the computed expected kept and the reset run before and after.
- Strong: named cases, assert messages, checkers clean (0/0).
- Weak: fixture errors omit the exception type and location.
- Weak: a teardown error is only a notice ("20 passed", exit 0).
- Weak: strict mode aborts the whole run on one bare assert or one module-level helper `def`.
- Weak: the dataclass ceremony and the `TYPE_CHECKING` stand-in.

3. MINIMUM WORKING TESTS (non-blank lines; imports; names a tester must know)

**ORIGINAL_pytest**
- loguru: 6 lines; `from loguru import logger`; names: the `test_` prefix and `assert`. The sink is `written.append` and the check is `written == ["a\n"]`.
- freezegun: 5 lines; `freezegun`, `freezegun.config`; names: `test_`. Expected is `DEFAULT_IGNORE_LIST + ["x"]`.

**K and M** (identical files; both pass, exit 0)
- loguru: 6 lines, the same file as pytest, with no import from `cases`.
- freezegun: 19 lines. `DEFAULT_IGNORE_LIST + ["x"]` is refused (`the expected value computes freezegun.config.DEFAULT_IGNORE_LIST`). Splitting it into `got[:-1] == DEFAULT_IGNORE_LIST` is refused too, and so is an input default `defaults + ["x"]` (`computes defaults`). So the test needs a 13-string literal.
- Names: `test_`, plus the literal-expected rule.

**PORT_Q**
- loguru: 6 lines; freezegun: 5 lines; same imports as pytest.
- Each assert needs `, "message"`. Without it: `bare-assert line 8`, exit 3, under the port's `strict = "abort"`.
- Names: `test_`, plus the message rule.

4. SEEDS (whole run / file alone)

**ORIGINAL_pytest**
- (a) `ERROR at setup of test_format[a-…]` … `conftest.py:10: RuntimeError … raise RuntimeError("seeded")`. Exit 1 / 1 ("5 passed, 20 errors" / "20 errors"). It tells the fixture, the line and that setup failed.
- (b) `ERROR at setup of test_default_ignore_list_is_overridden[ignorelist0]`, traceback `setup_function` → `seeded_reset` (:10). Exit 1 / 1 ("20 passed, 5 errors" / "5 errors"). Same quality.

**PORT_K**
- (a) `✗ format_message › before … @before(reset_logger) raised RuntimeError: seeded / at …:15 raise RuntimeError("seeded")`, then `⊘ … blocked: a @before raised`. Exit 1 / 1 ("20 failed"). It names the reset and its line. It counts as "failed", the label FORM gives the code's fault.
- (b) `✗ overridden_threading_tensorflow › before … @before(seeded_reset) raised RuntimeError: seeded at …:17`. Exit 1 / 1 ("5 failed"). Same quality.

**PORT_M**
- (a) `! the file is refused: importing it raised RuntimeError: seeded / so none of its tests runs`. Exit 1 / 1 ("5 cases … 1 file refused" / "0 cases … 1 file refused"). It gives no line, no function and no traceback.
- (b) The same line for the freezegun file. Exit 1 / 1 ("20 cases … 1 file refused"). Same gap.

**PORT_Q**
- (a) `Error in fixture 'reset_logger': seeded / Hint: check the fixture function body for the exception above…`. Exit 1 / 1 ("20 errors · 5 passed" / "20 errors"). It names the fixture, but not `RuntimeError`, not the line, and there is no "exception above". `--tb=detail --show-internals` adds nothing.
- (b) `Error in fixture 'reset_freezegun_config': seeded …`. Exit 1 / 1 ("5 errors · 20 passed" / "5 errors"). Same gap.
- For (b) I had to nest `seeded_reset` inside the fixture. At module level, strict mode refused it: `module-level-def seeded_reset line 18`, exit 3, nothing ran.

5. BUGS AND ROUGH EDGES (not scored)
- **K/M runner, `Any` input:** `x: Any = use(f)` gives `✗ test_a › runner … TypeError: typing.Any cannot be used with isinstance()`. This confirms K's NOTES finding 1. It only fires on a test default; a case input with the same annotation passed.
- **K/M check labels:** labels cut the expected dict to `{'time_to_freeze…`, so the three mock checks look alike on a pass.
- **K/M operator rule:** an operator on an input (`defaults + ["x"]`) is refused, while the message says "take it as an input of the case".
- **Q, `-vv`:** prints only dots, with no item names on a pass.
- **Q NOTES:** the test map says `tests/__fixtures__.py`; the file is `tests/loguru/__fixtures__.py`.
- **Q strict abort:** one violation in any file stops the whole run (exit 3).

I did not read oxitest's source. The installed package is a `.pth` pointing outside my allowed paths, so I judged Q's implementation from its API and the port's workarounds only. For M, I did not separately run the missing-writer mistake (same runner as K).
