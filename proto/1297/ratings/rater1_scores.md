The original pytest file is still the easiest to read and to change. Port Q (oxitest) is the most faithful and the clearest port: its cases have names, every assert carries a message, and both type checkers pass on the loguru file. The cost is the most concepts to learn and a workaround for type hints. R, S and T have byte-identical tests; only one line of the rerun hint differs (I diffed `tests/` and `rules/`). They are the least faithful ports, but they are the only versions that kept running past the broken import and printed a rerun command you can copy. R's wording of that command is the most exact.

**1. Scores (5 = best; for both complexity rows, 5 = simplest)**

| Criterion | ORIG | Q | R | S | T |
|---|---|---|---|---|---|
| 1 Readability | 4 | 3 | 4 | 4 | 4 |
| 2 Clarity | 4 | 5 | 3 | 3 | 3 |
| 3 Ease of use | 5 | 4 | 3 | 3 | 3 |
| 4 Tester complexity | 3 | 2 | 4 | 4 | 4 |
| 5 Implementation complexity | 2 | 1 | 3 | 3 | 3 |
| 6 Minimum working test | 5 | 4 | 4 | 4 | 4 |
| 7 Fidelity | ref | 4 | 3 | 3 | 3 |
| 8 Running the failures again | 2 | 2 | 5 | 4 | 4 |

**2. Per version**

- **ORIGINAL**
  - Strongest: the shortest file (87 lines), and `test_format` is a 6-row table.
  - Ease of use: I added the "g" case in 1 line and a new test in 5 lines, and both passed on the first run. A misspelled fixture name gets a helpful error: "fixture 'writr' not found" plus the list of available fixtures.
  - Weakest: a collection error interrupts the whole run (0 tests ran, exit 2). The checkers report 11 pyright and 10 ty diagnostics, all from the untyped `writer` in `conftest.py`.
  - Clarity: parametrize ids such as `format2` and `test_format[e-<lambda>-e]` say little.
- **Q**
  - Strongest clarity: a case failure prints `no_fields - test_format`, the case's arguments, a left/right diff with a caret, and the intent message.
  - ty passes. pyright reports 2 errors, both in the psutil files.
  - The checkers catch a wrongly typed case: `Case(message=1)` gives `invalid-argument-type`.
  - Weakest: the TYPE_CHECKING stand-in (`tests/test_add_option_format.py:15-23`) and two-checker ignore comments (`:137`).
  - My new test without an assert message aborted the whole run: `bare-assert line 188 … aborting (exit 3)`.
  - A case field that does not match the parameter name is caught by neither checker. At runtime it fails inside oxitest (`_bridge/_runners.py:160`, `unexpected keyword argument 'message'`).
- **R**
  - Strongest: plain functions with no framework concepts.
  - Its rule errors are precise, for example `[computed-expected] line 20 computes expected` and `[assert-before-expectation] line 37`.
  - Its rerun line, `rerun 2 failed, 2 blocked: purba @.purba/failed.q`, matches the count line word for word.
  - Weakest: each case is a new 5-line function (`:154-186` are 5 near-identical tests), and a loop over cases is refused.
  - pyright grows from 29 to 31 errors when I add 2 tests.
  - `assert count - psutil.cpu_count() >= 0` prints only the difference: "expected >= 99, reading 0".
- **S**
  - Same as R, except the hint line is a bare `purba @.purba/failed.q` that does not say what it does.
- **T**
  - Same as R, except the hint reads `rerun the 4 failures` while the count line says "2 failed, 2 blocked". After the fix it reads "rerun the 1 failure".

**Fidelity, measured against the original**

- Q matches the original except for two things:
  - `sysctl` lost the LC_* environment and raises `CalledProcessError` instead of `RuntimeError`.
  - A teardown exception is looser. I made the fixture's teardown raise: the run printed "23 warnings" and exited 0.
- R, S and T differ in more places:
  - **cpu_online:** the `if "-"` guard is gone and `[1]` became `[-1]`, so it checks more.
  - **`/sys` skips:** they were dropped.
  - **`test_osx.py`:** it is "left out", not reported as skipped. No platform key means BSD would run both files.
  - **`sysctl`:** it lost its str fallback.
  - **Missing raise:** if loguru stops raising, I probed `format="ok"`. The test does not fail; it is reported as a project error: `[second-path] line 139 reaches line 39 of raised, which did not run`.

**Complexity of the implementation**

- oxitest needs `get_type_hints` on case classes at collection, an AST-rewriting loader (`_loader.py` shows in tracebacks), worker scheduling, and debug/query/inspect subcommands.
- purba has no fixtures, no parametrize and no options. It still needs a static check of assert shapes, one process per test, a line tracer for `[second-path]`, and a query parser.

**3. Criterion 8, one line per version**

- **ORIG 2:** the import error gave "Interrupted: 1 error during collection", and the two broken tests never ran. The output gives no rerun hint; `--lf` is in `--help`. After the fix, `--lf` ran all 23 tests ("3 known failures not in selected tests"). It behaves the same from `tests/`.
- **Q 2:** "collected 0 items … 1 collection error", exit 3, no hint. `--lf` is listed only under `oxitest run --help`. With no cache it ran all 23 tests; the next `--lf` ran 1. It behaves the same from `tests/`.
- **R 5:** it ran 20 tests and blocked 2. It printed `rerun 2 failed, 2 blocked: purba @.purba/failed.q`, and I pasted that line as printed. After the fix it ran exactly 4 cases (3 passed, 1 failed). The same line worked from `tests/`.
- **S 4:** same mechanics, but the output is the bare command `purba @.purba/failed.q`. It does not say that it reruns the failures.
- **T 4:** same mechanics, but it calls 2 blocked cases "failures".

**4. Overall ranking**

Weights: Clarity 20, Fidelity 20, Readability 15, Ease of use 15, Rerun 10, Tester complexity 10, Implementation complexity 5, Minimum test 5. The original has no fidelity score, so its total is renormalised over the other 80.

1. **ORIGINAL 3.75**
2. **Q 3.50** (tied with R; Q wins on fidelity)
3. **R 3.50**
4. **T 3.40**
5. **S 3.40** (T is ahead because its line names its purpose)

**5. Minimum working test** (saved as `_review/<V>/tests/test_min.py`, each passed)

| Version | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| ORIG | 5 | 1 (`logger`) | `test_` prefix, the `writer` fixture injected by name from `conftest.py` (6 lines without it) |
| Q | 6 | 1 | `test_` prefix, a list as sink, the mandatory assert message |
| R/S/T | 6 | 1 | `test` prefix, a list as sink, a literal expected value that comes last |

**6. Bugs and rough edges (not scored)**

- **All versions:** `psutil.memory_physical` does not exist in psutil 7.2.2. The original has this bug too.
- **Q, ty:** ty skips the macOS test body as unreachable after `oxi.skip`, so it misses the error above and pyright does not.
- **Q, `-vv`:** on a passing run it prints only dots.
- **R/S/T NOTES:** they say "`test_add_option_format.py` is unchanged", which is false against the original.
- **purba output:** it does not capture a passing test's stderr; loguru's default line printed.
- **purba `--help`:** exits 3 with "names no test".
- **purba rerun file:** once every failure is fixed, a further `@.purba/failed.q` exits 3 because the file is gone.
- **pytest cache:** `--lf` after a collection error leaves stale class ids in its cache.

I did not read the oxitest or purba source, because it is outside my folder, and I ran nothing on macOS. All scratch work, including the probes and the criterion 8 copies, is under `/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/77a08116-a511-4906-83cf-2a6fe6eace59/scratchpad/eval/blind/rater1/_review/`.
