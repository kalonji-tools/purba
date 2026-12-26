The two purba ports (PORT_Q and PORT_T) flag every seed that has a fault. Each run exits 4 with a `[process-left-alive]` line, and nothing is still alive after it. PORT_T also says "the load of tests/activesoup/test_forms.py" when a process was started at the file's top, so its lines point the tester to the right place in seeds 1 and 2. PORT_Q blames "the case" for those same processes. Seed 1 is "no fault" in the original and in PORT_M: there the server starts once and atexit stops it. The original reports nothing on seeds 2 and 3, and the server it leaks outlives the run. PORT_M shows only a ResourceWarning in a passing run (exit 0), and its server also outlives the run. None of the four versions names the fixture or a line number, or says what to change.

**1. Scores (criterion 8)**

| Version | Seed 1 | Seed 2 | Seed 3 |
|---|---|---|---|
| ORIGINAL_pytest | no fault | 1 | 1 |
| PORT_M | no fault | 2 | 2 |
| PORT_Q | 2 | 3 | 3 |
| PORT_T | 3 | 4 | 3 |

**2. Evidence**

How I ran it: only `tests/activesoup/test_forms.py`, in copies under `_review/`, with each folder's RUN.md command plus the file path. After every run I listed the listeners on 60123–60125 and every process whose working directory is in my folder. I killed each leftover by its pid before the next run. Each seed ran twice. Every second run printed the same lines as the first; only the pids changed.

ORIGINAL_pytest
- Seed 1: `5 passed in 1.09s`, exit 0, nothing alive. One server for the file, stopped at exit: no fault.
- Seed 2: `5 passed in 1.10s`, exit 0. Still alive and listening: `python -m http.server 60124`, pid 3701518. The report says nothing.
- Seed 3: `5 passed in 1.10s`, exit 0. Still alive: `http.server 60125`, pid 3707093. Nothing in the report.

PORT_M (oxitest)
- Seed 1: `5 passed`, exit 0, nothing alive, one `Running on` line in the run: no fault.
- Seed 2: the summary says `4 passed · 1 warning`. That warning is the fork DeprecationWarning, which the unchanged port also shows. After the summary comes a raw stderr line, `…/python3.12/subprocess.py:1127: ResourceWarning: subprocess 3714117 is still running`. Exit 0, and pid 3714117 (port 60124) is still alive. The line gives a pid only: no test, no line of the test file, no command.
- Seed 3: `4 passed · 1 warning`, with a block `┌─ test_form_submission_includes_form_fields_which_arent_specified │ … │ ResourceWarning: subprocess 3718221 is still running`. Exit 0, and the 60125 server is still alive. The block names the test, but not the fixture `helper_port` or the command. `--warnings` printed the same.

PORT_Q (purba)
- Seed 1: five lines like `…::test_form_submission_… project error: [process-left-alive] the case left a process alive (pid 3742711: a fork of the case's process), which is ended`. Count `5 cases: 5 passed; 5 project errors`, exit 4, nothing alive.
  - It blames each case, though the tests now take no input at all. Nothing in the line identifies the process, and it gives no line and no fix.
  - The run started 6 servers for 5 cases, which defeats the tester's wish for one server. No line says so.
- Seed 2: five lines `…the case left a process alive (pid 3750627: …/python -m http.server 60124 --bind 127.0.0.1), which is ended`. Exit 4, nothing alive. A tester can grep for the command and find the line, but "the case" points the wrong way.
- Seed 3: the first test gets two lines, and nothing is alive after the run:
  - `project error: [unexpected-warning] the build of its inputs gave ResourceWarning: subprocess 3758835 is still running (…subprocess.py:1127), and a test expects a warning by warns`
  - `[process-left-alive] the case left a process alive (pid 3758835: …python -m http.server 60125 …), which is ended`

  The run ends `5 cases: 4 passed, 1 blocked; 2 project errors`, then `rerun 1 blocked: purba @.purba/failed.q`, exit 4.
  - What the lines give: the test, "its inputs", and the command. The same pid ties the two lines together.
  - What they lack: the fixture's name. The hint points to the wrong fix.
  - `purba @.purba/failed.q` gave `1 case: 1 blocked; 2 project errors`, exit 4.

