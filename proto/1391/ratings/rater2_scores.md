# Rater 2

The report of rater 2, as it returned it. `PORT_R` is purba, and `PORT_T` is oxitest ([`KEY.txt`](KEY.txt)).

The three versions are close. I rank PORT_R first, the original second and PORT_T third, and the order turns mostly on criteria 8 and 9. PORT_R is the longest and slowest to extend, but its runner catches both bad skip reasons (a `None` one and an empty one) with exact one-line messages. PORT_T reads best when a test fails and passes both type checkers with no errors. But it accepted a `None` reason with no output at all and exit 0, and it aborts the whole suite on an empty reason. The original is the shortest and easiest to extend. It accepted an empty reason and printed only "Skipped".

**1. Scores (5 = best; for the two complexity rows, 5 = simplest)**

| Criterion | ORIGINAL | PORT_R | PORT_T |
|---|---|---|---|
| 1 Readability | 5 | 3 | 4 |
| 2 Clarity | 4 | 4 | 5 |
| 3 Ease of use | 5 | 2 | 4 |
| 4 Complexity for the tester | 3 | 4 | 2 |
| 5 Complexity of the implementation | 2 | 3 | 2 |
| 6 Minimum working test | 5 | 5 | 4 |
| 7 Fidelity | — | 4 | 5 |
| 8 Reason that is not a str | 4 | 5 | 1 |
| 9 Empty reason | 1 | 5 | 4 |

Evidence behind the main scores:
- **Size:** 111 non-blank lines in the original, 258 in PORT_R, 200 in PORT_T.
- **Readability:** the original's parametrize table is 6 lines (`test_add_option_format.py:6-15`). PORT_R repeats `reset_logger()` 21 times and the try/except `error = None` block 9 times. PORT_T has the `TYPE_CHECKING` shim at L48-56 and a `# pyright: ignore … # ty: ignore` line at L170.
- **Clarity, the same wrong expected value ("g?") on screen in each runner:**
  - pytest: `assert 'g!\n' == 'g?\n'` plus a diff, under the id `test_format[g-{message}!-g?\n]`.
  - purba: `expected 'g?\n'` / `reading 'g!\n'`.
  - oxitest: the case values, left/right with a caret, and the intent message `format '{message}!' should render 'g' as 'g?\n'`.
  - The original loses one point for its hidden autouse fixture and its by-name fixture injection.
- **Ease of use, adding case "g":**
  - Original and PORT_T: one line each.
  - PORT_R: a new 7-line function copied from a sibling.
- **Ease of use, my new test (a sink at level INFO drops DEBUG):**
  - Original: passed on the first run.
  - PORT_R: four runs. 1) `project error: the parameter writer has no default…`. 2) `raised: NameError: name 'writer' is not defined`, with no test line number. 3) `[assert-before-expectation] line 261: an assert ran in the act; one test checks one state…`. 4) Passed. Each message was clear, but the rules forced three rewrites.
  - PORT_T: two runs. The first gave `test_level_filters_lower_messages  bare-assert  line 195`, exit 3, with no hint of the fix (add a message). The second passed.
- **Type checkers on the changed copies:**
  - PORT_T starts at 0 diagnostics. A typo `expect=` in a FormatCase drew `error[unknown-argument]` and `error[missing-argument]` at `:65`.
  - The original starts at 9 ty diagnostics and 11 pyright diagnostics, all in conftest/fixture code. A 2-tuple case was not caught by ty; pytest caught it at collection with a clear message.
  - PORT_R starts at 24 ty and 41 pyright diagnostics, so a new one is buried.
- **Tester concepts:**
  - The original needs fixtures, conftest, autouse, yield, the parametrize tuple form, `raises(match=)` and `skipif(reason=)`.
  - PORT_R needs only `skip_if`, plus about ten body rules in a 54-line TESTS.md: expectation last, literal on one side, one comparison, second path, no foreign decorators, no parameters.
  - PORT_T needs fixture lifetime and autouse, `__fixtures__.py`, injection by type (`tmp: TempDir`), frozen-dataclass cases, strict rules (an assert message is mandatory), `Iterator` instead of `Yields`, and a runtime shim because parametrize calls `get_type_hints`.
- **Implementation:**
  - pytest and oxitest both carry fixture DI, parametrize and marks. oxitest also has a scheduler and workers (`scheduling: serial (est. 24ms <= spawn overhead…)`), an AST-rewriting loader, a TUI, debug and coverage.
  - purba has no fixtures, no parametrize and no raises. It does do AST and coverage analysis of the test body ("second-path") and has a query language.

**2. Per version**

- **ORIGINAL**
  - Strongest: the shortest form. Case "g" was one line, and the new test passed on the first run.
  - Weakest: an empty reason is silently accepted (`SKIPPED [1] tests/test_template_strings.py:12: Skipped`, exit 0).
  - `writer` is untyped, so 9 checker errors sit in conftest and the checkers cannot see fixture types.
