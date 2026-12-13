I ran all four versions as their RUN.md files say, and each passed 25 of 25. M and Q have the same runner: `diff` finds no difference in run.py (3,305 lines) or cases.py. They differ in one point only, which is where the reset sits. M puts `@before(reset)` on each test. Q makes one reset call at the top of the module, and each case starts in a process forked from that state. K uses oxitest. It keeps the reset as an autouse yield fixture, and it is the only version that pyright and ty both pass clean. The versions differ most in three places. First, adding cases: M and Q make you type freezegun's 12 default entries again. Second, the seeded reset: pytest and M show the line that raised, and K and Q show only the message. Third, the size and number of rules of each form.

Names used below: **ORIG** is the original pytest files. **K** is the oxitest port with an autouse fixture and dataclass cases. **M** is the case-form port with `@before`. **Q** is the case-form port with the reset at the top of the module.

## 1. Scores

| | ORIG | K | M | Q |
|---|---|---|---|---|
| 1 Readability | **4**: 67 lines in the test file plus 22 in conftest. Cases are positional tuples (loguru:9). The reset and `writer` cannot be seen from the test file. | **4**: Named cases, such as `level_twice=FormatCase(...)` (loguru:52). It has 142+26 lines, a `TYPE_CHECKING/else` stand-in (loguru:15-23) and a two-checker ignore comment (loguru:137). | **3**: The test bodies are as in the original. `@before(reset_logger)` sits on 8 tests and `writer=use(writer)` appears 20×. The freezegun default list is written 3× (fg:67-136). | **3**: The same as M without the decorators (110 lines). The reset is the bare call `reset_logger()` (loguru:18). Only its comment says that it applies to each case. |
| 2 Clarity | **4**: Inputs are positional and IDs read `ignorelist0`. A failure shows `assert 'g!\n' == 'g?\n'`, the inputs and the source. | **5**: Fields have names, and each assert states its intent ("a format function that omits {exception} must not get the traceback appended", loguru:103). A failure shows `- left: 'g!\n' / + right: 'g?\n'` with a caret, the inputs, file:line and the message. | **4**: Inputs have names. A failure shows `expected 'g?\n' / reading 'g!\n' / why they differ from character 1`, and for freezegun `why ['ignore']: 16 items, not 15`. But the "defaults + X" link is gone (literal lists, fg:66), and `assert_called_once_with` is split into 3 checks. | **4**: The same output as M. The reset's intent shows only in a comment. |
| 3 Ease of use | **5**: The new case is 1 line, and the pymongo case is 1 token. 29 passed. The checkers do not change (pyright 9 errors and 2 warnings, ty 9 diagnostics, all from the conftest copy). | **4**: Each case is 1 line. My new tests were refused with `bare-assert line 194`, exit 3. After I added messages: 29 passed, pyright 0, ty "All checks passed!". | **3**: The loguru case without `writer=use(writer)` was refused ("gives no 'writer', an input of test_format with no default"), and both checkers flagged it too. `DEFAULT_IGNORE_LIST + ["pymongo"]` was refused ("the expected value computes …"), so the case took 17 lines. A new test also needs `@before`. 29 passed. The checkers do not change (11 errors and 2 warnings, ty 10). | **3**: The same refusals as M. The loguru case fits in 1 line, and pymongo takes 17. A new test needs nothing extra. 29 passed. The checkers do not change (9 errors and 2 warnings, ty 9). |
| 4 Tester complexity | **4**: fixture with autouse and yield, conftest.py discovery, injection by parameter name, parametrize, raises, and the magic names `setup_function`/`teardown_function`. | **3**: `oxi.fixture(lifetime=, autouse=)`, the scope of `__fixtures__.py`, `oxi.parametrize(name=FrozenDataclass)`, the strict rules (bare-assert, module-level-def), and two typing traps: `get_type_hints` at collection, and `Iterator[None]` in place of `oxi.Yields`. | **2**: FORM.md is about 219 lines. These files use `case`, `use`, `before`, `raises` (with `match` required), "the act ends at the first check", "expected is a literal", "a test with cases has no default", "a mock assert is not a check", and `==` that also compares types. | **2**: The same as M without `before`. It adds the fork-after-import model: module-top state is the start of each case, and all modules share one parent. |
| 5 Implementation complexity | **4**: The runner is not in the folder. The port uses 5 API pieces and needed no workarounds. | **3**: The runner is not in the folder. `oxitest.__all__` has 45 names, and the CLI has debug, query and inspect. The port needed 3 workarounds: a runtime stand-in for the stub-only `FormatFunction`, `Iterator[None]`, and two-checker ignore comments. | **2**: The runner is in the folder: run.py has 2,948 non-blank lines and cases.py 238 (assert rewriting, one fork per case, path monitoring, stages and stocks). I confirmed a bug: `Any` on a `use()` default gives "TypeError: typing.Any cannot be used with isinstance()". The port works around it with literal lists, the 3-check split and an untyped `writer`. | **2**: The same runner (diff is empty). Its FORM.md:208 refuses `@before`, but the runner still accepts it. |
| 6 Minimum test | **5**: 6 and 4 lines, 1 import each. Names: `test_` and `assert`. | **4**: The same lines, but each assert needs a message, or the run aborts with exit 3. | **3**: The loguru test is the same as pytest's. The freezegun test must hold the 13-item literal (347 characters against 200). | **3**: The same as M. |
| 7 Fidelity | the reference | **5**: All 11 tests keep the same inputs and checks, `assert_called_once_with` included. The reset runs on both sides. Messages are added. The `Writer` class drops `clear`, which no test used. One looser point: a teardown that raises still gives "20 passed", exit 0 (confirmed). | **4**: The inputs are the same. Teardown is dropped, which does not matter when each case is its own process. `assert_called_once_with` became `call_count`/`args`/`kwargs`, which checks the same thing. `test_invalid_format` adds `match=`, so it checks more. `==` compares types. | **4**: As M. For these files the module-top reset does the same job: I confirmed that a module's own top reset clears what an earlier module's import left. |
| 8a loguru seed | **5**: `conftest.py:10: RuntimeError` / `E RuntimeError: seeded`, "ERROR at setup" | **3**: `Error in fixture 'reset_logger': seeded`. It gives no exception type and no line. | **5**: `@before(reset_logger) raised RuntimeError: seeded at …:15 raise RuntimeError("seeded")` | **3**: `the file is refused: importing it raised RuntimeError: seeded`. It gives no line. |
| 8b freezegun seed | **5**: `setup_function` → `test_configure.py:10: RuntimeError` | **3**: `Error in fixture 'reset_freezegun_config': seeded` | **5**: `@before(seeded_reset) raised RuntimeError: seeded at …:17` | **3**: The same refused-file line as 8a. |

