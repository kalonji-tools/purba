Rater 1 report. I ran all five versions in copies under `_review/`.

Q, S and T are the same purba port. A `diff -r` shows that they differ in one thing only: the wording of the `[reaped]` line. Q says "a wait other than purba's", S says "a wait in the test or its module", and T says "a wait in the test". T's wording is wrong for `test_fork_hook_module.py`, whose wait is at module level, at line 3. R is an oxitest port. It ran the fork-hook files unchanged, and so did pytest.

The original ranks first. Among the ports, S is first because its fork-hook message is the only one that names the right place. T is last because its message names the wrong place.

**1. Scores (5 = best; for both complexity rows, 5 = simplest)**

| | Read | Clarity | Ease | Tester cx | Impl cx | MinTest | Fidelity | Fork hook |
|---|---|---|---|---|---|---|---|---|
| ORIGINAL | 4 | 4 | 5 | 3 | 2 | 5 | ref | 4 |
| Q (purba) | 4 | 4 | 3 | 3 | 3 | 5 | 4 | 4 |
| R (oxitest) | 3 | 4 | 4 | 2 | 2 | 4 | 5 | 4 |
| S (purba) | 4 | 4 | 3 | 3 | 3 | 5 | 4 | 5 |
| T (purba) | 4 | 3 | 3 | 3 | 3 | 5 | 4 | 3 |

**2. Per version**

- **ORIGINAL (pytest)**
  - Strongest: it is compact, 87 lines plus a 30-line conftest. Adding case "g" took one line.
  - When I gave a row only two values, pytest printed a clear collection error: "number of names (3) must be equal to the number of values (2)".
  - Weakest: `writer` and the autouse reset are injected by name from `conftest.py`. Neither checker accepts the function-attribute writer: ty gives 9 diagnostics and pyright 9 errors, all in conftest.

- **Q (purba)**
  - Strongest: each test is flat and ends in a literal expectation. A failure prints `expected 'DEBUG c INFO\n' / reading 'DEBUG c DEBUG\n'`, and the run prints a rerun line you can paste: `purba @.purba/failed.q`.
  - Weakest: each parametrize row is a 6-line copied function. The five markup tests (lines 154–186) are almost the same.
  - The port kept the untyped writer, so pyright reports 26 errors. Each new test adds one more: 26 became 30 after my 3 tests.

- **R (oxitest)**
  - Strongest: cases have names and types (`FormatCase`, `level_twice=`), so ty caught a misspelled field statically: `unknown-argument: expect`. ty and pyright both report no errors.
  - The failure output shows the parameters, a diff with a caret, and the assert message.
  - Weakest: there is boilerplate. Examples are the `TYPE_CHECKING`/`else` stand-in for `FormatFunction` (lines 15–23) and per-checker ignore comments (line 137).
  - Strict mode aborted the whole run with only `bare-assert line 78`, which gives no fix hint, and exit 3.
  - A mandatory message goes stale: after my seed, the failure printed `== 7` next to "they add up to six".

- **S (purba)**
  - Strongest and weakest points are the same as Q's.
  - One addition: its `[reaped]` line names "the test or its module", which is correct for both files.

- **T (purba)**
  - Strongest and weakest points are the same as Q's.
  - One addition: its `[reaped]` line says "a wait in the test" for `test_join`, whose body contains no wait. It sends the reader to the wrong place.

**3. Criterion 8, one line each**

- **ORIGINAL 4:** both files printed `PASSED`, and no change was needed. After the seed, `pytest --lf` printed "run-last-failure: rerun previous 2 failures" and both failures ran. The full run printed no hint about `--lf`.
- **Q 4:** "[reaped] a wait other than purba's took the process … leave purba's children unwaited". It says what happened and what to do, but not where.
  - I changed both hooks to `os.register_at_fork(after_in_parent=lambda: None)` and got 22 passed.
  - With the seeds, the run gave 2 failed. `purba @.purba/failed.q`, copied from the output, ran exactly those 2.
- **R 4:** both files printed `.`. They also passed with `-n 2` and `-n 4`, and no change was needed.
  - Both seeds failed with good diffs, and `--lf` (found in `run --help`) ran exactly those 2.
  - The run output gives no rerun hint.
