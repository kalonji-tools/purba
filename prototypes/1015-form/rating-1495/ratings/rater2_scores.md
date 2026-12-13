I seeded each leak in a copy of each version, in `_review/<VERSION>_s1|s2|s3`, and ran every command under `timeout 120`. All outputs are in `_review/out/<tag>/` (output.txt, meta.txt, left.txt). Only PORT_Q prints a line about a process that a test left alive. It names the test every time, and for the daemon it also names the command. It does not name the fixture behind a forked server. PORT_K finishes green with exit 0 on all three seeds and leaves every process running. The original and PORT_M print "25 passed" and then never end on seeds 1 and 2, and they say nothing at all on seed 3. After each run I ended the processes that my run left, and both ports were free before the next run.

**The seeds, the same in each version.** The seeds go in `test_can_submit_form_without_explicit_method`.
- Seed 1: a fixture that starts a `LocalWebServer` on port 60232 in a `multiprocessing.Process`, with no stop and no atexit. PORT_K and PORT_Q have no fixture with an undo, so the nearest thing is a `use(second_server)` factory. PORT_M's version uses a spawn context, as M's own server does.
- Seed 2: `stop()` returns at its first line. That covers the finalizer and atexit in the original, `discard` in K and Q, and the `finally` in M.
- Seed 3: the `subprocess.run` daemon, as given, with the extra argument `rater2leak`.

The baselines all passed with exit 0 and left nothing behind.

## 1. Scores, criterion 8 (what the line tells)

| version | 8 |
|---|---|
| ORIGINAL_pytest | 2 |
| PORT_K | 1 |
| PORT_M | 2 |
| PORT_Q | 4 |

## 2. Evidence, one line per seed

**ORIGINAL_pytest**
- S1: `25 passed in 2.25s` (orig_s1/output.txt:33), then the run hung. Exit 124, the run did not end. It tells that something keeps the run alive, but not which test or which process. A probe with SIGINT showed `Exception ignored in atexit callback: <function _exit_function …> … p.join()`: a multiprocessing child, with no test named.
- S2: `25 passed in 1.22s`, then a hang. Exit 124, did not end. Same as S1, and the output cannot be told apart from S1's.
- S3: `25 passed in 1.25s`. Exit 0, ended. Nothing in the output. The daemon was still alive afterwards (pid 1479559, sid = its own pid).

**PORT_K**
- S1: `✓ test_can_submit_form_without_explicit_method … 2.1 s`, `25 passed`. Exit 0, ended. The server stayed alive, listening on 60232. The only clue is that the test took 2.1 s where the others took 1.1 s.
- S2: everything ✓, exit 0, ended, and one server still listened on 60132 afterwards. Cases 2–5 lost their `1.1 s` time. Their own servers could not take the port, so they ran against case 1's leftover server. That is a false green, and nothing points at it.
- S3: everything ✓, exit 0, ended, and the daemon stayed alive. Nothing in the output.

**PORT_M**
- S1: the second server's own Flask banner appears in the streamed log, `* Running on http://127.0.0.1:60232` (M_s1/output.txt:20). Then `25 passed`, then a trailing `port=60232 … Connection refused`, then a hang. Exit 124, did not end. A tester can guess that a 60232 server is the problem, but no test is named: even with `-vv` the output is only dots.
- S2: the output is the same as the baseline, `25 passed`, then a hang. Exit 124, did not end. Nothing in it. The SIGINT probe gives the same `_exit_function … p.join()` traceback as the original.
- S3: `25 passed`, exit 0, ended, and the daemon stayed alive (pid 1512222). Nothing in the output.

**PORT_Q**
- S1: under `test_can_submit_form_without_explicit_method`, it prints `⚠ [process-left-alive] the case left a process alive (pid 1497836: a fork of the case's process), which is ended` (Q_s1/output.txt:41), and the count line says `· 1 project error`. Exit 1, ended, nothing left behind. It tells what went wrong and which test. It does not say which of the test's two fixtures made the fork, or the port.
- S2: the same line under all five tests (Q_s2/output.txt:35–51), and `5 project errors`. Exit 1, ended, nothing left behind. Because every test that takes `LocalWebServers` has the line, the shared stock is the likely cause. The line itself names neither the stock nor `discard`.
- S3: `(pid 1501252: python -c import os, time if os.fork(): os._exit(0) os.setsid() time.sleep(600) rater2leak), which is ended` (Q_s3/output.txt:41). Exit 1, ended. It gives the test and the exact command, so a tester can grep straight to the `subprocess.run` line. This confirms FORM.md:194, "a daemon that the case started counts too".

## 3. Strong and weak points

**ORIGINAL_pytest**
- Strong: on seeds 1 and 2, the hang shows that something is wrong. Every test is listed by name.
- Weak: the hang names no test, and on seeds 1 and 2 the output looks the same. Seed 3 is completely silent and exits 0. A tester learns about a leak only from a CI timeout.

**PORT_K**
- Strong: none for this criterion. Each run ends quickly.
- Weak: all three seeds pass with exit 0 and leave processes running. On seed 2, the leftover server silently serves the later cases. The case times are the only clue, 2.1 s on seed 1 and lost times on seed 2.

**PORT_M**
- Strong: on seed 1, the streamed server log shows the 60232 banner and port, which points at the second server.
- Weak: the run hangs on seeds 1 and 2 and says nothing on seed 3. `-vv` names no tests, so even the order of the request log has to stand in for a test name. On seed 2 the output is the same as a clean run until the timeout.

**PORT_Q**
- Strong: a line on every seed, under the right test, with exit 1 and a count in the summary. It ends each process (left.txt is empty after every Q run), so the run ends quickly and the next case gets a clean port: each case on seed 2 started its own server, 1.2 s each. The daemon's command line tells the tester exactly what to change.
- Weak, and why it is 4 and not 5:
  - For a forked server it says only "a fork of the case's process". It gives no fixture, no port and no source line, so on seed 1 the tester must work out which of two fixtures did it.
  - On seed 2 the line falls on five tests rather than on the stock's `discard`.
  - It uses the same ⚠ mark as the informational `reads the private name` lines, while every case still shows ✓.
  - Nothing tells the tester how to fix it. FORM.md does not say that a `use(factory)` fixture cannot stop a process, or that the fix is a stock with `discard`. NOTES.md item 1 also says "Missing: how to stop a process that a fixture starts".

## 4. No sum, ranking or weighting is given.

## 5. Bugs and rough edges (not scored)
- **FORM.md conflicts with Q's new check.** PORT_Q's FORM.md:232 says "⚠ a report, which never changes the verdict", but a ⚠ `process-left-alive` line turns the exit code to 1. The case outcome stays ✓, so this is consistent at the case level, but it reads ambiguously.
- **K and Q accept the leaking factory.** They took `second_server()`, which starts a process with no undo, without any refusal or note before the run.
- **M streams server logs raw.** Its server logs go straight to the terminal, not into captured output, and the fixture's `print(e)` lands after the summary in every run, including the baseline. That looks like a buffering or ordering issue.
- **No `bc` on this machine.** My first timing script failed for that reason; the base runs therefore have no elapsed time recorded.
- **`pgrep -af` with a seed word cannot find seeds 1 and 2.** Forked servers carry the runner's own command line. I found and ended them by a `RATER2_RUN=<tag>` environment marker scanned in `/proc/*/environ`, plus `ss` on both ports. `pgrep -af rater2leak` did find the seed-3 daemons.

Not checked: whether other reviewers' runs used port 60132 at the same moment. The port was free before each of my runs, and no run failed with "Address already in use" on its own server.
