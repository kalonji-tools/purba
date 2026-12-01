# Rater 3

The final report of rater 3, word for word. PORT_R is purba, PORT_T is oxitest; wording K is `PURBA_WORDS=2`, wording M is `PURBA_WORDS=1` ([`KEY.txt`](KEY.txt)).

RATER 3: FINAL REPORT

The original pytest version is still the best overall. PORT_T (oxitest) keeps every check, and its failures are the clearest on screen. The cost is more framework ceremony: dataclass cases, a TYPE_CHECKING stand-in, and assert messages that strict mode requires. PORT_R (purba) also keeps the checks, but its rules forced the file to grow from 87 to 256 lines (8 functions became 20, and the dateutil test became 4). They also make a natural new test fail. In a full run, purba gives the best tag messages of the three versions. But a misspelled tag drops silently out of `tag(smoke)`, which still exits 0. The two purba wordings, K and M, got the same scores.

**1. Scores (5 = best; both complexity rows: 5 = simplest)**

| Criterion | ORIGINAL (pytest) | PORT_R wording K | PORT_R wording M | PORT_T (oxitest) |
|---|---|---|---|---|
| 1 Readability | 4 | 3 | 3 | 4 |
| 2 Clarity | 4 | 3 | 3 | 5 |
| 3 Ease of use | 4 | 2 | 2 | 4 |
| 4 Complexity for the tester | 3 | 3 | 3 | 2 |
| 5 Complexity of the implementation | 3 | 3 | 3 | 2 |
| 6 Minimum working test | 5 | 4 | 4 | 4 |
| 7 Fidelity | reference | 4 | 4 | 5 |
| 8 Misspelled tag prefix | 5 | 3 | 3 | 3 |
| 9 Registered tag no test carries | 2 | 4 | 4 | 2 |

**2. Per version**

ORIGINAL (pytest)
- **Strongest:** it is compact (67 non-blank lines). I added the new case in 1 line and a new `pytest.raises` test in 4 lines, and both passed on the first run.
- **Strongest:** a wrong regex prints the regex and the actual message ("Expected regex: '^Invalid colour' / Actual message: 'Invalid format, …'").
- **Weakest:** `writer` comes from conftest with no visible source. The checkers cannot see into it: ty gives 9 diagnostics and pyright 11 errors, all in conftest.py or from the dateutil stub. The ids for the two lambda cases are `test_format[e-<lambda>-e]` and `[f-<lambda>-f DEBUG]`, which do not say what each case is for.

PORT_R (purba)
- **Strongest:** a failure is crisp ("expected 'g?\n' / reading 'g!\n'"). Its full-run tag messages are the best of the three (see criterion 8).
- **Weakest:** it repeats boilerplate everywhere: 20 calls each to `reset_logger()` and `make_writer()`, and 9 eight-line try/except blocks.
- **Weakest:** the test names `test_format_a` to `_f` carry no meaning.
- **Weakest:** a natural new test is refused. An assert inside `except` gives "[assert-before-expectation] … one test checks one state", which does not point to the try form. A bare `assert writer.read()` gives [not-one-comparison].
- **Weakest:** a helper cannot be imported from another test file (`ModuleNotFoundError: No module named 'test_add_option_format'`). pyright reports 30 errors.
- **Weakest:** a wrong regex prints only "expected is not None (NoneType) / reading None (NoneType)", so you never see the actual message.

PORT_T (oxitest)
- **Strongest:** the case names carry the intent (`close_without_open`, `function_constant`). Each assert's message states the why. A failure shows the case name, the parameters, a caret diff and that message. ty passes clean.
- **Strongest:** the new case was 1 line and the new test 4 lines. ty passed clean, and pyright reported nothing new.
- **Weakest:** it carries ceremony: a TYPE_CHECKING else-branch at lines 15–23 (a forced workaround for `get_type_hints`), two-checker ignore comments at line 137, and 4 dataclasses.
- **Weakest:** the strict-mode errors are terse ("dict-parametrize", "bare-assert line 20") and give no fix. They also contradict the TypeError, which says "case values must be dicts, frozen dataclass instances, or partial()". Neither type checker caught tuple cases.

**3. Criteria 8 and 9, one line each**

Criterion 8 (misspelled prefix: `pytset`, `pruba`, `oix`)
- **ORIGINAL 5:** both runs print "NameError: name 'pytset' is not defined" at line 6 and exit 2. The test did not run. The line was enough to fix it.
- **PORT_R K 3:** the full run printed "line 7 starts # pruba:; did you mean # purba: tag[smoke]?" and exited 4, and the other 23 tests ran. The line was enough. But `tag(smoke)` printed "3 cases: 3 passed" and exited 0: the test vanished with no cue.
- **PORT_R M 3:** the full run printed "line 7 starts # pruba:, and a tag reads # purba: tag[<word>]" and exited 4. The line was enough, though it gives the template, not the exact text. `tag(smoke)` again printed "3 cases: 3 passed" and exited 0.
- **PORT_T 3:** the full run printed "NameError: name 'oix' is not defined" at line 10 and exited 3, but 0 of 21 tests were collected. The line was enough. `-E 'mark(smoke)'` printed "collected 0 items … no tests ran" and exited 0, with no error shown.

