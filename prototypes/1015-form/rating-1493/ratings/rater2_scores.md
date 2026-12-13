All four versions pass as delivered: 25 items each. Each also passed with my added cases and new tests (29 each). The versions differ in three places. The first is the cost of a new freezegun case: one token in ORIGINAL and PORT_M, but 19 lines in PORT_K and PORT_Q, because their form refuses a computed expected value. The second is what the type checkers report: PORT_M is clean, while the other three carry the conftest's 9–11 errors. The third is what a failing reset prints: ORIGINAL and PORT_K name the exception type and its file:line. PORT_M names only the fixture. PORT_Q refuses the whole file, gives no line, and drops that file's cases from the count.

1. SCORES (5 = best; on criteria 4 and 5, 5 = simplest)

| Criterion | ORIGINAL (pytest) | PORT_K | PORT_M | PORT_Q |
|---|---|---|---|---|
| 1 Readability | 4: 67 non-blank lines, compact parametrize tables (l.6–16). `writer` and the autouse reset are in conftest.py, so the file alone does not show them | 3: 120 lines. `@before(reset_logger)` ×8, `writer=use(writer)` ×20. The freezegun file writes the 12-item default list 3 times (ORIGINAL: 2) | 3: 142 lines. 3 one-field dataclasses (e.g. `MarkupCase`, l.140–142), a TYPE_CHECKING shim (l.15–23), a two-checker ignore comment (l.137). The freezegun file is almost word for word the original | 3: 110 lines. One reset line at the top (l.18). Untyped signatures. Same ×20 `writer=use(writer)` and 3 list copies as PORT_K |
| 2 Clarity | 3: positional tuples. Ids `ignorelist0` and `test_format[e-<lambda>-e]`. No messages. Good diff on failure (`- g?` / `+ g!`) | 4: keyword inputs, named cases. A failure prints `expected 'g?\n' (str) / reading 'g!\n' / why they differ from character 1 / inputs …`. But labels cut to `{'time_to_freeze…`, and the mock "why" says only `['ignore']: 14 items, not 13` | 4: messages state the intent (l.102–103, "a format function that omits {exception} must not get the traceback appended"). A failure shows inputs, a left/right caret and the message. But `-vv` prints only dots, and a mock failure opens at `unittest/mock.py:949` | 4: as PORT_K. Case names describe the case (`level_closed_before_opened`, `extend_by_nothing`) |
| 3 Ease of use | 5: the loguru case is 1 tuple. The freezegun case is one token, `['pymongo']`. 29 passed. Checkers unchanged: pyright 9 errors / 2 warnings, ty 9, all in the conftest | 3: the loguru case is 1 line but must restate `writer=use(writer)`. Without it: `gives no 'writer', an input of test_format with no default`, and pyright reports `Argument missing`. The freezegun case is 19 lines; a computed list is refused (`computes freezegun.config.DEFAULT_IGNORE_LIST`). A new test without `@before` gets no reset, and nothing reports it. Checkers: pyright 11/2, ty 10 | 4: each case is 1 line (`pymongo=IgnoreListCase(ignorelist=['pymongo'])`). New tests without a message: exit 3, `bare-assert line 135`, with no hint how to fix. Checkers 0/0. A misspelled field is a collection error, and the whole run collects 0 items | 3: as PORT_K, but needs no decorator: the module-top reset covers new tests. Checkers: pyright 9/2, ty 9 |
| 4 Tester complexity | 4: parametrize, fixture by parameter name, conftest, autouse, yield fixture, raises, setup/teardown_function. All widely known | 2: FORM.md is 219 lines. Names: case, use, before, raises. Rules the port had to obey: literal expected values, `match=` required, one comparison per check (the mock assert became 3 checks), each case names each input | 3: parametrize through a frozen dataclass, fixture(lifetime, autouse), `__fixtures__.py`, raises. Strict rules: a message on each assert, and no public module-level def (I hit `module-level-def seeded_reset line 18`). Stub-only types need a runtime stand-in. `Iterator[None]`, not `Yields` | 2: as PORT_K without `before`. Adds the fork model that the module-top reset depends on (FORM l.150) |
| 5 Implementation complexity | 2: pytest + _pytest ≈39.9k lines in the venv. No workarounds | 3: run.py 3305 + cases.py 317 lines in the folder: AST rewrite, a fork per case, branch tracing, stocks, stages. The port works around literal-only expected values and the `Any` crash | 2: a Rust binary (`env` prints rustc) with a Python bridge (`_bridge/_loader.py` in tracebacks). 52 public names, 6 subcommands. The port works around a FormatFunction NameError (verified), `Yields` typing, and per-checker ignores | 3: run.py and cases.py are the same files as PORT_K. The runner still holds `@before` (run.py:667), which Q's form drops |
| 6 Minimum test | 5: 6 / 4 lines. Needs only `test_` and assert | 4: 6 / 4 lines. The first freezegun try was refused; the expected value must be an input default | 4: 6 / 4 lines. Strict mode requires a message | 4: as PORT_K |
| 7 Fidelity | reference | 4: all 25 kept. Checks more: `match=` on test_invalid_format, and `==` compares by type. Changed: the mock assert is 3 equivalent checks; the computed list is written out per case; teardown dropped (each case is its own process) | 5: almost word for word. Keeps `[…] + ignorelist`, `assert_called_once_with`, and the reset before and after. Looser in one place: a raising teardown exits 0 (verified) | 4: as PORT_K. The reset runs at import. My cross-module leak probe passed in both import orders |
| 8a loguru seed | 5 | 5 | 3 | 2 |
| 8b freezegun seed | 5 | 5 | 3 | 2 |

