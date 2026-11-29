The pytest original is still the easiest version to write and change. The oxitest port (R) keeps every original check, and its failure screens are the clearest of the four. But R never names the test it skipped, and it never tells you how to run failures again. The two purba builds (S, T) run the same test files (diff is empty). Only two printed lines differ between them. Their hint for running failures again is the best of the four. But purba's rules forced weaker psutil checks, and an exception that is not raised shows up as a "project error" instead of a failure. T's labelled rerun line puts it just ahead of R. S comes last.

**1. Scores (5 = best; 5 = simplest for both complexity rows)**

| Criterion | pytest original | R oxitest | S purba (terse) | T purba (labelled) |
|---|---|---|---|---|
| 1 Readability | 4 | 3 | 4 | 4 |
| 2 Clarity | 4 | 5 | 3 | 3 |
| 3 Ease of use | 5 | 4 | 3 | 3 |
| 4 Complexity for the tester | 3 | 2 | 3 | 3 |
| 5 Complexity of the implementation | 2 | 2 | 3 | 3 |
| 6 Minimum working test | 5 | 4 | 5 | 5 |
| 7 Fidelity | reference | 5 | 3 | 3 |
| 8 Running the failures again | 3 | 2 | 4 | 5 |
| 9 A test file for one system | 4 | 3 | 4 | 4 |

**2. Per version**

**pytest original**
- Strongest: easiest to change. The new case is one tuple line, the new test is 4 lines, and nothing was refused. Failures show the real values: `assert 'Nope\n' == 'Nopf\n'` and `assert 22 == (22 + 1)`.
- Weakest: the type checkers are no help as shipped. ty reports 10 diagnostics and pyright 11 errors, all from conftest's writer, which stores data as attributes on a function. My additions added none.
- Hidden wiring: `writer` and the autouse `reset_logger` arrive by parameter name from conftest. The cpu_online assert sits inside an `if` (test_linux.py:34-36), so it checks nothing on a machine with one CPU.

**R (oxitest)**
- Strongest: clarity. Cases have names (`no_fields=FormatCase(...)`) and every assert has a message. A failure prints the case's values, a caret diff and the message: "format 'Nope' should render 'b' as 'Nopf\n'". ty and pyright are clean, and ty caught my `expect=` typo before the run.
- Weakest: the report. `-vv` and `--verbose=full` print only `......................s`, so the skipped test is never named.
- Workaround noise: a `TYPE_CHECKING`/`else` stand-in (test_add_option_format.py:15-23) and two ignore comments, one per checker, on one line (:137, `__fixtures__.py`:22).
- Confirmed NOTES claim: an exception raised in the fixture's teardown is swallowed. The run reports "22 passed · 1 skipped", exits 0 and adds "23 warnings".

