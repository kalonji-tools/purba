Only PORT_K's runner printed a line for each of the three leaks. Each line sat under the right test, the run exited 1, and the runner ended the process. The original pytest and PORT_M printed nothing about any seed. For seeds 1 and 2, both printed "25 passed" and then never ended, because Python's exit step waits for a child process that is still alive. For seed 3 they exited 0, and the daemon was still alive after the run. PORT_Q printed nothing, exited 0 on all three seeds, and left every leaked process alive after the run. On seed 2 it also let later cases pass against a server that an earlier case had leaked.

I made all 12 seed runs and 4 baseline runs under `timeout 120`, each with its own TMPDIR under `_review/tmp/`. After each run I ended the processes it left and checked that nothing listened on 60131 or 60231. I seeded the same test in every version, `test_can_submit_form_without_explicit_method`:
- **Seed 1:** a fixture that starts `LocalWebServer(60231)._start_local` in a `multiprocessing.Process`, with no stop and no atexit. In K and Q the nearest thing is a plain `use(start_second_server)` factory, which the form gives no undo.
- **Seed 2:** `LocalWebServer.stop()` returns at once. This is conftest in the original, `server.py` in M, and `test_forms.py` in K and Q.
- **Seed 3:** the given `subprocess.run(...)` call, with the extra argument `r1seed3` so that `pgrep` can find the daemon.

**1. Scores**

| version | criterion 8, what the line tells |
|---|---|
| ORIGINAL_pytest | 2 |
| PORT_K | 4 |
| PORT_M | 2 |
| PORT_Q | 1 |

**2. Evidence**

ORIGINAL_pytest:
- **Seed 1:** printed `25 passed in 2.25s`, then the run did not end (exit 124 at 120.0 s). I probed it during the hang: pytest waited in `do_wait` on its child, which listened on 60231. A simulated Ctrl-C (SIGINT) printed `Exception ignored in atexit callback: <function _exit_function …> … multiprocessing/util.py, line 360 … p.join()`. That tells you a multiprocessing child was still alive at exit. It does not name the test, the fixture or the fix.
- **Seed 2:** printed `25 passed in 1.22s`, then the run did not end (exit 124, 120.0 s). This looks the same as seed 1, and nothing separates the two.
- **Seed 3:** printed `25 passed in 1.25s`, exit 0, ended in 1.5 s. The daemon (pid 1476864, its parent now pid 2245, a session of its own) was still alive. Nothing points at it.

PORT_K:
- **Seed 1:** printed `⚠ [process-left-alive] the case left a process alive (pid 1479790: a fork of the case's process), which is ended`, under `test_can_submit_form_without_explicit_method (tests/test_forms.py:188)`. The count line read `· 1 project error`. Exit 1, ended in 7.5 s, nothing left. It names the test and says a process outlived the case. It does not name the fixture or the port, or say what to change.
- **Seed 2:** printed the same `⚠ [process-left-alive] … a fork of the case's process … which is ended` line under each of the five tests, with `· 5 project errors`. Exit 1, ended in 6.9 s, nothing left. All five tests share only `use(LocalWebServers)`, and FORM.md says the check runs "after the undo of each stock". From that, a tester can work out that `discard` failed. The line itself names neither the stock nor `discard`.
- **Seed 3:** printed `⚠ [process-left-alive] the case left a process alive (pid 1483742: python -c import os, time if os.fork(): os._exit(0) os.setsid() time.sleep(600) r1seed3), which is ended`, under the right test. Exit 1, ended in 6.5 s, and the daemon was ended. It names the test and the exact command.