- **PORT_R**
  - Strongest: everything is explicit in each test, and the runner's messages name the fault exactly. Both reason faults were caught.
  - Weakest: 191 lines for 20 cases. No parametrize means 20 near-copies, and no raises helper means 9 try/except blocks.
  - Helpers are duplicated across files, which the porter's NOTES admit.
  - The runner does not capture loguru's stderr: my minimum test printed `… DEBUG | test_min:test_min:7 - a`.
- **PORT_T**
  - Strongest: the best failure screen (intent message plus values), named case ids, and 0 ty/pyright diagnostics.
  - Weakest: the reason checks are inconsistent. A `None` reason passes the runner and both checkers. A `None` reason with a true condition also skipped silently (`20 passed · 2 skipped`). An empty reason aborts the run.
  - `-vv` shows neither test names nor skip reasons (`.....................s`). The reason appears only in the `--json` report, and `--json` needs a PATH argument.

**3. Criteria 8 and 9**

Criterion 8 (`REASONS.get("windows")`, so the reason is `None`):
- **ORIGINAL 4:** `ERROR at setup of test_file_deleted_before_write_without_delay` / `Error evaluating 'skipif': you need to specify reason=STRING when using booleans as conditions.`, exit 1, test did not run. ty and pyright also flagged L10. The line was enough, though it says "specify" when a reason was given.
- **PORT_R 5:** `tests/test_filesink_watch.py project error: TypeError: the reason of skip_if is a NoneType, not a str`, exit 4, test blocked. ty and pyright flagged L31. The line was enough: I fixed it with `REASONS["win"]`.
- **PORT_T 1:** printed nothing about it: `21 passed · 1 skipped`, exit 0. The test ran and passed (the JSON report says `"status": "passed"`). Neither checker flagged it, so there was nothing to fix from.

Criterion 9 (`os.environ.get("SKIP_REASON", "")`, so the reason is empty):
- **ORIGINAL 1:** `SKIPPED [1] tests/test_template_strings.py:12: Skipped`, exit 0. The test was skipped and no fault was named.
- **PORT_R 5:** `tests/test_template_strings.py project error: ValueError: the reason of skip_if is empty`, exit 4. Only that file was blocked; the other 21 cases passed. The line was enough.
- **PORT_T 4:** `test_template_string  missing-mark-reason   skip` / `strict violations found — aborting (exit 3)`, and no test ran. It names the test and the fault but no line, and the abort takes down 21 unrelated tests. The line was enough: I fixed it with `… or "Template Strings not supported"`.

**4. Overall ranking**

Weights: Clarity 15, Fidelity 15, Ease of use 15, Readability 10, Complexity for the tester 10, criterion 8 12.5, criterion 9 12.5, Implementation complexity 5, Minimum test 5. The original has no fidelity score, so its weights are renormalised over 85.

1. **PORT_R: 3.85**
2. **ORIGINAL: 3.68**
3. **PORT_T: 3.63**

The margins are thin. Without criteria 8 and 9, PORT_T would rank first (4.0), ahead of the original (3.98) and PORT_R (3.3).

**5. Minimum working test**

All three passed and are saved in `_review/<version>_mwt/tests/test_min.py`. Each body is `written = []` / `logger.add(written.append, format="{message}")` / `logger.debug("a")` / `assert written == ["a\n"]`.

| Version | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| ORIGINAL | 6 | 1 (`from loguru import logger`) | the `test_` prefix |
| PORT_R | 6 | 1 | the `test_` prefix, the expectation-last rule |
| PORT_T | 6 | 1 | the `test_` prefix, plus a mandatory assert message (`, "{message} writes a"`) |

Without that message, PORT_T aborts: `bare-assert line 8`, exit 3.

**7. Fidelity notes**

- **PORT_R:**
  - All 22 cases are kept with the same inputs and expected values.
  - `pytest.raises` became try/except plus `isinstance` or `str(error) ==`, which is equivalent.
  - The format file resets the logger before each test but not after; the original resets both.
  - The parametrize ids are lost: there is one named test per case.
- **PORT_T:**
  - Same inputs and expected values.
  - It adds an assert message to each assert and renames `format` to `fmt`.
  - It drops the unused `writer.clear`.
  - The autouse reset is kept. I checked with a probe that it reaches the other files: 0 handlers at test start.

**6. Rough edges (not scored)**

- PORT_T's NOTES cite `run-output.txt`, which is not in the folder.
- Both NOTES report a 2-test run ("1 passed, 1 skipped"), not the 22-case run.
- purba's `raised:` line names no test line, but it did give `raised in add() at …/_logger.py:934`.

I did not read the frameworks' source, which is outside my folder. Criterion 5 is judged from the APIs, the rules sheets and what the ports had to work around. All scratch work is in `<eval>/blind/rater2/_review/`.
