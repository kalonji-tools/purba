## What I found

ORIGINAL_pytest and PORT_T fail on both seeds. Each prints the new warning, the click line that raised it, and the test line that reached it. PORT_K prints nothing for seed 1. For seed 2 it prints only Python's own warning line on stderr, and the cases stay ✓. PORT_M names the new warning for both seeds, but inside a "⚠ suppressed" line, so it reads as an accepted warning. PORT_K and PORT_M both exit 0 on both seeds. The cause in PORT_M: its `# purba: suppress[unexpected-warning]` comment covers every warning of the test, while the original ignores only one message.

When you write tests, PORT_T states intent most clearly and type-checks clean. Its costs are dataclass boilerplate and four framework gaps that the port works around. PORT_K and PORT_M give well-structured failure reports. But their runner refuses common check shapes, and it reports one real regression at the wrong line: it reads each later check in a fork, and the fork deletes the directory first.

All scores come from runs under `/tmp/claude-rating-1631-68dc11/blind/rater3/_review/`.

## 1. Scores

| Version | C8 seed1 | C8 seed2 | C1 | C2 | C3 | C4 | C5 | C6 | C7 |
|---|---|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | 4 | 4 | 4 | 4 | 4 | 3 | 4 | reference |
| PORT_K | 1 | 3 | 3 | 3 | 3 | 2 | 2 | 4 | 3 |
| PORT_M | 2 | 2 | 3 | 3 | 2 | 2 | 2 | 3 | 3 |
| PORT_T | 4 | 4 | 3 | 5 | 4 | 3 | 2 | 4 | 4 |

All four versions have a counterpart of both seeds.

## 2. Evidence

### ORIGINAL_pytest
- **Seed 1 (exit 1):**
  - It prints `FAILED tests/click/test_testing.py::test_isolated_runner_custom_tempdir - Dep...` and `E DeprecationWarning: 'temp_dir' is deprecated` at `app/click/testing.py:781`, reached from test line 19.
  - The test's mark `@pytest.mark.filterwarnings("ignore:'isolated_filesystem':DeprecationWarning")` shows in the failure source, so you can see the ignore does not cover this message.
  - No fix is stated, and each failure also dumps the 45-line docstring of `isolated_filesystem`.
- **Seed 2 (exit 1):** both tests fail with `E RuntimeWarning: 'isolated_filesystem' changes the working directory of every thread` at `app/click/testing.py:780`. The report is as clear as seed 1.
- **C1 (4):** the test files are compact (67 + 15 non-blank lines). But `writer`, `runner` and the autouse `reset_logger` are invisible there; they live in `conftest.py`.
- **C2 (4):** the parametrize tables show the inputs, and the asserts have no messages. Under a mutation that always deletes the directory, the failure is clear: `assert False … where False = exists('…/tmpuga1icwm')` at `test_testing.py:22`.
- **C3 (4):** the None case is one token added to the list. The new click test and my own test passed on the first run (26 passed). The checkers report the same 9 pyright errors and 9 ty diagnostics as before, all pre-existing in `loguru/conftest.py`, and none new.
- **C4 (4):** a tester learns fixtures injected by name, `conftest.py`, autouse, `parametrize` with tuples, `raises(match=)`, the filterwarnings filter-string syntax, and the ini `filterwarnings=["error"]`.
- **C5 (3):** the port needs no workarounds. pytest's published API is large, and its code is not in the folder.

### PORT_K
- **Seed 1 (exit 0):** nothing is printed about the warning. The run says `22 passed`, so it tells nothing.
- **Seed 2 (exit 0):** stderr shows `tests/click/test_testing.py:21: RuntimeWarning: 'isolated_filesystem' changes the working directory of every thread`. With the streams merged, it sits under the case header, and the cases stay ✓. It tells what happened and where, but not what to change.
- **C1 (3):** the loguru file has 120 lines, with 16 `case(...)` lines that each repeat `writer=use(writer)`, and `@before(reset_logger)` ×8. The click file reads through an indirection: `existed = os.path.exists(d)` / `assert existed is True`.
- **C2 (3):**
  - Named cases (`invalid_none`) and the `expected / reading / why` report are clear.
  - Under the always-delete mutation, the run printed `✗ … › act … the act raised FileNotFoundError … at tests/click/test_testing.py:30 assert os.path.exists(d) is True`, and the check that really failed was `⊘ blocked`. With `FORM_ALONE=off` it reports correctly: `reading False (bool)` at line 32.