2. PER VERSION

ORIGINAL
- Strong: compact, familiar idioms; a new case is one tuple.
- Strong: the seed output gives the phase, the file:line and the type (`conftest.py:10: RuntimeError`).
- Weak: `writer` and the reset are in conftest.py, out of sight. Ids are opaque: my pymongo case ran as `ignorelist2`.
- Weak: pyright reports 9 errors and 2 warnings, from the conftest's function attributes and the private constructor.

PORT_K
- Strong: the reset is explicit on each test. A failure block gives the case line, the assert line, and expected / reading / why / inputs.
- Strong: the best seed lines of the three ports. The rest of each case is marked `⊘ blocked: a @before raised`.
- Weak: much repetition: `@before` ×8, `writer=use(writer)` ×20, 3 list copies. My freezegun case cost 19 lines.
- Weak: a test without `@before` runs with no reset, and nothing reports it. `writer: Any` crashes the runner (verified). The `format: object` input fails both checkers.

PORT_M
- Strong: closest to the original. One-line cases. Both checkers are clean. The assert messages say what each test checks.
- Weak: a reset error prints `Error in fixture 'reset_logger': seeded`, with no type and no line, even with `--tb detail --show-internals`. Its hint points to "the exception above", which is not printed.
- Weak: strict mode aborted the whole run (exit 3) because of one public helper. A raising teardown still exits 0.
- Weak: `-vv` prints only dots, and `oxitest query tests` lists functions, not cases. I could not see my new case by name.

PORT_Q
- Strong: one reset line covers the module, and new tests need nothing. The leak probes stayed green.
- Strong: the same clear ✗ blocks as PORT_K.
- Weak: a raising reset refuses the whole file, gives no line, and its cases leave the count. FORM l.211 calls a refusal "the test's fault", but here the fault can be in the code under test.
- Weak: the same 19-line freezegun case as PORT_K, and untyped signatures.

3. MINIMUM WORKING TESTS (all pass; files in `_review/min_<version>/tests/`)

