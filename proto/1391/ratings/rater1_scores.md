# Rater 1

The report of rater 1, as it returned it. `PORT_R` is oxitest, and `PORT_T` is purba ([`KEY.txt`](KEY.txt)).

All three versions were run, edited and type-checked. Copies and probes are in `<eval>/blind/rater1/_review/`.

All three baselines reproduce their OUTPUT.txt: 21 passed and 1 skipped, exit 0. PORT_R is the oxitest port: it has the best type hygiene and is most faithful to the original, but it silently accepts a `None` skip reason. PORT_T is the purba port: it diagnoses bad skip reasons best, but it turns the parametrized tests into 16 near-copies, and the type checkers report noise on every `writer.read()`. The original is the most compact, but it silently accepts an empty skip reason.

**1. Scores** (5 = best; for both complexity rows, 5 = simplest)

| Criterion | ORIGINAL | PORT_R | PORT_T |
|---|---|---|---|
| 1 Readability | 4 | 4 | 3 |
| 2 Clarity | 4 | 5 | 4 |
| 3 Ease of use | 4 | 4 | 3 |
| 4 Complexity for the tester | 3 | 2 | 4 |
| 5 Complexity of the implementation | 2 | 2 | 3 |
| 6 Minimum working test | 5 | 4 | 5 |
| 7 Fidelity | n/a | 5 | 4 |
| 8 Reason that is not a str | 4 | 1 | 5 |
| 9 Empty reason | 1 | 4 | 5 |

Evidence:
- **Readability:** non-blank lines in test_add_option_format.py are 67 (ORIGINAL), 142 (PORT_R) and 191 (PORT_T).
  - ORIGINAL: `writer` arrives from conftest by its name alone, which a newcomer cannot see.
  - PORT_R: named cases. The `TYPE_CHECKING`/`else: FormatFunction = Callable[..., str]` shim at L48-56 is noise, and so are the long `# pyright: ignore… # ty: ignore…` lines (__fixtures__.py:22, test_add_option_format.py:170).
  - PORT_T: `reset_logger()` is called 20 times and `error = None` / try / except is repeated 8 times.
- **Clarity:**
  - PORT_R names each case (`level_twice`) and each assert carries an intent message. Its failure box shows the left value, the right value, a caret and the message.
  - PORT_T prints `expected 'INFO:z\n'` / `reading 'INFO:y\n'`, but has no messages. `assert isinstance(error, TypeError)` hides the "nothing raised" case.
  - ORIGINAL gives ids like `format2` and `e-<lambda>-e`.
- **Ease of use:**
  - Adding the "g" case: 1 line in ORIGINAL and PORT_R; a new 7-line function in PORT_T.
  - Adding a new test (level filter): ORIGINAL passed first time. PORT_R aborted the whole run with `test_level_filters_below bare-assert line 195`, exit 3; that line was enough to fix it. PORT_T passed first time.
  - Type checkers: PORT_R stays clean, and ty caught a misspelled case keyword (`unknown-argument: expect`). ORIGINAL keeps its 9 old conftest errors; a tuple with 2 of 3 values was caught only at collection, by pytest's clear "number of names (3) must be equal to the number of values (2)". PORT_T: pyright went from 39 to 41 errors (each new `writer.read()` is flagged), so real errors are buried.
  - Runner help: purba's fixture-parameter error was precise: "the parameter writer has no default, and purba cannot see which fixture builds it".
- **Complexity for the tester:**
  - ORIGINAL: fixtures by name, conftest, autouse, tuple parametrize, `raises(match=)`.
  - PORT_R: everything above, plus `__fixtures__.py`, injection by type (`tmp: TempDir`), lifetimes, frozen-dataclass cases, the strict rules, and the `Iterator` vs `Yields` and get_type_hints workarounds.
  - PORT_T: no fixtures and no parametrize; about 8 rules on the expectation (asserts last, literal expected value, one path).
- **Complexity of the implementation:**
  - ORIGINAL: pytest needs fixture injection, mark evaluation and assertion rewriting.
  - PORT_R: oxitest needs injection by type, `get_type_hints` at collection (which forced the shim), AST-rewritten exec (visible in a traceback), a worker scheduler, a TUI and a debugger.
  - PORT_T: purba needs static analysis of the test body and a query language, but no injection or parametrization.

**2. Per version**

ORIGINAL
- Strongest: most compact and familiar. One table line per case (L8-15), and failures show a rich diff.
- Weakest: the type checkers fail on the fixtures (9 diagnostics in conftest), and an empty skip reason passes silently, shown as "Skipped".