- **C3 (3):**
  - The None case is one `case(...)` line.
  - My own test was refused: `line 49: the expected value computes 'before'…`. I rewrote it as `os.path.samefile(os.getcwd(), before) is True`.
  - The errors are precise and actionable. Pyright reports 11 errors and 2 warnings, ty 10 diagnostics, all pre-existing in the loguru file. NOTES.md says "0 errors", which is false. None are new.
- **C4 (2):** FORM.md is 247 lines and 3646 words. The port uses `case`, `use`, `@before`, `raises` with `match=` required, the check shapes, "the act ends at the first check", the one-path rule, "each check is read alone", and a `with` as a setup.
- **C5 (2):** `run.py` is 3583 lines and `cases.py` 322 lines, with 169 functions and classes. It rewrites the test's AST, watches paths with `sys.monitoring`, and forks per case and per later check. The port reshaped `test_isolated_runner` around that fork.
- **C7 (3):**
  - All 20 loguru inputs and expected values are kept.
  - `test_invalid_format` adds a `match=`, so it checks more than the original.
  - It drops `filterwarnings=error` everywhere: seed 1 is silent and seed 2 passes.
  - It drops `os.rmdir(d)`.

### PORT_M
- **Seed 1 (exit 0):** the run prints `⚠ suppressed [unexpected-warning] line 28 gave DeprecationWarning: 'isolated_filesystem' is deprecated …; line 28 gave DeprecationWarning: 'temp_dir' is deprecated (tests/click/test_testing.py:28), and a test expects a warning by \`warns\``. Under it is the stale reason "the original ignores its DeprecationWarning", and all cases are ✓. The new warning is named, but it is filed as already accepted.
- **Seed 2 (exit 0):** the same shape, with `line 19 gave RuntimeWarning: 'isolated_filesystem' changes the working directory…` on both tests.
- **C1 (3):** as PORT_K, plus a 130-character suppression comment above each click test.
- **C2 (3):** the same misreport as PORT_K under the mutation. It also adds a false error: `! line 26 suppresses unexpected-warning, which test_isolated_runner_custom_tempdir does not break`.
- **C3 (2):**
  - Everything in PORT_K applies.
  - In addition, each new click test was refused first: `project error: [unexpected-warning] line 35 gave DeprecationWarning … a test can suppress it above its def: # purba: suppress[unexpected-warning] <reason>`.
  - That hint is helpful, but it cost two more refusals. The checker counts are the same as PORT_K.
- **C4 (2):** PORT_K's rules, plus the suppression syntax, the `unexpected-warning` check, and the "suppresses nothing" project error.
- **C5 (2):** `run.py` is 3621 lines, 38 more than PORT_K, for the warning handling.
- **C7 (3):**
  - Loguru tests keep the warning strictness: an unsuppressed warning is a project error.
  - The click tests swap the narrow ignore for a blanket suppression, so the seeds pass where the original fails.
  - If click stops warning, PORT_M exits 1 with `2 project errors` (verified), where the original passes.
  - It drops `os.rmdir(d)`.

### PORT_T
- **Seed 1 (exit 1):**
  - It prints `ERROR …::test_isolated_runner_custom_tempdir`, then `app/click/testing.py:781` with `warnings.warn("'temp_dir' is deprecated", …)`.
  - The trace shows `test_testing.py:34 … with runner.isolated_filesystem(temp_dir=tmp.path) as d:`, then `└ DeprecationWarning: 'temp_dir' is deprecated`.
  - It tells clearly what happened and where. The decorator that turns the warning into an error is not shown, and the result is labelled ERROR, not FAILED.
- **Seed 2 (exit 1):** two ERROR blocks, each ending `└ RuntimeWarning: 'isolated_filesystem' changes the working directory of every thread`.
- **C1 (3):** the loguru file has 142 lines, with 4 frozen dataclasses for the cases and a `TYPE_CHECKING` shim at L15–23. The click file reads the runner through `fx.click.runner`.
- **C2 (5):**
  - Every assert states its intent, for example "a directory under a custom temp_dir is kept after the block".
  - The cases are named.
  - Under the mutation, the failure shows the right line: `value: False … └ a directory under a custom temp_dir is kept after the block`.
- **C3 (4):**
  - The None case is `none=InvalidFormatCase(fmt=None)`, and all the new tests passed on the first run (26 passed).
  - Pyright reports 0/0/0 and ty is clean, before and after.
  - One missing assert message aborts the whole run with a terse message: `bare-assert line 7 … aborting (exit 3)`.
