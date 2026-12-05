# Rater 3 (K = oxitest, M = form)

The rater's final report, as it returned it.

RATER 3 REPORT. I ran everything below. Scratch work is in $EVAL/blind/rater3/_review/.

Summary: The two ports split along one line. PORT_M (the custom form with run.py, cases.py and FORM.md) is the only version that checks shared state on its own. It caught both leaks and named the test that caused each, but it has the most rules to learn. PORT_K (oxitest) is the cleanest under the type checkers (0 errors) and has the clearest intent messages. However, it turns a failing teardown check into a hidden warning and exits 0. The pytest original is the shortest and easiest to change, but it says nothing about leaks unless the tester writes the check, and it says nothing at all about stray files.

## 1. Table (1–5, 5 = best; for both complexity rows, 5 = simplest)

| Criterion | ORIGINAL_pytest | PORT_K | PORT_M |
|---|---|---|---|
| 1 Readability | 4 | 3 | 4 |
| 2 Clarity | 4 | 5 | 4 |
| 3 Ease of use | 4 | 3 | 4 |
| 4 Complexity, tester | 4 | 3 | 2 |
| 5 Complexity, impl. | 3 | 2 | 2 |
| 6 Minimum test | 5 | 4 | 5 |
| 7 Fidelity | n/a (reference) | 5 | 4 |
| 8 Shared file + undo | 4 | 2 | 5 |
| 9 Two leaks | 3 | 2 | 4 |

Evidence per criterion:
- **1 Readability**
  - O: 87 lines, but the `writer` fixture is injected from conftest by name only. The dbm half uses inheritance plus setup_class and teardown_method, and it needs `python_classes = "*Test"` in pyproject.toml.
  - K: 186 lines (2.1× the original). It needs 4 frozen dataclasses, even for one field (`ColorizeCase(colorize=True)`). There is a TYPE_CHECKING/else stand-in at lines 15–23, and per-checker ignore comments at line 137.
  - M: 156 lines. Each case is a keyword line, `format_a = case(test_format, message="a", …)`, and each fixture shows as a default, `writer: Writer = use(Writer)`. But `@before(reset_logger)` repeats 8 times.
- **2 Clarity**
  - K has an intent message on each assert ("a format function that omits {exception} must not get the traceback appended"), and its failures show inputs, a left/right diff and the message.
  - M's failure has the best layout: case line, assert line, expected, reading, `why  they differ from character 1`, and inputs. But its asserts carry no intent, and it writes `isinstance(…, NoValue)` instead of `== NO_VALUE`.
  - O's failure is the stock pytest diff.
- **3 Ease of use**
  - Adding case "g" took 1 line in every version.
  - O: the new test passed first time. An arity mistake is caught only at collection (exit 2), and neither checker sees it. Baseline checker noise is 10 pyright errors and 9 ty diagnostics.
  - K: the first run aborted with `test_level_filters_lower bare-assert line 195 … aborting (exit 3)`, and I had to add a message. A typo (`mesage=`) was caught by pyright ("No parameter named "mesage"") and by ty (unknown-argument), and at run time as a raw traceback that includes oxitest's `_bridge/_loader.py` frame.
  - M: the new test passed first time. The same typo was caught by both checkers, and the runner printed `gives 'mesage', which is no input of test_format; did you mean 'message'?`. The form's rules refused natural code with precise lines: an assert between two acts ("an assert ran in the act at …:172"), `raises(TypeError)` with no match, and `== n * 1` ("the expected value computes `n`").
- **4 Complexity, tester**
  - O: pytest's usual parametrize, fixtures, conftest and autouse.
  - K: fixture lifetimes, `__fixtures__.py`, `fx: Fixtures`, parametrize with dataclasses, the strict rules, `current_test().on_teardown`, and FrozenProxy. oxitest exposes 52 public names.
  - M: FORM.md is 210 lines of rules (act and check, one path, literal expected value, the shape of a `try`, stocks, stages, the watched folder), plus 7 imports and 3 stock bases.
- **5 Complexity, implementation**
  - O: standard pytest features, with no workarounds.
  - K: a compiled runner that loads modules through an AST rewrite, a FrozenProxy, `get_type_hints` at collection, and a scheduler. The port needed 5 workarounds, which NOTES lists and I confirmed in part.
  - M: run.py has 3247 lines and cases.py 315. It does AST rewriting, branch tracking with `sys.monitoring`, `os.fork` per case and per check, and signal guards. It runs only on POSIX with Python 3.12 or later.
- **6 Minimum test**: see section 5.
- **7 Fidelity**: see section 2.

## 2. Per version

- **ORIGINAL_pytest**
  - Strongest: the shortest, most familiar code. Adding a case is one tuple.
  - Weakest: its leak handling is silent. pytest 9 never calls the module `teardown()`, so a run left `test_51122160.db.db` and `.rw.lock` in the working directory (I saw this in _review/O). The checkers show 10 pyright errors and 9 ty diagnostics at baseline.