**S (purba, terse build)**
- Strongest: plain functions with no framework imports. Each failure shows the assert, the expected value and the value read.
- Weakest: the psutil asserts become differences (`a - b == 0`). A failure then shows `expected 1 / reading 0` instead of 22 vs 23.
- A format that is not refused gives `project error: [second-path] line 133 reaches line 39 of raised, which did not run` (exit 4) instead of a failure.
- 22 near-identical functions (153 non-blank lines against the original's 67). pyright went from 29 to 31 errors after my two additions.

**T (purba, labelled build)**
- Same files and behaviour as S. Only two printed lines differ: `rerun the 2 failures: purba @.purba/failed.q` and `[tool.purba.platform] leaves out 1 file on linux`.
- The labelled rerun line is what decides criterion 8.

**3. Criteria 8 and 9, deciding evidence**

Criterion 8 (running the failures again):
- **pytest 3**: the output never mentions `--lf`; I found it at line 43 of `pytest --help`. After that, `pytest --lf` worked from the root and from `tests/` (1 failed, 1 passed after the fix).
- **R 2**: no hint. `oxitest --help` lists only subcommands; `--lf` appears only in `oxitest run --help`. The default failure header `no_fields - test_format` is not an id you can copy.
- **S 4**: a bare `purba @.purba/failed.q` follows the count, rewritten to `@../.purba/failed.q` when run from `tests/`. Copying it worked, but the line does not say what it is.
- **T 5**: `rerun the 2 failures: purba @.purba/failed.q`, then `rerun the 1 failure: …` after the fix. Nothing else to look up.

Criterion 9 (a test file for one system):
- **pytest 4**: prints `test_osx.py::TestMemoryPhysical::test_total SKIPPED (M...)`, which names the test but cuts the reason at 80 columns. The `MACSO` typo gives a NameError at test_osx.py:18, but the whole run stops ("Interrupted: 1 error during collection").
- **R 3**: prints only `s` and `1 skipped`, with no name and no reason. The `MACSO` typo errors only test_total, shows line 27, and the other 23 tests pass.
- **S 4**: prints `linux leaves out 1 file: [tool.purba.platform]`: a count and the cause, but not the file. The path typo gives `tests/sysinfo/test_oxs.py names no test; the nearest is tests/sysinfo/test_osx.py`, exit 3. But a glob typo or a `linx =` key passes without a word, and test_osx then raises CalledProcessError.
- **T 4**: same behaviour as S, with the line reworded.

**4. Ranking**

Weights: Readability 10%, Clarity 15%, Ease of use 15%, Tester complexity 10%, Implementation complexity 5%, Minimum test 5%, Fidelity 15%, Criterion 8 12.5%, Criterion 9 12.5%.

| Rank | Version | Weighted score |
|---|---|---|
| 1 | pytest original | 4.03 (3.85 if fidelity is left out and the rest re-weighted) |
| 2 | T | 3.58 |
| 3 | R | 3.53 |
| 4 | S | 3.45 |

**5. Minimum working test** (files in `<eval>/blind/rater3/_review/min/<version>/tests/test_min.py`)

| Version | Non-blank lines | Imports | What the tester must know |
|---|---|---|---|
| pytest | 6 | 1 (`from loguru import logger`) | the `test_` prefix and `assert` |
| R | 6 | 1 | the same, plus an assert message is required: without it, `bare-assert line 8` aborts the run (exit 3) |
| S / T | 6 | 1 | the same, plus the assert must come last and its expected value must be a literal (`["a\n"]` is accepted) |

**6. Bugs and rough edges (not scored)**
- **oxitest**:
  - In a terminal, the per-test lines (including "SKIP test_total MACOS only") are drawn, then erased.
  - R, S and T all rewrite the failure list after a run of one id. pytest kept both failures.
- **purba**:
  - It does not capture output: loguru's stderr line leaked into the minimum-test run.
  - `[second-path]` refused `next(x for x in f if …)` in my Linux test. I rewrote it with `readline()`.
  - A typo in the `macos` key is not checked on Linux.
  - `purba --help` is read as a query.
  - The version's pyproject in a project without test_osx.py aborts every run, and the message does not name `[tool.purba.platform]`.
- **NOTES**:
  - S/T say "`test_add_option_format.py` is unchanged". Against the original that is false: it was split into 22 functions.
  - R's "8 tests" is right: the loguru file has 8 functions and 20 items, so the brief's "9 tests" is off by one.
- **Environment**:
  - psutil 7.2.2 has no `memory_physical`, so the macOS test cannot pass anywhere.
  - pyright flags it in all four versions. ty flags it everywhere except R, because the code after `oxi.skip()` is unreachable on Linux.
- **pytest**: fixing a case by editing its expected value renames its id. `--lf` then quietly ran the whole suite.

I did not read the runner source: the venvs are outside my folder. Criterion 5 is judged from each API, the workarounds the ports needed, and one internal file that showed up in a traceback (`oxitest/_bridge/_loader.py`, which loads AST-rewritten modules). The macOS paths were not run on a real Mac, and I did not time the edits; ease of use counts edits and refusals instead.
