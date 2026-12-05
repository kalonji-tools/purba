# Rater 1 (K = oxitest, M = form)

The rater's final report, as it returned it.

Summary: PORT_M scores highest overall, but only just ahead of the original. It has the only runner that checks a shared-state undo on its own and catches both leaks with exit 1. The cost is a 210-line rules sheet and a 3,562-line runner. The original pytest version is the simplest to write and read, but pytest says nothing about either leak unless the tester writes the check. PORT_K is clean under both type checkers and has the clearest per-test intent. It is weakest on shared state: a failed undo check is a collapsed warning with exit 0, and a fixture that uses another fixture took three tries.

All of my work is under $EVAL/blind/rater1/_review/ (O, K, M, the *_nocheck / *_leaka / *_leakb copies, and min/).

## 1. Scores (5 = best; for both complexity rows, 5 = simplest)

| Criterion | ORIGINAL_pytest | PORT_K (oxitest) | PORT_M (own form) |
|---|---|---|---|
| 1 Readability | 4 | 3 | 4 |
| 2 Clarity | 3 | 4 | 4 |
| 3 Ease of use | 4 | 3 | 4 |
| 4 Complexity for the tester | 4 | 2 | 2 |
| 5 Complexity of the implementation | 3 | 2 | 2 |
| 6 Minimum working test | 5 | 4 | 5 |
| 7 Fidelity | n/a | 4 | 4 |
| 8 Shared file with an undo | 4 | 2 | 5 |
| 9 Two leaks | 3 | 2 | 4 |

Evidence per row:
- **Readability:**
  - The original is 87 lines and idiomatic. The `writer` fixture is injected by name from conftest.
  - K is 186 lines. It needs a dataclass for each parametrize, a `TYPE_CHECKING`/else runtime shim for `FormatFunction` (lines 15-23), and a line 137 longer than 130 characters with per-checker ignores.
  - M tests are plain functions, and each case is a named module-level line: `format_a = case(test_format, message="a", …)`. But `@before(reset_logger)` is repeated on all 8 tests.
- **Clarity:**
  - The original's case ids are hard to read, for example `test_format[e-<lambda>-e]` and `test_invalid_format[format2]`.
  - K has named cases (`function_constant`) and an intent message on each assert. A failure prints `exclaim - test_format`, the inputs, a left/right diff and the message.
  - M's failure is the best on screen: `expected 'g?\n' / reading 'g!\n' / why they differ from character 1 / inputs … / --seed N repeats it`. But M has no intent messages, and its case names are `format_a`…`format_f`.
- **Ease of use** (case "g" plus my new `test_level_filter`):
  - Original: 1 line plus 5 lines, no friction. ty and pyright already report 9 and 10 errors on the untouched tree, so they are of little use. One bad case breaks collection of the whole file.
  - K: the case is 1 line. The new test hit strict mode: `test_level_filter bare-assert line 195 … aborting (exit 3)`. The error was clear, and adding a message fixed it. Both checkers stay at 0, and both caught my typo `mesage`. At runtime the same typo gives `collected 0 items`, so the whole file is lost.
  - M: 1 line plus 6 lines, no friction. A typo refuses only that case, `gives 'mesage' … did you mean 'message'?`, and the other cases still run. ty and pyright catch it too, through ParamSpec, but against 6/4 errors already in the port.
- **Complexity for the tester:**
  - Original: fixture, scope, autouse, yield, parametrize, conftest.
  - K: lifetime tiers, `Fixture[T]` versus `fx: Fixtures` (plain by-name injection fails), `str()` to unwrap FrozenProxy, frozen-dataclass cases, strict rules (an assert message, `_` on helpers), `__fixtures__.py`, `current_test().on_teardown`. A subclass does not collect inherited tests.
  - M: FORM.md is 210 lines. It covers the act/check split, the one-path rule, literal-only expected values (`== NO_VALUE` refused, verified), `raises` needing `match=`, refused versus failed, stocks with three bases, stages, and tunes.
- **Complexity of the implementation:**
  - pytest is large, but this suite needs only fixtures and parametrize, and no workarounds.
  - oxitest is a Rust runner with a Python bridge that rewrites modules (a traceback shows `_bridge/_loader.py` doing `exec(code…)  # AST-rewritten`). It has about 50 public names. The port needed workarounds for `get_type_hints` at collection, for FrozenProxy, and for inherited tests.
  - M is `run.py` (3,247 lines, 110 top-level defs) plus `cases.py` (315 lines). It forks each case, traces lines and branches, rewrites asserts, takes fingerprints and walks the folder tree.