Criterion 9 (`smoke` registered, no test carries it)
- **ORIGINAL 2:** silent. Full run: 21 passed, exit 0. File run: 20 passed, exit 0.
- **PORT_R K 4:** "pyproject.toml project error: no test carries the tag "smoke" of [tool.purba.tags]", exit 4. The file run was silent (20 passed, exit 0), as TAGS.md documents. Deleting the key using only that line worked.
- **PORT_R M 4:** "pyproject.toml project error: smoke under [tool.purba.tags] is a tag that no test carries", exit 4. It behaves the same as K.
- **PORT_T 2:** silent. Full run: 21 passed, exit 0. File run: 20 passed, exit 0. The `import oxitest as oxi` left unused also passed strict mode.

**4. Overall ranking**

Weights: Readability, Clarity, Ease of use and Fidelity 15% each; Complexity for the tester, criterion 8 and criterion 9 10% each; Complexity of the implementation and Minimum test 5% each. The original counts as 5 for fidelity.

| Rank | Version | Weighted score |
|---|---|---|
| 1 | ORIGINAL | 3.95 |
| 2 | PORT_T | 3.70 |
| 3 | PORT_R K | 3.15 |
| 3 | PORT_R M | 3.15 |

If fidelity is left out, the order stays the same: 3.76, 3.47 and 3.00.

On criterion 5, I did not read the framework code because it is not in my folder. I judged from what each API demands. oxitest needs AST-rewritten module loading (the `_loader.py` frame) and a worker scheduler. Its `run --help` has 137 lines, and it calls `get_type_hints` on case classes. purba needs static checks of where asserts sit, a run-time trace for [second-path] and "assert ran in the act", a fuzzy tag-comment parser and a query language. pytest needs fixture injection, autouse/yield fixtures, parametrize and marks.

**5. Minimum working test (each saved as `_review/min_*/tests/test_min.py`, all passed, ty and pyright clean)**

| Version | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| ORIGINAL | 5 | 1 | the `test_` prefix, the conftest fixture `writer` and its `.read()` |
| PORT_R | 6 | 1 | the `test` prefix; an expected value is a literal (`writer = []`, `logger.add(writer.append, …)`, `assert writer == ["a\n"]`) |
| PORT_T | 6 | 1 | the `test_` prefix; strict mode needs an assert message (`assert writer == ["a\n"], "writes a"`) |

When the PORT_R test ran alone, loguru's default stderr line leaked into purba's output, because purba does not capture output.

**7. Fidelity details**

PORT_R:
- **Checks less:** the reset after each test is gone. A test that forgets `reset_logger()` inherits state from the one before.
- **Checks differently:**
  - A wrong exception type now gives "failed" instead of an error.
  - A failed regex check no longer shows the actual message.
  - The dateutil test is now 4 tests that rebuild state. It keeps the same 11 asserts, but `tag(smoke)` now picks 4 cases, not 1.
- **Checks more:** `is True` instead of truthiness.

PORT_T:
- All checks are the same, and the reset before and after each test is kept.
- I probed `oxi.raises`: `match` searches the whole message, as pytest's does, a missing exception fails, and a wrong type gives an error, as in pytest.
- The only changes: `format` is renamed `fmt`, `_ = 1 / 0` replaces the bare expression, the Writer class drops `clear` (no test used it), and every assert has a message.

**6. Bugs and rough edges (not scored)**
- **purba:**
  - `tag(smoke)` with no tagged test exits 4, but QUERY.md promises exit 3 for a term that names nothing. This confirms the port's NOTES claim.
  - The ⚠ private-name warning is not shown for `loguru._logger` when a helper reads it.
  - purba writes a `.purba/` folder into the project.
- **oxitest:**
  - A collection error disappears from an `-E` run, which then exits 0 with "no tests ran".
  - `-vv` still prints only dots on a passing run.
  - A failure frame points first at oxitest's own `_raises.py:40/45`.
- **PORT_T's NOTES.md** says pyright is clean. Its own CHECKERS.txt, and my run, show 2 pyright errors in test_internals.py; these come from the dateutil stub and are the same in the original.
- **My own slip:** I once wrote a stray file at `/tmp/x_ignored_never`, outside the allowed folder. I deleted that exact path at once.

I did not probe oxitest's teardown-exception claim, and I did not read either framework's source.