- **C4 (3):** a tester learns `parametrize` with dataclasses, `oxi.fixture(lifetime, autouse)`, the `__fixtures__.py` file, the `fx` proxy named by folder, injection only by annotation (`TempDir`), the strict rules, and a hand-made `catch_warnings` decorator.
- **C5 (2):** the runner's code is not in the folder. `oxitest` has 50 public names and the subcommands `debug`, `query` and `inspect`. The port works around four gaps:
  - there is no filterwarnings mark or setting;
  - `get_type_hints` runs at collection, hence the `TYPE_CHECKING` shim;
  - the checkers reject `Fixture[T]`, so the port uses `fx`, which types as `Any`;
  - the checkers reject `Yields[None]`.
- **C7 (4):**
  - All inputs and expected values and `os.rmdir(d)` are kept.
  - The narrow ignore plus the error filter are rebuilt for the two click tests, so both seeds fail as in the original.
  - It loses the error-on-warning rule for the loguru tests and for fixture setup: a warning gives `1 passed · 1 warning`, exit 0.

## 3. Strong and weak points

- **ORIGINAL_pytest:**
  - Strong: the shortest files, and both seeds fail and show the mark that did not match.
  - Weak: the fixtures are hidden in conftest, and pyright reports 9 errors in the conftest.
  - Weak: the failure output is noisy (the 45-line docstring).
- **PORT_K:**
  - Strong: the clearest refusal and failure messages (`expected / reading / why`, with the fix named).
  - Weak: deaf to both seeds (exit 0, seed 1 silent).
  - Weak: the fork per check misreports a real regression, and the case boilerplate repeats 16 times.
- **PORT_M:**
  - Strong: loguru tests get warning strictness without any setup, and the warning report names the line.
  - Weak: one suppression per test hides any new warning (both seeds pass), and it fails when click stops warning.
  - Weak: it has PORT_K's misreport, plus a false "suppresses nothing" error.
- **PORT_T:**
  - Strong: messages state intent, clean on both checkers, and the seeds behave as in the original.
  - Weak: dataclass boilerplate per test, the `fx` proxy types as `Any`, and the run aborts on one strict-rule break.

## 4. Minimum working test

| Version | loguru test | click test |
|---|---|---|
| ORIGINAL_pytest | 5 lines. Imports `pytest` and `logger`. Names: `pytest.raises`, `match=`. | 7 lines. Imports `os`, `pytest`, `CliRunner`. Names: `@pytest.mark.filterwarnings("ignore::DeprecationWarning")`, needed because of the ini error setting. |
| PORT_K | 5 lines. Imports `cases.raises` and `logger`. Names: `raises`, with `match=` required. | 5 lines. Imports `os` and `CliRunner`. `assert os.getcwd() == d` was refused, so the check became `(os.getcwd() == d) is True`. |
| PORT_M | 5 lines, the same as PORT_K. | 6 lines: PORT_K's test plus `# purba: suppress[unexpected-warning] <reason>`. |
| PORT_T | 5 lines. Imports `oxitest as oxi` and `logger`. Names: `oxi.raises`, `match=`. | 5 lines, with the assert message that strict mode requires. It reports `1 passed · 1 warning`, exit 0. For a clean `1 passed` it takes 6 lines, adding `warnings.catch_warnings(action="ignore")`. |

The files are in `_review/min_*/tests/*/test_min_*.py`.

## 5. Bugs and rough edges (not scored)

1. **PORT_K and PORT_M fork bug.** When a `with` undo deletes files, a check under the `with` is reported as "the act raised FileNotFoundError", and the real check is blocked. Both NOTES.md files document this.
2. **PORT_M false error.** After an act failure, the warning report is dropped, so a false "suppresses nothing" project error is added.
3. **PORT_K and PORT_M expected-value rule.** The "computed expected value" rule is dodged by `(x == y) is True`, and the failure report then loses the diff.
4. **PORT_K and PORT_M NOTES.** Both claim pyright reports 0 errors. Their own `CHECKERS.txt` shows 11; only the click file alone is clean.
5. **PORT_T output and references.**
   - `-vv` prints only dots.
   - A warning-only test exits 0.
   - `tests/loguru/__fixtures__.py` cites a NOTES.md section that does not exist.
6. **pytest file names.** Two test files with the same basename in two folders give an "import file mismatch" collection error.
7. **`filter=filter` in every version.** Both checkers flag it in all four versions, because loguru's stub does not accept the built-in `filter`.

I did not read the oxitest or pytest source (outside my folder), so C5 for those two rests on their published API and the port's workarounds.