- **Minimum working test:** see section 5.
- **Fidelity:**
  - K checks the same values. It adds a message to each assert. It turns the 4 classes into parametrize cases. It runs `setup_class` per item. It deletes the db files, which pytest 9.2 never does: I confirmed the original leaves `test_51122160.db.db` and `.rw.lock` behind. A teardown exception is looser, only a notice. `DBMBackendTest` is skipped instead of not defined.
  - M checks more: it adds `match=` to `test_invalid_format`. Restore and the folder watch are also extra. `isinstance(…, NoValue)` is equivalent here, because `NoValue` is a one-member Enum (I checked). It checks differently: the shared file moved from the working directory to the system tempdir, `setup_class` is gone, `random` is seeded per case, and there is no reset after a case (the case's process ends).
- **Criterion 8:**
  - Original: 23 added lines. Two fixtures, the check is my own teardown assert, no new type errors.
  - K: about 29 added lines. A by-name parameter and `fx: Fixtures` in a fixture both failed with `undo() missing 1 required positional argument` and a misleading hint (`the error is in setup (before yield)`). `dbm_file: Fixture[str]` worked, but ty reports `invalid-type-form: Non-generic class _FixtureType cannot be specialized`.
  - M: about 14 added lines on the existing `DbmFile` stock (restore deletes only added keys, plus a seed at import), no new type errors.
- **Criterion 9:** see section 3.

## 2. Per version

- **ORIGINAL_pytest:** Strongest: the shortest tests and the lowest learning cost (1-line case, 5-line test, 6-line minimum test). Weakest: the runner says nothing about shared state. Leak (b) gave `10 passed`, exit 0, and `leftover.txt` stayed. Pytest 9.2 also never calls the module's `teardown()`, so the stock suite leaks db files. The type checkers are noisy (pyright 10 errors, ty 9) because of the function-attribute `writer`.
- **PORT_K:** Strongest: pyright 0 / ty 0 on the port, named cases, an intent message on every assert, and a clear strict-mode error. Weakest: undo and teardown problems are swallowed. `fixture 'undo' teardown failed during …test_add_key[added_a]` is printed below the summary and counts as `1 warning (--warnings to expand)`, exit 0. Fixture-to-fixture injection was trial and error, and it then breaks ty.
- **PORT_M:** Strongest: it is built for shared state. The runner checks the undo, blocks later cases that take a stock left changed, and watches the run's folder for leftover files. Its failure output is the most explicit. Weakest: a large rule set and a 3.5k-line runner. Nothing runs at the end of a run, so the seed had to go into module import code. The port leaves 6 pyright and 4 ty errors.

## 3. Criteria 8 and 9, one line each

- **Criterion 8:**
  - Original, 4: the undo check is my own assert in the fixture teardown. On a broken undo it gave `ERROR at teardown of test_add_key[added_a] … {b'seed': b'2'} != {b'seed': b'1'}`, exit 1. With the assert removed, the run was silent: `10 passed`.
  - K, 2: the same tester-written check cannot fail the run. It gave `10 passed … 1 warning (--warnings to expand)`, exit 0. With the check removed, the run was silent.
  - M, 5: `Fingerprints` lets the runner check the undo. With it removed, every case is refused before the run: `the stock DbmFile offers Checkpoints and no Fingerprints, so nothing can tell whether its restore restored it … 10 refused`, exit 1.
- **Criterion 9:**
  - Original, 3. (a) The ERROR names `test_add_key[added_a]` and shows the seed diff. It points at the fixture's line 178, not the write at line 184. (b) Silent, exit 0. A tester finds the file only with `git status`.
  - K, 2. (a) Exit 1 only because the victim `test_seed_is_one` failed. The culprit appears only in the teardown notice; without the victim test the run exits 0. (b) Silent, exit 0.
  - M, 4. (a) Exit 1 with `✗ added_a › stock … left the stock DbmFile changed: after its restore (tests/test_dbm_backend.py:52)`, and later cases are `⊘ blocked … since added_a`. It does not say which key changed or name the write line 142. (b) Exit 1 with `✗ added_a › tree … the case made or changed leftover.txt, which is kept`, and the same for added_b. It names the case and the file, but not the `scratch` fixture or its line.

## 4. Overall ranking

Weights: readability 10, clarity 15, ease of use 15, complexity for the tester 10, complexity of the implementation 5, minimum test 5, fidelity 15, criterion 8 12.5, criterion 9 12.5. The original's average leaves fidelity out and rescales over the other 85.
1. PORT_M: 3.88
2. ORIGINAL_pytest: 3.68
3. PORT_K: 2.95

M and the original are close. If you weigh shared state lightly, the original wins.

## 5. Minimum working test (in `_review/min/`; each passed)

| Version | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| Original | 6 | 1 (`from loguru import logger`) | the `test_` prefix and a plain `assert` |
| K | 6 | 1 | the `test_` prefix, plus: under `strict = "abort"` the assert needs a message, or the run aborts with exit 3 |
| M | 6 | 1 | the `test_` prefix, plus the check rules (asserts at the end, one comparison, literal expected value) |

The test is `written = []; logger.add(written.append, format="{message}"); logger.debug("a"); assert written == ["a\n"]`. Neither port needs an import from its own framework.

## 6. Bugs and rough edges (not scored)

- M puts the shared dbm file in the system tempdir (`/tmp/test_51122160.db`). Parallel runs from other folders would collide on it, so I ran M with `TMPDIR` set to a folder under `_review/tmp`.
- K: `oxitest --color=never tests/x.py -k foo` errors with `unexpected argument '--color'`, but the real problem is `-k`, which does not exist. `oxitest run --help` shows no name filter at all.
- K: in the leak (a) run, the teardown-failure notice appears under the `fixture cache:` stats block, after the summary.
- The pyright/ty errors that M leaves come from the original code: loguru internals and `_backend_loader`.
- In my environment, `ls | grep` hung once; I used `find` after that.

Not done: I did not read oxitest's source, which is outside my folder; I judged it from its CLI, public docstrings and behaviour. Each run was done once, with no timing measurements.