- **PORT_K**
  - Strongest: 0 pyright errors and "All checks passed!" from ty. Named, typed cases. Intent messages on every assert.
  - Weakest: a fixture teardown that raises is only a warning. My broken undo printed `10 passed … 6 warnings (--warnings to expand)` and exit 0.
  - The port also needed `str(fx.dbm_file)` because of FrozenProxy, and a runtime stand-in for the stub-only `FormatFunction`.
  - Fidelity: the same checks. A class under `if has_fcntl` became a runtime skip. setup_class now runs once per item. The module teardown now runs, which is stricter than the original.
- **PORT_M**
  - Strongest: stock checking is built in. A wrong restore fails the case, names the restore line, and blocks each later case that uses the file. The runner watches the working folder.
  - Weakest: the most rules to learn, and some refusals of natural code.
  - Fidelity: `test_invalid_format` gained a match regex (it checks more). The dbm file moved from the working directory to `tempfile.gettempdir()` (a different place). setup_class was dropped. `== NO_VALUE` became `isinstance(…, NoValue)`; this is equivalent, because NoValue is an enum with one member (verified). Each case is now checked to leave the file unchanged (it checks more).

## 3. Criteria 8 and 9

Criterion 8:
- **O = 4.** 24 added lines. A teardown assert gave `ERROR at teardown of DBMBackendTest.test_backend_set_get_value … the undo did not put the file back`, with a dict diff, and exit 1. With the assert removed, it printed `10 passed` and exit 0. The checkers added nothing; the counts stayed 10/9.
- **K = 2.** 29 added and 3 removed lines. The same assert printed only a warning, and exit 0. Without the assert it was silent. Both checkers caught my wrong return type, `dict[bytes, bytes]`.
- **M = 5.** 17 added and 15 removed lines, because the stock already existed. A broken undo gave `left the stock DbmFile changed: after its restore (…:57) its fingerprint differs`, the other 9 cases blocked, and exit 1. With Fingerprints removed, the whole file was refused before the run: `the stock DbmFile offers Checkpoints and no Fingerprints, so nothing can tell whether its restore restored it`, exit 1. One limit: there is no end-of-run hook, so the seeded file stays in /tmp after the run.

Criterion 9:
- **O = 3.**
  - Leak (a): `ERROR at teardown of test_overwrite_seed` with `{b'seed': b'2'} != {b'seed': b'1'}`, plus FAILED test_seed_is_one, exit 1. This is enough to find the test, but the line shown is the fixture's line 181, not the overwrite line. It works only because I wrote the check.
  - Leak (b): `11 passed`, exit 0, and nothing printed. A tester would find leftover.txt only by listing the folder and searching for its name.
- **K = 2.**
  - Leak (a): only test_seed_is_one FAILED (b'2' != b'1'), exit 1. The culprit appears only in a teardown notice, under -vv or --warnings; the default output says `1 warning (--warnings to expand)`, and there is no diff.
  - Leak (b): `11 passed`, exit 0, nothing printed.
- **M = 4.**
  - Leak (a): `✗ test_overwrite_seed › stock … after its restore (…:57) its fingerprint differs` and `⊘ test_seed_is_one blocked … since test_overwrite_seed (…:141)`, exit 1. It does not say which key changed.
  - Leak (b): `✗ test_seed_is_one › tree … the case made or changed leftover.txt, which is kept`, exit 1. It names the test and the file, but not the fixture or its line.

## 4. Overall ranking (equal weight on each criterion; fidelity applies to the ports only)

- ORIGINAL_pytest: 3.88 (31 over 8 criteria).
- PORT_M: 3.78 (34 over 9).
- PORT_K: 3.22 (29 over 9).

Ranking: Original ≥ M > K. Between the ports, M is ahead. If the shared-state criteria (8 and 9) carry double weight, M ranks first: M 4.27, O 3.6, K 2.91.

## 5. Minimum working test (_review/minO, minK, minM; all pass, and all are clean under both checkers)

- **O:** 6 non-blank lines, 1 import (`from loguru import logger`). Names to know: the `test_` prefix and `assert`.
- **K:** 6 lines, 1 import. Names to know: `test_` and strict mode, which aborts if the assert has no message.
- **M:** 6 lines, 1 import. Names to know: `test_` and "the checks come at the end". It printed `✓ test_min › out == ['a\n']`.

The body is the same in all three: `out = []`, `logger.add(out.append, format="{message}")`, `logger.debug("a")`, `assert out == ["a\n"]`.

## 6. Bugs and rough edges (not scored)

- The original's nose-style module `teardown()` is never called under pytest 9, so it leaves dbm files in the working directory.
- K: a fixture teardown failure becomes a warning that is hidden by default, and the run exits 0. NOTES confirms this.
- K: a typo at collection prints oxitest's internal loader frame in the traceback.
- M: the shared file sits in the system /tmp, so concurrent runs or other raters' runs use the same path. With no end-of-run hook, my seeded file stayed there; I deleted only those two exact paths afterwards.
- M: a stock failure does not show what differs between the two fingerprints.
- M's checkers show 6 pyright errors and 4 ty diagnostics at baseline, all from the original code, so a new error is easy to miss.

I did not check the ports on a platform without fcntl. I read oxitest's public docstrings and `--help` output, not its installed source.
