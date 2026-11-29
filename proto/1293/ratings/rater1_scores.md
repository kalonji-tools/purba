I ran all four versions and did every task in copies under `_review/`. PORT_R and PORT_T contain the same files and use the same runner (purba). Their only differences are two printed lines: the platform line and the rerun line. So R and T get the same scores everywhere except criteria 8 and 9. PORT_S uses oxitest. The original ranks first, and the three ports are close behind it. S's tests read most clearly and stay closest to the originals, but its output hides skips and never tells you how to rerun failures. The purba ports print the best rerun command, but their assert rules forced the porter to rewrite several checks.

**1. Scores (5 = best; for both complexity rows, 5 = simplest)**

| | Read | Clarity | Ease | Cx tester | Cx impl | Min test | Fidelity | Rerun | Platform |
|---|---|---|---|---|---|---|---|---|---|
| ORIGINAL | 4 | 4 | 5 | 4 | 2 | 5 | (ref) | 3 | 4 |
| PORT_R | 4 | 3 | 3 | 3 | 3 | 5 | 3 | 4 | 3 |
| PORT_S | 3 | 5 | 4 | 2 | 2 | 4 | 4 | 2 | 2 |
| PORT_T | 4 | 3 | 3 | 3 | 3 | 5 | 3 | 5 | 4 |

**2. Each version**

- **ORIGINAL (pytest)**
  - Strongest: the loguru file is 67 non-blank lines, and its parametrize table (lines 6-16) shows every case at once. Adding the "g" case took one line and passed first time.
  - Weakest: `writer` and the autouse reset come from `conftest.py`, and nothing in the test file shows where they come from. The type checkers report 10 problems (ty) and 11 errors (pyright), all in conftest and test_osx; my new test added none, because the untyped fixture is never checked.
  - The failure output never mentions `--lf`.

- **PORT_R (purba, first build)**
  - Strongest: every test is a plain function with no framework names. A failure prints the assert line, then `expected 'Message: X\n'` and `reading 'Message: a\n'`. Rule errors name the rule and the line, for example `[computed-expected] line 30 computes expected`.
  - Weakest: the rules forced odd rewrites. `assert psutil.cpu_count() - value == 0` loses both counts on failure (my probe printed only `expected 1 / reading 0`).
  - When the exception is not raised, the result is a project error, not a failure: `[second-path] line 156 reaches line 39 of raised, which did not run` (exit 4). It never says the error was not raised.
  - Pyright reports 29 errors, and each new test adds one false positive (`Cannot access attribute "read" for class "FunctionType"`).

- **PORT_S (oxitest)**
  - Strongest: named cases, typed dataclass fields and assert messages state intent, for example "a format function that omits {exception} must not get the traceback appended". A failure shows the parameters, a left/right diff and the message. ty is clean, and ty caught my case-field typo (`unknown-argument`).
  - Weakest: the authoring cost. There is a `TYPE_CHECKING`/`else` stand-in block (lines 15-23), and ignore comments for two checkers on one line (`__fixtures__.py:22` is 164 characters).
  - Strict-abort stops the whole run over one bare assert: `bare-assert line 196 … aborting (exit 3)`.
  - A skip prints only `s`, even with `-vv`.

- **PORT_T (purba, second build)**
  - Same files as R, so the same strengths and weaknesses. Its output is better: `rerun the 2 failures: purba @.purba/failed.q`, and `[tool.purba.platform] leaves out 1 file on linux`.

**Ease of use (criterion 3)**

- **Adding the "g" case:**
  - ORIGINAL: one line.
  - S: one line (`exclamation=FormatCase(…)`).
  - R and T: a new 6-line function that needs its own name.
- **Adding my test (`test_remove_stops_writing`):**
  - It passed first time in the original, R and T.
  - In S it aborted until I added an assert message.
- **My Linux-only test in R and T took three tries:**
  1. `computed-expected`: the expected value was not a literal.
  2. `[second-path] … <genexpr>, which went one way only`: a generator filter was refused.
  3. A branch-free `dict(...)` parse, which passed.

**Fidelity (criterion 7)**

- **R and T:**
  - Same loguru inputs and expected values. The reset runs only before each test, which is safe because each test runs in its own process.
  - pytest.raises became a helper plus `isinstance`. When nothing is raised, the case becomes "blocked", not "failed".
  - cpu_online checks more: the `if "-"` is gone and `[1]` became `[-1]`.
  - The `/sys` path skips are dropped, so a missing path raises an error.
  - `==` and `<=` became differences, so a failure shows only the difference.
  - `sysctl` lost its fallback to a string, and `check=True` loses stderr.