- **S 5:** "[reaped] a wait in the test or its module…" is the only message that is correct for both files. The fix and the rerun were the same as in Q.
- **T 3:** "a wait in the test" is false for `test_fork_hook_module.py`, where the wait is at module level. The fix and the rerun were the same as in Q.

**4. Ranking**

Weights out of 100:

| Criterion | Weight |
|---|---|
| Fork hook | 20 |
| Clarity | 15 |
| Ease | 15 |
| Tester complexity | 15 |
| Fidelity (original counted as 5) | 15 |
| Readability | 10 |
| Implementation complexity | 5 |
| Minimum test | 5 |

| Rank | Version | Weighted score |
|---|---|---|
| 1 | ORIGINAL | 4.10 |
| 2 | S | 3.90 |
| 3 | Q | 3.70 |
| 4 | R | 3.65 |
| 5 | T | 3.35 |

Notes on the scores:

- **Fidelity:**
  - R keeps every check and the teardown reset.
  - Q, S and T keep every value and check. They split `pytest.raises` into `raised()` plus `isinstance`, and `match=` into `re.search(...) is not None`. They drop the teardown reset, but each test runs in a forked process.
  - Q, S and T as delivered block both fork tests, so those tests produce no outcome. The only fix that passes changes what the hook does: it removes the wait.
- **Tester complexity:**
  - pytest needs fixtures, conftest, autouse and parametrize.
  - oxitest needs those, plus `__fixtures__.py`, lifetimes, frozen-dataclass case classes, the `get_type_hints` stub trap, and strict rules.
  - purba has no fixtures and no parametrize. It has 11 rule tags; for example, `assert ready` is refused and you must write `assert ready is True`.
- **Implementation complexity:**
  - purba takes no options, and its whole surface fits in 125 lines of rules. Under that it needs AST classification of asserts, a fork per expectation, line tracing for `[second-path]`, and detection of a reaped child.
  - oxitest has 6 subcommands and about 30 run options. It also has an AST-rewriting loader and `get_type_hints` on case classes.

**5. Minimum working test**

| | Non-blank lines | Imports | Names the tester must know | Result |
|---|---|---|---|---|
| pytest | 6 | 1 (loguru) | `test_` prefix | passed |
| purba Q/S/T | 6 | 1 | `test_` prefix; expectation last; literal expected | passed |
| oxitest R | 6 | 1 | `test_` prefix; assert message mandatory | passed; without the message the run aborts with exit 3 |

The test in each version is `out=[]; logger.add(out.append, format="{message}"); logger.debug("a"); assert out == ["a\n"]`.

**6. Bugs and rough edges (not scored)**

- **purba does not capture stderr:** loguru's default handler printed `2026-11-30 21:44:20 | DEBUG | test_min… - a` among the result lines.
- **A non-blocking wait slips past `[reaped]`:** `os.waitpid(-1, os.WNOHANG)` passed 5 out of 5 runs. This confirms the porter's claim.
- **A kept hook hides a failure:** with the waiting hook still in place, a seeded failing assert was reported as a blocked project error, not a failure, and the exit code was 4, not 1.
- **The Q/S/T NOTES.md files are identical:** item 1 quotes T's wording ("a wait in the test"), so it is false for Q's and S's own output.
- **`purba --help` is read as a query:** it prints "--help names no test; the nearest is tests" and exits 3.
- **An oxitest error printed the developer's machine path:** a collection error included `<home>/oxitest/python/oxitest/_bridge/_loader.py`.
- **The oxitest header for a parametrize case lacks the file:** it reads "level_twice - test_format" with no file id.

All my edited copies are in `<eval>/blind/rater1/_review/`:

- `c3_*`: criterion 3
- `min_*`: criterion 6
- `PORT_*` and `ORIGINAL_pytest`: criterion 8
- `probe_*` and `typo/`: probes

I did not check these:

- I did not test R's claim that an exception in teardown is only printed as a notice.
- I did not test whether the hook left registered under pytest or oxitest would deadlock a later test that forks.
- The weights are my own choice.