## 2. Each version

- **ORIG.** Strong: it is the shortest (67/85 lines), adding a case costs 1 line, and the seeded traceback points to the exact line. Weak: the reset and `writer` live in another file, the case tuples are positional, and IDs read `ignorelist0`. The copied conftest gives 9 pyright errors.
- **K.** Strong: named dataclass cases, a message on each assert, clean output from both checkers, and the best failure diff (with a caret). Weak: the strict mode aborts on bare asserts and on public helpers. A stub-only type needs a runtime stand-in (loguru:15-23). `-vv` prints only dots, so no test name shows on a pass. A setup error has no type and no line. A raising teardown passes with exit 0.
- **M.** Strong: the reset shows on each test, and the failure report is precise (expected, reading, why, inputs, case line and assert line). Weak: `writer=use(writer)` appears 20×, the expected value must be a literal (the 12 defaults are typed again), and the runner has 3.2k lines with an `Any` crash.
- **Q.** Strong: the files are the shortest of the case-form ports, and a new test needs no decorator. Weak: when the reset raises, the whole file is refused with no line, and its 20 cases drop out of the count ("0 cases"). The per-case meaning of the reset depends on knowing the fork model. Its rules sheet and its runner disagree on `@before`.

## 3. Minimum working tests

These are saved under `_review/min/{ORIG,K,M,Q}/tests/`, and all of them pass. The writer is `written.append`. No version needed the reset or a framework import.

| | loguru: non-blank lines, imports | freezegun: non-blank lines, imports | Names the tester must know |
|---|---|---|---|
| ORIG | 6, `from loguru import logger` | 4, `import freezegun.config` | `test_`, `assert` |
| K | 6, same | 4, same | adds: each assert has a message (otherwise `bare-assert`, exit 3) |
| M | 6, same | 4 (347 characters), same | `test_`, checks come last; `DEFAULT_IGNORE_LIST + ["x"]` is refused, so the 13 items are written out |
| Q | 6, same | 4 (347 characters), same | as M |