PORT_T (purba)
- Seed 1: five lines `…project error: [process-left-alive] the load of tests/activesoup/test_forms.py left a process alive in the case (pid 3745547: a fork of the case's process), which is ended`. Exit 4, nothing alive. The line points to the file's load, so the module top, but the process is still unnamed. No line number, no fix. The run started 6 servers, as in PORT_Q.
- Seed 2: five lines `…the load of tests/activesoup/test_forms.py left a process alive in the case (pid 3754593: …python -m http.server 60124 --bind 127.0.0.1), which is ended`. Exit 4, nothing alive. The load plus the command lead straight to the line at the top. No fix is stated.
- Seed 3: the same lines as PORT_Q, word for word (the load wording does not apply here). Exit 4, nothing alive.

**3. Strong and weak points**

ORIGINAL_pytest
- Strong: seed 1 does what the tester wants, with one server stopped at exit. Output is quiet because the server's logs are captured.
- Weak: seeds 2 and 3 produce no line at all and exit 0. The leaked server outlives the run, and only `ps` or a port clash would reveal it. A second run repeats the silence.

PORT_M
- Strong: seed 1 is clean, one server and nothing left over. In seed 3 the ResourceWarning sits under the test that took the fixture.
- Weak: seeds 2 and 3 give warnings only, with exit 0. No fixture name, command or line of the test file. The seed 2 line is raw stderr after the summary, pointing at a stdlib path.
- Weak: leaked servers survive the run. Server logs and `print(e)` output are not captured. `4 passed · 1 warning` for 5 passing tests muddles the count.

PORT_Q
- Strong: every faulty seed is flagged with exit 4, a `[process-left-alive]` tag and a pid, and the process is ended. In seeds 2 and 3 the line carries the command, which a grep maps to the source line.
- Weak: processes started at load are blamed on "the case". In seed 1 the process is only "a fork of the case's process".
- Weak: no fixture name or line number. The seed 3 hint `a test expects a warning by warns` cannot fix a warning raised while the inputs are built. `1 blocked` comes with no reason.
- Weak: noise on every case: server logs, `print(e)`, and `⚠ line N reads the private name _raw_response`.

PORT_T
- Strong: everything PORT_Q has, plus "the load of tests/activesoup/test_forms.py", which sends the tester to the module top in seeds 1 and 2. The seed 2 line is the most direct line in this review.
- Weak: no line number and no fix. The seed 1 process is unnamed. Seed 3 is the same as PORT_Q, with the wrong hint and the unexplained "blocked".
- Weak: it never says that each case now loads the file and starts its own server, against the tester's stated wish.

**4. Bugs and rough edges (not scored)**
- **oxitest count:** a passing test with a warning is not counted as passed. The unchanged port shows `4 passed · 1 warning` for 5 passing tests, and the shipped OUTPUT.txt shows `24 passed · 1 warning` for 25.
- **Piped runs hang:** with a leaked child, piping the run's output never ends, because the child keeps stdout open. My `oxitest … | grep` on seed 3 hung past 120 s until I killed pid 3721265. pytest's children inherit stdout the same way.
- **purba "blocked":** in seed 3 the count says `1 blocked`, but no line marks that case as blocked or says why. The test body did run: the server logged its GET and POST. FORM.md says a blocked line reads `⊘ … blocked: it takes the product of …`.
- **purba's first load:** in seed 1 the runner's own first load also starts a server (6 `Running on` lines for 5 cases). No line reports it, though it is gone after the run.
- **purba report vs FORM.md:** these confirm the porters' notes.
  - Passing-case output is not captured.
  - Lines say `passed`, not `✓`.
  - The count line has no seed and no slowest case.
  - `.purba/failed.q` and `.purba/.gitignore` are written into the folder that the runner watches.
- **Each runner matches its own FORM.md:** PORT_Q's sheet gives "the case left a process alive" for a process started at load. PORT_T's gives "the load of test_server.py left a process alive in the case". The two folders' test files and notes are the same; only the runner differs.

Not checked: I killed each leftover before every next run, as told, so no second run shows what a live leftover does to it (port clashes). oxitest's parallel mode never started (it always chose "serial"), so seed 1 in PORT_M is untested with several workers. Scratch files and outputs are in `/tmp/eval-soup-k3/blind/rater1/_review/`.
