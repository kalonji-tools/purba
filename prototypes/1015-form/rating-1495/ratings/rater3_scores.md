Only PORT_K prints anything about a leaked process. For all three seeds it prints a `[process-left-alive]` line under the test that caused it, exits 1, and ends the process. Two of its three lines only say "a fork of the case's process", though: no port, no fixture, no fix. PORT_Q runs the same test files as K under a runner that has no process check. It stays silent on every seed, exits 0 and leaves each leak running. In seed 2, later cases passed against the first case's leaked server. ORIGINAL_pytest and PORT_M (oxitest) behave the same way. Seeds 1 and 2 print "25 passed", then the run hangs until the 120 s timeout. Seed 3 is silent with exit 0 and leaves the daemon behind.

**1. Scores (criterion 8)**

| version | 8. What the line tells |
|---|---|
| ORIGINAL_pytest | 2 |
| PORT_K | 4 |
| PORT_M | 2 |
| PORT_Q | 1 |

**How each seed was set up.** Every version had a counterpart of every seed, so no "nearest thing" substitute was needed.
- Seed 1: a fixture that starts `LocalWebServer._start_local` in a `multiprocessing.Process` on port 60233. It has no stop and no `atexit`.
  - pytest: a `@pytest.fixture`.
  - K and Q: a `use(second_server)` factory.
  - M: an `@oxi.fixture(lifetime="function")` with a spawn context, read as `fx.activesoup.second_server`.
  - In every version, `test_can_submit_form_without_explicit_method` takes it.
- Seed 2: `LocalWebServer.stop()` starts with `return`. That is the step behind pytest's finalizer, K and Q's `discard`, and M's `finally`.
- Seed 3: the given `subprocess.run(...)` line at the start of the same test, with an extra argv word `zqr3seed` so `pgrep` can find it.

Each run used `timeout 120`, ran in its own copy, and had `TMPDIR` set under `_review/`. Before every run, nothing listened on 60133 or 60233.

**2. Evidence per version**

ORIGINAL_pytest (2)
- Seed 1: `25 passed in 2.26s`, then nothing more. It did not end; the timeout ended it after 120 s (exit 124). Nothing names a test, a fixture or a port. A Ctrl-C probe (an extra run, `timeout -s INT 15`) prints a traceback ending at `multiprocessing/util.py, line 360, in _exit_function  p.join()`. That says a multiprocessing child was not ended, but not which one.
- Seed 2: `25 passed in 1.22s`, then it did not end (exit 124). The output is the same as seed 1, so a tester cannot tell the two seeds apart.
- Seed 3: `25 passed in 1.25s`, exit 0, ended in 1.5 s. Nothing was printed. The daemon (pid 1473831) stayed alive.
- What a tester has: for seeds 1 and 2, a hang that says "something did not end" and names nothing. For seed 3, nothing at all.

PORT_K (4)
- Seed 1: `⚠ [process-left-alive] the case left a process alive (pid 1483749: a fork of the case's process), which is ended`. It sits under `test_can_submit_form_without_explicit_method (tests/test_forms.py:188)`. The count line ends `· 1 project error`; exit 1; ended in 7.5 s; nothing left. It tells you which test, and that a process it forked was left. It does not say which of the test's two inputs, or the port. The tester has to work out that `second_server` is at fault.
- Seed 2: the same line, five times, once under each activesoup test (pids 1491715 to 1492436). `· 5 project errors`, exit 1, ended in 6.9 s, nothing left. The pattern points at what the five tests share, the stock. FORM.md:194 says the check runs "after the undo of each stock", which implies `discard` did not stop the server. The line itself names neither the stock nor `discard`.
- Seed 3: `⚠ [process-left-alive] the case left a process alive (pid 1497847: python -c import os, time if os.fork(): os._exit(0) os.setsid() time.sleep(600) zqr3seed), which is ended`. It appears under the right test; exit 1; ended in 6.4 s. The daemon was caught through the subreaper and ended. It tells which test and exactly which command.