PORT_M:
- **Seed 1:** printed `25 passed` with no test names (even with `-vv`), then the run did not end (exit 124, 120.0 s). The probe showed oxitest waiting in `do_wait` on the server child on 60231, and SIGINT printed the same `_exit_function … p.join()` traceback. The only other clues are Flask's own banner, ` * Running on http://127.0.0.1:60231`, which no test is attached to, and a stray `HTTPConnectionPool(host='localhost', port=60231)… Connection refused` printed after the summary.
- **Seed 2:** printed `25 passed`, then the run did not end (exit 124, 120.0 s). Nothing separates it from seed 1.
- **Seed 3:** printed `25 passed`, exit 0, ended in 1.6 s. The daemon (pid 1508058) was still alive. Nothing points at it.

PORT_Q:
- **Seed 1:** printed `25 cases: 25 passed … ` with no process line, exit 0, ended in 7.4 s. After the run, pid 1486288 still listened on 60231. The only trace is that the seeded test's time read `2.1 s` instead of `1.1 s`.
- **Seed 2:** printed `25 passed`, exit 0, ended in 2.3 s. After the run, pid 1488910 still listened on 60131. Cases 2 to 5 lost their `1.1 s` time: their wait for `/status` succeeded at once against case 1's leaked server. Their own servers could not take the port, and a passing case's output is not shown. So FORM.md's promise "nothing a case does reaches another" broke, and no line said so.
- **Seed 3:** printed `25 passed`, exit 0, ended in 6.3 s. The daemon (pid 1492068) was still alive.

**3. Strong and weak points**
- **ORIGINAL_pytest.** Strong: a forgotten non-daemon process blocks the run from ending, so a CI job would time out and not go green. Weak: no line names the test or the process. The two server seeds cannot be told apart. The daemon seed is fully silent.
- **PORT_K.** Strong:
  - It catches all three, including the daemon in its own session; the case process is made a "subreaper", so orphans come back to it.
  - The line sits under the right test, and `· N project errors` and exit 1 mark the run.
  - It ends the process, so nothing leaked.
  - For a command it names the full command line.

  Weak:
  - A forked server is named only `a fork of the case's process`, with no port, fixture or starting line.
  - No line says what to change.
  - It uses the `⚠` mark, which FORM.md:234 defines as "a report, which never changes the verdict", yet the run exits 1.
- **PORT_M.** Strong: like pytest, the run does not end on seeds 1 and 2. Flask's banner shows the stray port 60231. Weak:
  - `-vv` prints dots only, so no test name appears anywhere.
  - The banner and the stray `Connection refused` line point at no test.
  - The daemon seed is silent.
- **PORT_Q.** Strong: none on this criterion. Weak:
  - Exit 0 on every seed, so the run looks green while processes are left alive.
  - Every leaked process survived the run.
  - On seed 2, later cases silently used an earlier case's server.

**4.** As asked, there is no sum, ranking or weighting.

**5. Bugs and rough edges (not scored)**
- **M:** `print(e)` from the startup wait appears after the summary, in the baseline too, probably from stdout buffering. In seed 1 it reads `port=60231 … Connection refused`, which could mislead a reader.
- **O and M, seeds 1 and 2:** the hang comes from multiprocessing's exit step waiting for non-daemon children. `timeout` sent its signal to the whole process group, so nothing was left after those runs. Had the fixture used `daemon=True`, the run would probably have ended silently instead; I did not run that.
- **K and Q:** the NOTES.md files are identical, and neither mentions process leaks. Q's FORM.md has no process section; K's FORM.md:194 has one, and its claim held on Linux.
- On this machine, orphans are adopted by pid 2245, not pid 1.
- `pgrep -af` matched my own shell's command, so I matched processes by their working directory under `_review/` before ending any.

Everything is under `<eval>/blind/rater1/_review/`: outputs in `out_<V>_s<N>.txt`, exit codes and times in `out_<V>_s<N>.txt.meta`, the Ctrl-C probes in `int_O_s1.txt` and `int_M_s1.txt`, and the seeded copies in `O_s*`, `K_s*`, `M_s*` and `Q_s*`.

Not checked: whether K's suppression hides the line, a second run of Q on top of its leaked server, and the `daemon=True` variant of seed 1. Every seed ran once; I did not repeat runs to check for flakiness.