## 4. Seeds

Each line gives the whole run, then the seeded file alone.

- **ORIG a.** Whole: "5 passed, 20 errors", exit 1. Alone: "20 errors", exit 1. Each error says `ERROR at setup of test_format[…]` with a traceback to `conftest.py:10 raise RuntimeError("seeded")`. It names the phase, the file, the line and the exception.
- **ORIG b.** Whole: "20 passed, 5 errors", exit 1. Alone: "5 errors", exit 1. The traceback goes `setup_function()` → `seeded_reset()` → `test_configure.py:10`. It gives the full path to the raise.
- **K a.** Whole: "20 errors · 5 passed", exit 1. Alone: "20 errors", exit 1. Each error says `Error in fixture 'reset_logger': seeded`, with the hint "check the fixture function body for the exception above… error is in setup (before yield)". It names the fixture and the phase. It gives no type and no line, and the "exception above" is not printed.
- **K b.** My first seed, a public `seeded_reset`, was refused before the run: `module-level-def seeded_reset line 18`, exit 3, with no hint. Renamed `_seeded_reset`: whole "5 errors · 20 passed", exit 1; alone "5 errors", exit 1. Each error says `Error in fixture 'reset_freezegun_config': seeded`, with the same gaps as K a.
- **M a.** Whole: "5 passed · 20 failed", exit 1. Alone: "0 passed · 20 failed", exit 1. Each case says `✗ format_message › before …:41 / @before(reset_logger) raised RuntimeError: seeded / at …:15 raise RuntimeError("seeded")`, and its checks show `⊘ blocked: a @before raised`. It gives the hook, the type and the source line. The case counts as "failed", not as an error.
- **M b.** Whole: "20 passed · 5 failed", exit 1. Alone: "0 passed · 5 failed", exit 1. Each case says `@before(seeded_reset) raised RuntimeError: seeded at …:17`. It gives the same detail as M a.
- **Q a.** Whole: "5 cases: 5 passed … · 1 file refused", exit 1. Alone: "0 cases … 1 file refused", exit 1. The line is `! the file is refused: importing it raised RuntimeError: seeded / so none of its tests runs`. It gives the type and says the fault is at import. It gives no line, and the 20 cases are not counted.
- **Q b.** Whole: "20 cases: 20 passed … · 1 file refused", exit 1. Alone: "0 cases … 1 file refused", exit 1. The line is the same as Q a, with the same gaps.

## 5. Bugs and rough edges (not scored)

- **K:** `-vv` prints only dots, as K's own NOTES say.
- **K:** a raising teardown gives "20 passed", exit 0, and only a notice box. I confirmed this.
- **K:** strict mode refuses a public module-level helper with no fix hint. A `_` prefix is accepted.
- **K:** NOTES.md:21 says the fixture is in `tests/__fixtures__.py`. It is in `tests/loguru/__fixtures__.py`.
- **M and Q (shared runner):** `Any` on a `use()` default crashes with a TypeError, and the case counts as failed. I confirmed this.
- **M and Q:** state that a module sets at import reaches later files. I confirmed this: without a reset, the reading was 13 where 12 was expected.
- **M and Q:** each failed case prints "random was seeded for this case…", 20× in seed a, although no test uses `random`.
- **M and Q:** a check's label is cut at `{'time_to_freeze…`.
- **Q:** FORM.md refuses `@before`, but the shared runner accepts it, so Q's form exists only in its docs.
- **Q:** a file whose import raises shows no line, and its cases drop out of the count.
- **ORIG, M and Q:** the copied loguru conftest code gives 9 errors in each checker.

All my files are in `<eval>/blind/rater3/_review/`: the seed copies and outputs are in `seed/`, the added cases are in `ease/`, the failure checks are in `fail/`, and the rest are in `min/` and `probe_*`.

What I did not check: I did not read oxitest's source, because it is installed from a path outside my folder. K's score for criterion 5 therefore rests on its public API and on the workarounds the port needed. I counted the minimum freezegun test in M and Q with the 13-item list on one line; with one item per line it would be 16 lines.
