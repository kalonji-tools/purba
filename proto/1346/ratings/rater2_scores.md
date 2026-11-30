I ran every version, made each change inside `_review/`, and ran the type checkers on the results. The original pytest suite was the easiest to change. The oxitest port (R) is the most faithful port: all 22 items run with the same checks, and both type checkers are clean. The three purba builds (Q, S, T) have identical test files, rules and notes. Only the `[reaped]` wording differs, and that wording is the only thing that separates them. In all three purba builds, the two fork-hook tests are blocked and produce no outcome. The only fix their output leads to is to remove the wait, so the test no longer tests a hook that waits for any child.

**1. Scores (5 = best; for both complexity rows, 5 = simplest)**

| Criterion | ORIGINAL | Q | R | S | T |
|---|---|---|---|---|---|
| 1 Readability | 5 | 3 | 4 | 3 | 3 |
| 2 Clarity | 3 | 4 | 4 | 4 | 4 |
| 3 Ease of use | 5 | 3 | 4 | 3 | 3 |
| 4 Tester complexity | 4 | 3 | 2 | 3 | 3 |
| 5 Implementation complexity | 2 | 3 | 2 | 3 | 3 |
| 6 Minimum test | 5 | 5 | 4 | 5 | 5 |
| 7 Fidelity | ref | 3 | 5 | 3 | 3 |
| 8 Wait-any hook | 4 | 4 | 3 | 3 | 4 |

**2. Per version**

- **ORIGINAL (pytest)**
  - Strongest: it is short. The format file has 67 non-blank lines, and the new "g" case was one tuple line. My new test (`pytest.raises(ValueError, match="positive integer")`) passed first time, with no new ty diagnostics (still 9, all in conftest).
  - Weakest: what goes in is hidden. The autouse `reset_logger` and the `writer` attributes live in `conftest.py`. Item ids such as `test_invalid_format[format2]` and `test_format[e-<lambda>-e]` are opaque.
- **R (oxitest)**
  - Strongest: the cases are named and typed (`FormatCase`, ids like `function_constant`), and ty and pyright are clean before and after my additions. ty caught a bad case `fmt=3` at line 61.
  - Weak: strict mode aborted my new test with `bare-assert line 201` and no hint of the fix.
  - Weak: a runtime stand-in is needed for `FormatFunction`. I confirmed it: without it, collection fails in oxitest's `parametrize.py:606` → `get_type_hints`.
  - Weak: `-vv` prints only dots.
  - Weak: the required assert messages drift. After I seeded `== 7`, the failure still said "they add up to six".
- **Q (purba)**
  - Strongest: each test is linear and self-contained. A failure prints `expected 7 / reading 6`.
  - Weakest: each parametrize row became its own 5-line function (153 non-blank lines). pyright flags every new test (`:229:19 Cannot access attribute "read"`), 28 errors in all. Both fork-hook tests are blocked.
  - Its `[reaped]` text ("a wait other than purba's") is accurate but does not say where the wait is.
- **S (purba)**: same as Q, except the message says "a wait in the test" for `test_join`. That test's body has no wait; the wait is at module level. The message is wrong.
- **T (purba)**: same as Q, except the message says "a wait in the test or its module". It is accurate and it says where to look. None of the three says how to fix it.

**3. Criterion 8, one line per version**

- **ORIGINAL 4**: `test_sum PASSED`, `test_join PASSED`. The hook never fires, because pytest does not fork. `--lf` reran exactly the 2 seeded failures, but I found it in `--help`; the output does not mention it.
- **Q 4**: `[reaped] a wait other than purba's took the process … to read assert sum(counted) == 6 alone; leave purba's children unwaited`. It is accurate, and it printed `rerun 2 failed: purba @.purba/failed.q`, which I copied and which worked from the root and from `tests/`. It does not say where the wait is.
- **R 3**: it printed only `......` and `22 passed`, and only dots even with `-vv`. The seeded failures showed a clear left/right diff, but with the stale message "they add up to six". `--lf` worked; I found it only in `--help`.
- **S 3**: "a wait in the test took the process" for `tests/test_fork_hook_module.py::test_join`. It points to the wrong place.
- **T 4**: "a wait in the test or its module". It is accurate and says where to look, and it has the same copy-paste rerun line as Q.