PORT_R
- Strongest: most faithful (5/5). ty and pyright are both clean. The intent messages show up in failures.
- Weakest: a `None` skip reason is silently accepted, and the test runs. `-vv` prints `.....s` with no names and no skip reason. One bare assert aborts the entire suite.

PORT_T
- Strongest: the skip-reason checks name the exact fault and block only that file. Each test is linear, with no hidden injection.
- Weakest: the lack of parametrize gives 16 near-duplicate functions (191 lines), and adding a case costs 7 lines. The function-attribute `make_writer` gives 41 pyright errors.

**3. Criteria 8 and 9**

Criterion 8 (`reason=REASONS.get("windows")`, so the reason is `None`):
- ORIGINAL, 4: the test did not run (1 error at setup), exit 1. pytest printed "Error evaluating 'skipif': you need to specify reason=STRING when using booleans as conditions." That line was enough to fix it, though it is slightly misleading because a reason was passed. ty and pyright also flagged `str | None`.
- PORT_R, 1: nothing was printed, exit 0, and the test ran and passed (CTRF JSON says `"status":"passed"`). ty and pyright passed too. No line exists to fix from.
- PORT_T, 5: purba printed `tests/test_filesink_watch.py project error: TypeError: the reason of skip_if is a NoneType, not a str` and blocked that file, exit 4. That line was enough. pyright also flagged L31.

Criterion 9 (`os.environ.get("SKIP_REASON", "")`, so the reason is empty):
- ORIGINAL, 1: exit 0, the test was skipped, and pytest printed `SKIPPED [1] tests/test_template_strings.py:12: Skipped`. It named no fault.
- PORT_R, 4: oxitest printed `test_template_string missing-mark-reason skip`, then "strict violations found — aborting (exit 3)". It ran nothing at all. The line was enough to fix it.
- PORT_T, 5: purba printed `project error: ValueError: the reason of skip_if is empty` and blocked only that file. The other 21 passed, exit 4. The line was enough.

**4. Overall ranking**

Weights: clarity 2, ease of use 2, fidelity 2 (ports only), readability 1, tester complexity 1, criterion 8 1, criterion 9 1, implementation complexity 0.5, minimum test 0.5.

Without fidelity (sum 9):
- PORT_T: 3.89
- PORT_R: 3.56
- ORIGINAL: 3.50

With fidelity (sum 11):
- PORT_T: 3.91
- PORT_R: 3.82

Ranking: PORT_T, then PORT_R, then ORIGINAL. The ranking is fragile: with criteria 8 and 9 weighted 0, it becomes PORT_R 3.86, ORIGINAL 3.64, PORT_T 3.57. PORT_T leads only because of the two skip-reason criteria.

**5. Minimum working tests**

Each test is in `_review/min/{pytest,oxitest,purba}/tests/test_min.py` and passed. It uses `written.append` as the sink and `assert written == ["a\n"]`.

| | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| pytest | 6 | 1 (loguru) | the `test_` prefix |
| oxitest | 6 | 1 | the `test_` prefix, plus a mandatory assert message under strict mode (annotations are not required, verified) |
| purba | 6 | 1 | the `test_` prefix, plus the assert must be last and compare against a literal |

purba also echoed loguru's default stderr line, because it does not capture output.

**6. Bugs and rough edges (not scored)**
- **oxitest `--json` took my test file as its path:** `--json` exists only under `oxitest run`, and it takes the next word as its PATH. `run --json tests/test_filesink_watch.py` overwrote that test file with JSON. My mistake; the file was restored. Afterwards oxitest silently collected "21 items from 9 functions" and gave no warning about a `test_*.py` file that held no test.
- **Both NOTES files are out of date:** they describe only the two cut-down files ("1 passed · 1 skipped" / "2 cases"), and PORT_R's notes cite a missing `run-output.txt`.
- **PORT_R NOTES claims 1 and 2 hold:** an empty reason is flagged, and a `when=False` skip with a bad reason is not. Criteria 8 and 9 above confirm this.
- **PORT_T resets the logger only before each test** in test_add_option_format.py, not before and after as the original does. No test is affected: each test resets at the start.
- **PORT_R's autouse reset reaches the other files:** checked with a probe on the handler id, and the probe failed when autouse was off.

Not checked: Windows and Python 3.14 behaviour, the case where a skip condition is true and its reason is bad, and the framework source code, which is not in the folder.
