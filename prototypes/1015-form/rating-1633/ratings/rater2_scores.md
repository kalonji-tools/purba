Rater 2 report (issue #1633 rating, folder `/tmp/claude-rating-1633-894c2b/blind/rater2/`)

All four versions pass on unchanged code: 24 items, exit 0. All four catch seed 1. Only PORT_T catches seed 2. ORIGINAL, PORT_K and PORT_M take the expected ending from `progress.format_pct()`, so the code under test supplies its own expected value, and the broken `%` goes unseen (exit 0). PORT_T prints the clearest failure lines. PORT_M type-checks clean, but a failure shows only `value: False`. PORT_K and PORT_T give very helpful refusal messages, but the tester must learn a 247-line rules sheet.

**1. Scores**

| version | C3 | C8 seed1 | C8 seed2 | C1 | C2 | C4 | C5 | C6 | C7 |
|---|---|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | 4 | passes | 4 | 3 | 4 | 3 | 5 | n/a |
| PORT_K | 4 | 4 | passes | 3 | 3 | 2 | 2 | 4 | 5 |
| PORT_M | 3 | 2 | passes | 4 | 3 | 3 | 2 | 4 | 5 |
| PORT_T | 4 | 5 | 5 | 4 | 5 | 2 | 2 | 4 | 4 |

**2. Evidence**

**Criterion 3 (ease of use).** In each copy (`_review/c3-*`) I did three things:
- added `message=None` with and without colors;
- added a 4-item bar with `pos=1` that must end with `" 25%"`;
- added my own test: `logger.info("{} + {} = {total}", 1, 2, total=3)` must write `"1 + 2 = 3\n"`.

All of it passed in every version.
- **ORIGINAL (4):** the easiest edits. One stacked `@pytest.mark.parametrize("message", [123, None])` gives 4 items and changes no existing value. The click test is 3 lines. Pyright reports 9 errors, all in `conftest.py`, the fixture file the test uses. The two edited files get 0 errors, and ty says "All checks passed!". pytest's failure text is complete but noisy.
- **PORT_K (4):** worked on the first try. Every case must name every input, so I also had to add `message=123` to both existing cases. Pyright and ty report 2 errors each, both there before my edits: `:13` (`"loguru.Logger" is not assignable to "loguru._logger.Logger"`) and `:33` (`"object" is not assignable to "LoggedStr"`). The runner's errors are excellent. Probe: `gives 'endng', which is no input of test_missing; did you mean 'ending'?`. The original's `if` gets `the branch at …:23 went one way: the act has one path…`. A computed expected value gets `the expected value computes 'str(100 // length).rjust(3)'… write a literal, or take it as an input`. Pyright also flags a missing input in a case: `Argument missing for parameter "ending"`.
- **PORT_T (4):** the same experience as K. Each new case must also give `cause=`, so each case passes 5 inputs and spans up to 7 lines. Pyright and ty report 2 errors each (`:15`, `:43`), both there before my edits. Refusals are clear: `the expected value computes 'TypeError if colors else AttributeError', and isinstance takes a class by its name`.
- **PORT_M (3):** pyright and ty are clean (0 errors). Adding a dataclass field plus cases was easy, but there is friction:
  - Every parametrized test needs a frozen dataclass.
  - Strict mode refuses an assert without a message (`bare-assert line 19`).
  - The port removed `length` from `_create_progress`. `length=4` was still accepted silently, through `setattr` on a 10-item bar, and the test passed for the wrong reason. I restored the parameter.
  - The run command (`-vv`) prints only dots, so I could not see my new test by name.
  - A test parameter that matches no dataclass field gives `TypeError: test_misspelled() got an unexpected keyword argument 'ending'`. It points into `oxitest/_bridge/_runners.py:160`, and pyright does not catch it.
  - Strict violations abort the run first, so they hide other errors.

**Criterion 8 (what the failure lines tell).** Outputs are saved in `_review/out-seed{1,2}-*.txt`.

Seed 1, all exit 1:
- **ORIGINAL (4):** `isinstance(TypeError("descriptor 'format' for 'str' objects doesn't apply to a 'int' object"), <class 'AttributeError'>)` on `[False]`. It shows the expected class and the actual cause, and "descriptor 'format' for 'str'" points at `str.format`. But the full ValueError text repeats twice in the `where` chain.
- **K (4):** `expected  an instance of TypeError if colors else AttributeError` / `reading TypeError("descriptor 'format'…") (TypeError)` / `inputs … colors=False`. Clear, but the reader must work out the expected class from the expression. Each passing `raises` line also dumps the 12-line loguru message.
- **M (2):** `colors = False` / `assert isinstance(...)` / `value: False` / the assert message. It never shows the actual cause, so I could not tell it became a TypeError. Even `--show-locals` shows only `e = <oxitest._bridge._raises._RaisesContext object…>`.
- **T (5):** `expected  an instance of AttributeError` / `reading TypeError("descriptor 'format' for 'str' objects…") (TypeError)` / `inputs … colors=False cause=<class 'AttributeError'>`. It tells what broke and where to look.

Seed 2:
- **ORIGINAL, K and M** exit 0 ("passes"). K's passing line even prints `'  [------…]    0'`, with no `%`, and still passes.
- **T (5):** exit 1. `✗ no_item › …endswith(ending)` / `expected  to end with '  0%'` / `reading '  [------------------------------------]    0' (str)`. The missing `%` is plain to see.

**Criterion 1 (readability).**
- **ORIGINAL (4):** short and idiomatic (10 and 20 non-blank lines). But `writer` and `runner` come from conftest out of sight, and the click test keeps an `if/else` with an assert in each branch.
- **K (3):** the click file repeats the whole test body twice to split the branch (`:61-68` and `:76-85`). It also has the odd annotation `test_item: None` (`:77`) and an unused `runner` in each case.
- **M (4):** named cases and assert messages read well. On the other side: dataclass boilerplate, a 170-character ignore line (`test_formatting.py:28`), and an autouse fixture that lives in `__fixtures__.py`.
- **T (4):** one test per file, with literal cases at the bottom and comments that explain the departures (`:42`, `click:30-31`). The case calls are verbose, and `Writer.read` and `clear` are never used.

**Criterion 2 (clarity of intent).**
- **ORIGINAL (3), K (3), M (3):** all compute the expected value as `progress.format_pct()` (ORIGINAL `:27`, K `:85`, M `:37`), so the expected text is never visible. K's failure line shows an unevaluated conditional. M's messages state intent well ("with no item to show, the line ends with the percentage"), but its failure shows only `value: False`.
- **T (5):** every expected value is a literal in the case (`cause=TypeError`, `ending="  0%"`), and failures show expected, reading and inputs.

**Criterion 4 (complexity for the tester; 5 = simplest).**
- **ORIGINAL (4):** fixture by parameter name, conftest, autouse/yield, `parametrize`, `raises`.
- **K (2) and T (2):** a 247/249-line FORM.md, and names `case`, `use`, `before` and `raises`. Rules: the act has one path, each case names each input, no default when a test has cases, no assert in the act, a computed expected value is refused, a fixture must not yield. T adds rules: a class by name, and a literal `endswith`.
- **M (3):** `oxi.parametrize` with named frozen dataclasses whose fields map to parameters, `oxi.raises`, `oxi.fixture(lifetime=, autouse=)` in `__fixtures__.py`, `Iterator[None]` and not `oxi.Yields`. Strict mode demands assert messages and refuses single-case parametrize. Each type checker needs its own ignore comment.

**Criterion 5 (complexity of the implementation; 5 = simplest).**
- **ORIGINAL (3):** the API is standard and the port needs no workarounds, but pytest is a large framework.
- **K (2):** `run.py` is 3,567 lines (3,144 of code), with 156 functions. It uses `sys.monitoring` for paths, `os.fork` at 4 sites, AST rewriting of checks, stocks and file watching. `cases.py` adds 322 lines.
- **T (2):** K plus 43 lines of class-by-name logic.
- **M (2):** a Rust binary plus a Python bridge. It loads AST-rewritten modules (`_bridge/_loader.py:184`), `parametrize.py` reaches at least line 606, and it has a 22-worker scheduler. The port needed 3 workarounds (NOTES "Forced changes"). In the two judged files only the per-checker ignore comment remains.

**Criterion 6 (minimum working test).** Counts are in section 4. Every minimum test passed, and failed when I mutated it (`_review/mut-*`).
- **ORIGINAL (5):** fewest names to learn.
- **K (4) and T (4):** the same line count, but you must know that a `raises` checked by its type alone is refused, and that `cases.py` must be importable.
- **M (4):** an assert message is mandatory under the port's strict config.

**Criterion 7 (fidelity).**
- **K (5):** the same inputs, `match=` and `isinstance` expression. The branch becomes two tests with the same checks. Only the teardown of `reset_logger` is dropped.
- **M (5):** the same checks, and it keeps the reset's teardown (a yield fixture). The unused `runner` is dropped, and `writer` became `lambda _: None`. I checked NOTES' claim that this is harmless: `_logger.py:2071` returns early without a handler, and formatting happens before any emit.
- **T (4):** the classes move into case inputs with the same values. `endswith(format_pct())` becomes the literal `"  0%"`, which checks more (it catches seed 2) but changes the meaning. NOTES admits this. The teardown is dropped.

**3. Per version**
- **ORIGINAL.** Strong: the shortest files, the easiest additions, a 6-line minimum test. Weak: misses seed 2 because its expected value is computed; 9 type errors in conftest; hidden fixtures; noisy failure output.
- **PORT_K.** Strong: the most faithful port; the best refusal messages ("did you mean"); the type checker catches case typos. Weak: misses seed 2; the click test body is duplicated; the failure line shows an unevaluated `TypeError if colors else AttributeError`; a heavy rule set and runner.
- **PORT_M.** Strong: 0 type errors; named cases; assert messages state intent; keeps the teardown. Weak: misses seed 2; failure output hides the actual value (seed 1); the run prints only dots; the helper's dropped `length` is a silent trap; typos surface as internal TypeErrors.
- **PORT_T.** Strong: the only port that catches both seeds; literal expected values; the clearest failure lines. Weak: verbose 5-input cases; the same heavy rules and runner as K; the click check is stricter than the original.

**4. Minimum working test counts** (non-blank lines; files in `_review/min-*/tests/min/`)
- **ORIGINAL:** loguru 6 lines (imports `pytest`, `loguru.logger`; names `pytest.raises`, `.value`). Click 3 lines (import `click`).
- **K:** loguru 6 lines (imports `cases.raises`, `loguru.logger`; names `raises`, `caught.value`, plus the rule "not by type alone"). Click 3 lines (import `click`).
- **M:** loguru 6 lines (imports `oxitest as oxi`, `loguru.logger`; names `oxi.raises`, `.value`, plus a mandatory assert message). Click 3 lines (import `click`; message required).
- **T:** the same as K, 6 and 3 lines.
- None of them needs a sink: loguru's default stderr handler is enough.

**5. Rough edges (not scored)**
- K and T print the full 12-line loguru error on every passing `raises` line, plus a `⚠ reads the private name _create_progress` on every case.
- M's `-vv` lists no test names, and strict violations hide other errors.
- K's long check text is cut off in the report header (`…else Attr…`).

I did not read the source of pytest or oxitest, because they are outside my folder. M's criterion 5 rests on traceback paths, the CLI help and NOTES. I ran the type checkers only on the edited copies, not on every base folder.