What I changed in Q, S and T: in both files, `after_in_parent=lambda: os.waitpid(-1, 0)` became `after_in_parent=lambda: None`. After that, 25 of 25 passed. That is the only route that "leave purba's children unwaited" leads to, and it removes the property the test was about. ORIGINAL and R needed no change.

Seeded failures (`"[DEBUG] Ending\n"` in `test_progressive_format`, `== 7` in `test_sum`): every version ran and failed both, and every rerun ran exactly those 2.
- pytest: `pytest -v --lf`
- oxitest: `oxitest --lf`
- purba: `purba @.purba/failed.q`

A probe of my own: if the wait-any hook stays in place, the seeded `== 7` is reported as "blocked" and the failure is hidden.

**4. Ranking and weighting**

Weights: fidelity 20%; clarity, ease of use, readability and criterion 8 at 15% each; tester complexity 10%; minimum test 5%; implementation complexity 5%. The original has no fidelity score, so I spread its 20% over the other criteria in proportion.

| Rank | Version | Weighted score |
|---|---|---|
| 1 | ORIGINAL | 4.13 |
| 2 | R | 3.75 |
| 3 | T | 3.40 |
| 4 | Q | 3.40 |
| 5 | S | 3.25 |

T ranks above Q only on criterion 8's wording.

**5. Minimum working test**

| | ORIGINAL | Q / S / T | R |
|---|---|---|---|
| Non-blank lines | 6 | 6 | 6 |
| Imports | 1 (`loguru.logger`) | 1 | 1 |
| Framework names to know | none (`test_` prefix only) | none (needs `[tool.purba]` in `pyproject.toml`) | the strict rule that an assert needs a message |

- The file for ORIGINAL and purba is `test_add` with `out = []`, `logger.add(out.append, format="{message}")`, `logger.debug("a")` and `assert out == ["a\n"]`. All four versions passed it.
- In R, the same file was aborted (`bare-assert line 8`). It passed once I added a message.
- Files: `<eval>/blind/rater2/_review/min/test_min_plain.py` and `<eval>/blind/rater2/_review/min/test_min_R.py`.

**Fidelity detail (criterion 7)**

- **Q, S, T**:
  - All 20 loguru cases are kept with the same values.
  - `raised()` + `isinstance` is equal to `pytest.raises`, and `re.search(...) is not None` is equal to `match=`.
  - The teardown reset was dropped; each test runs in its own process.
  - The 2 fork-hook items produce no outcome (blocked, exit 4).
- **R**:
  - Same checks; the cases have names instead of tuples.
  - `format` was renamed `fmt`, and `1 / 0` became `_ = 1 / 0`.
  - Every assert gained a message.
  - The porter says a failed teardown is only a printed notice. I did not check this.

**6. Bugs and rough edges (not scored)**

- **NOTES.md is wrong in Q and T.** All three purba NOTES.md files are the same, and they quote purba as saying "a wait in the test took the process…". Only S prints that; Q and T print other text.
- **The `[reaped]` check has gaps.** I confirmed both of the porter's claims:
  - `os.waitpid(-1, os.WNOHANG)` passes.
  - With a single expectation, the original hook stays in and the test runs. The seeded failure showed.
- **A narrow run loses the rerun list.** A purba run of one test (`purba 'name(sum)'`) rewrote `.purba/failed.q`, so the other failure dropped out of it. RERUN.md documents this.
- **purba does not capture output.** loguru's default stderr line appeared in the purba run output.
- **`purba --help` is read as a query** and exits 3. RERUN.md documents this too.
- **A collection error in oxitest shows its internals.** The traceback shows oxitest's own bridge frames, starting at `_loader.py:277`.

I did not read the purba or oxitest source; it is not in the folder, so I judged criterion 5 from what each API demands and from the tracebacks. My copies, probes and `.purba` caches are all under `_review/`.