- **S:**
  - The loguru tests are faithful, including the reset before and after each test and the parametrize grouping. By S's own notes, an error in the reset after a test is only a printed notice.
  - test_linux keeps the original logic, including the `/sys` path skips.
  - test_osx drops the locale environment and `shlex`, and strips every trailing newline instead of one.
  - The notes say nothing about the sysinfo port.

**3. Criteria 8 and 9, one line each**

Criterion 8 (rerunning the failures):
- ORIGINAL 3: `--lf` works from the root and from `tests/`, but the output never mentions it. After I fixed the parametrized case, its id changed, and `--lf` silently dropped it ("rerun previous 1 failure"), so the fix was never confirmed.
- R 4: it prints the exact command, `purba @.purba/failed.q`, and from `tests/` it prints `@../.purba/failed.q`. Copying works, but the line is a bare command with no words.
- S 2: `--lf` works from both places, but nothing in the output hints at it, and `oxitest --help` (the help RUN.md names) does not list it. Only `oxitest run --help` does.
- T 5: `rerun the 2 failures: purba @.purba/failed.q` became `rerun the 1 failure: …` after the fix, with the path adjusted from `tests/`.

Criterion 9 (the macOS test, a Linux-only file, a broken guard):
- ORIGINAL 4: `-v` names `test_osx.py::TestMemoryPhysical::test_total SKIPPED (M...)`; the reason is cut off at 80 columns. The typo gave `NameError: name 'MACSO' is not defined` at `test_osx.py:18`.
- R 3: `linux leaves out 1 file: [tool.purba.platform]` names no file, and the colon reads as if the table were the file. The path typo gave `test_oxs.py names no test; the nearest is tests/sysinfo/test_osx.py` (exit 3).
- T 4: same handling as R, but `[tool.purba.platform] leaves out 1 file on linux` is not ambiguous.
- S 2: it prints only `s` and `1 skipped`. The typo gave a clear NameError at `test_osx.py:27`, but the guard has to be an `if` inside each test.

**4. Ranking**

Weights: Fidelity 20, Clarity 15, Ease 15, Readability 10, Complexity for the tester 10, Rerun 10, Platform 10, Complexity of the implementation 5, Minimum test 5. The original gets 5 for fidelity because it is the reference.

1. ORIGINAL 4.20
2. T 3.50
3. S 3.35
4. R 3.30

**5. Minimum working test** (files in `_review/min/*/tests/test_min.py`)

| Version | Non-blank lines | Imports | Names to know | Notes |
|---|---|---|---|---|
| ORIGINAL | 5 | 1 | `test_` prefix, the `writer` fixture injected by parameter name, `.read()`, `logger` | |
| R and T | 6 | 1 | `test_` prefix, `logger` (the sink is `written.append`) | Rules: literal expected value, assert last |
| S | 6 | 1 | `test_` prefix, `logger` | The assert message is required; my first try aborted with exit 3 |

**6. Bugs and rough edges (not scored)**

- **oxitest:**
  - Registering `skipif` as the collection hint suggests makes `@oxi.mark.skipif(True, …)` silently run the test. My probe printed "1 failed · 1 skipped", and both tests should have been skipped.
  - The header of a parametrized-case failure (`message_field - test_format`) is not a node id you can rerun.
  - When nothing is raised, the location in the failure points at `oxitest/_bridge/_raises.py:40`, not the test.
- **purba:**
  - On Linux, the `macos` key is never checked. A typo there (`test_linux_extar.py`) gives exit 0, so a Linux-only guard cannot be verified from Linux.
  - Neither a key that does not parse (`column 32: expected )`) nor a path typo error names the pyproject key.
  - T counts blocked cases as failures ("rerun the 5 failures" for 1 failed and 4 blocked).
  - The printed rerun command says bare `purba`, which is not on PATH here.
  - loguru's stderr shows up in the output.
- **Port notes:**
  - R and T say "test_add_option_format.py is unchanged", which is false.
  - Their item 2 quotes TESTS.md wording that the current TESTS.md does not contain.
  - S claims "ty and pyright are clean", but pyright reports 2 errors in the sysinfo files.
- **Brief:** the loguru file has 8 test functions, not 9.
- **All versions:** psutil 7.2.2 has no `memory_physical`, so test_osx would fail on a real Mac in every version.

I did not run anything on macOS, so no version's guard on its macOS key or its macOS path was exercised. I took S's claim about the reset error after a test (looser than pytest) from its notes without probing it.