| Version | loguru | freezegun | Names a tester must know |
|---|---|---|---|
| All four | 6 non-blank lines; 1 import, `from loguru import logger` | 4 non-blank lines; 1 import, `import freezegun.config` | (see below) |
| ORIGINAL | same | same | `test_` prefix, a plain assert |
| PORT_K, PORT_Q | same | same | `test_`, and the expected-value rule |
| PORT_M | same | same | `test_`, and a message on each assert |

- In PORT_K and PORT_Q, `== freezegun.config.DEFAULT_IGNORE_LIST + ["x"]` in the assert was refused. The fix is `def test_extend(expected=freezegun.config.DEFAULT_IGNORE_LIST + ["x"])`. The only other route is a 13-item literal.
- In PORT_M, an assert without a message aborts the whole run.

4. SEEDS (all exit codes measured)

ORIGINAL
- a: `ERROR at setup of test_format[a-Message: {message}-Message: a\n]` … `tests/loguru/conftest.py:10: RuntimeError`. Whole run "5 passed, 20 errors", exit 1. File alone "20 errors", exit 1. It names the phase, the file:line and the type.
- b: `ERROR at setup of test_default_ignore_list_is_overridden[ignorelist0]` … `test_configure.py:10: RuntimeError`. Whole run "20 passed, 5 errors", exit 1. File alone "5 errors", exit 1. Same quality.

PORT_K
- a: `✗ format_message › before … @before(reset_logger) raised RuntimeError: seeded at tests/loguru/test_add_option_format.py:15 raise RuntimeError("seeded")`. Whole run "5 passed · 20 failed", exit 1. File alone "0 passed · 20 failed", exit 1. It names the hook, the type, the file:line and the source line.
- b: `@before(seeded_reset) raised RuntimeError: seeded at tests/freezegun/test_configure.py:17`. Whole run "20 passed · 5 failed", exit 1. File alone "5 failed", exit 1. Same quality.

PORT_M
- a: `Error in fixture 'reset_logger': seeded`, plus the hint. Whole run "20 errors · 5 passed", exit 1. File alone "20 errors", exit 1. It names the fixture and the message, but not the type and not where it raised (`_reset` in `__fixtures__.py`).
- b, first try (public `seeded_reset`): `STRICT VIOLATIONS … seeded_reset module-level-def seeded_reset line 18 … aborting (exit 3)`. Nothing ran, in the whole run or the file alone.
- b, second try (`_seeded_reset`): `Error in fixture 'reset_freezegun_config': seeded`. Whole run "5 errors · 20 passed", exit 1. File alone "5 errors", exit 1. Same gap as seed a.

PORT_Q
- a: `! the file is refused: importing it raised RuntimeError: seeded / so none of its tests runs`. Whole run "5 cases: 5 passed … 1 file refused", exit 1. File alone "0 cases … 1 file refused", exit 1. It gives the type, but not the line or the reset, and the 20 cases disappear from the count.
- b: the same line for the freezegun file. Whole run "20 cases: 20 passed … 1 file refused", exit 1. File alone "0 cases", exit 1. Same gaps.

5. BUGS AND ROUGH EDGES (not scored)

- PORT_K and PORT_Q runner: a computed expected value is refused on a case line, but the same value is accepted as a test's default. This is a loophole in the literal rule.
- PORT_K and PORT_Q runner: `writer: Any = use(writer)` gives `✗ … runner TypeError: typing.Any cannot be used with isinstance()`, and counts it as a failure.
- PORT_Q's FORM.md drops `@before`, but the runner still accepts it.
- PORT_K and PORT_Q: when a mock dict differs, the "why" line gives only the item count, not the extra item.
- PORT_M: a fixture setup error never shows its type or line.
- PORT_M: a raising teardown exits 0.
- PORT_M: without its runtime stand-in, a stub-only type gives `NameError: name 'FormatFunction' is not defined` at collection (verified).
- PORT_M: one bad case field stops collection for the whole run.

I did not read oxitest's source: the venv's .pth points outside my allowed paths. So PORT_M's implementation is judged by its API, its CLI and its tracebacks, not by its size. I did not check pytest's behaviour on a collection error.