PORT_M (2)
- Seed 1: `25 passed`, then it did not end (exit 124, 120 s). The only hint is Flask's own banner, ` * Running on http://127.0.0.1:60233`, printed before the summary. After the summary comes a stray line, `HTTPConnectionPool(host='localhost', port=60233)... Connection refused`, from the fixture's start-up wait.
- Seed 2: `25 passed`, then it did not end (exit 124). Ctrl-C (the same extra probe) gives the same `_exit_function  p.join()` traceback as pytest.
- Seed 3: `25 passed`, exit 0, ended in 1.6 s. Nothing was printed. The daemon (pid 1510273) stayed alive.
- What a tester has: the same as pytest, plus an incidental port banner in seed 1.

PORT_Q (1)
- Seed 1: `25 cases: 25 passed · 0 failed …`, exit 0, ended in 7.3 s. Afterwards `127.0.0.1:60233` was still listening (pid 1486710). Nothing was printed.
- Seed 2: exit 0, ended in 2.3 s (the baseline takes 6.4 s). Cases 2 to 5 lost their `1.1 s` time tag. Only one server was left on 60133 (pid 1494676), which fits later cases reaching case 1's leaked server. The tests passed against a server their own case did not start.
- Seed 3: exit 0, ended in 6.4 s. Nothing was printed. The daemon (pid 1499417) stayed alive.
- What a tester has: nothing, not even a hang. The only trace is a missing time tag and a faster run in seed 2.

**3. Strong and weak points**

ORIGINAL_pytest
- Strong: the hang in seeds 1 and 2 is hard to miss. Ctrl-C points at multiprocessing's exit join.
- Weak: no test, fixture or port is ever named. Seeds 1 and 2 print the same thing. Seed 3 is silent with exit 0.

PORT_K
- Strong: every seed gives a line under the right test, exit 1 and `· N project errors`. The runner ends the leak, so nothing outlives the run. Seed 3 names the exact command of an orphaned daemon in its own session.
- Weak: a multiprocessing child is only "a fork of the case's process", with no port, fixture or input named. No line says what to change. The line is marked `⚠`, which FORM.md:234 defines as "a report, which never changes the verdict". Yet the run exits 1, and the check line above it still shows `✓`.

PORT_M
- Strong: the Flask banner leaks the port in seed 1 (incidental, not oxitest's own output).
- Weak: oxitest has no process check; `oxitest run --help` offers only a per-test `--timeout`. Its output for the seeds is otherwise the same as pytest's: a nameless hang and a silent daemon. The stray "Connection refused" line after the summary can mislead.

PORT_Q
- Strong: none for this criterion.
- Weak: silent with exit 0 on all three seeds, and every leak outlives the run. In seed 2, later cases passed against a leaked server from another case, so "each case runs alone" (FORM.md:218) silently did not hold for them.

**4.** No sum, ranking or weighting is given.

**5. Bugs and rough edges (not scored)**
- PORT_K and PORT_Q have byte-identical `tests/` and `NOTES.md`. They differ only in FORM.md's "Files and processes" section and the runner's process code: `become_subreaper` and `end_what_the_case_left`. That code is at `PORT_K/run.py` lines 2748 to 2822 and 2840.
- In pytest and oxitest, a non-daemon `multiprocessing.Process` that nobody stops makes the run hang at exit in multiprocessing's `_exit_function`. `timeout` then killed the whole process group, so nothing was left after those runs.
- PORT_M prints `HTTPConnectionPool ... Connection refused` after the `25 passed` box. It is the fixture's first, refused health check, printed late.
- PORT_K's `⚠` marker and its exit 1 send mixed signals.
- Other reviewers share the fixed port 60133. I checked that the port was free before each run, and found no collision.

All leftovers from my runs were ended. The final check shows nothing on 60133 or 60233, no `zqr3seed` process, and no process with a cwd under `_review/`. Raw outputs are in `<eval>/blind/rater3/_review/out_*.txt`, plus `probe_*_ctrlc.txt`.

Not checked: whether K's suppression hides the line; type checkers on the seeded copies; and whether a later run of Q or pytest would fail while a leak is still alive. The task said to end each leak before the next run, so I did not test that.
