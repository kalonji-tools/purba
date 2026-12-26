All four versions were run on the activesoup file only: a baseline, then each seed twice, with leftovers killed by pid between runs. The two purba versions report all three seeds in their own lines, end the leaked processes and exit 4. Original pytest says nothing about a leaked server. oxitest gives only a Python `ResourceWarning` with a pid, and its runs still exit 0 with the server alive. PORT_R and PORT_W have byte-identical test files, so every difference between them comes from the runner. The only difference shows on seeds 1 and 2: PORT_R says the server came from "the load of tests/activesoup/test_forms.py", and PORT_W says "the case left a process alive". PORT_W's wording points away from the real cause, which is at the top of the file. Every second run printed the same report as the first, apart from new pids.

**1. Table: criterion 8, what the line tells**

| Version | Seed 1 | Seed 2 | Seed 3 |
|---|---|---|---|
| ORIGINAL_pytest | no fault | 1 | 1 |
| PORT_D | no fault | 2 | 3 |
| PORT_R | 3 | 4 | 4 |
| PORT_W | 2 | 3 | 4 |

**2. Evidence**

Scratch copies are in `/tmp/eval-soup-k3/blind/rater2/_review/<VERSION>-s{1,2,3}`. Raw output is in `/tmp/eval-soup-k3/blind/rater2/_review/out/<V>-s<N>-r{1,2}.out`; each file ends with its exit code and what was alive after the run.

ORIGINAL_pytest:
- **Seed 1** prints `5 passed in 1.09s` and exits 0. Nothing was alive after. One server served the whole file and `atexit` stopped it, which is what the tester wanted. No fault.
- **Seed 2** prints `5 passed in 1.09s` and exits 0. After the run, `python -m http.server 61124` was alive and had been re-parented. The report tells nothing. The `ResourceWarning` is hidden by pytest's default filters.
- **Seed 3** prints `5 passed in 1.10s` and exits 0. `http.server 61125` was alive after. The report tells nothing.

PORT_D (oxitest):
- **Seed 1** prints `5 passed` and exits 0. "Running on" appears once and nothing was alive after. No fault.
- **Seed 2** prints `4 passed · 1 warning`, then after the summary box `subprocess.py:1127: ResourceWarning: subprocess 3712099 is still running`. Exit 0, and the server on 61124 was alive after. You get a pid you can look up with `ps`. You get no test, no file line and no command, and the path given is in the standard library.
- **Seed 3** prints `┌─ test_unspecified_fields_can_be_suppressed_on_form_submission │ ResourceWarning: subprocess 3715870 is still running` and `3 passed · 2 warnings`. Exit 0, and the server on 61125 was alive after. It names the right test, but not the fixture, the command, or the fact that the process outlived the run.

PORT_R (purba, the "load" wording):
- **Seed 1** prints, for each of the 5 cases: `project error: [process-left-alive] the load of tests/activesoup/test_forms.py left a process alive in the case (pid 3721280: a fork of the case's process), which is ended`. The count is `5 cases: 5 passed; 5 project errors`, exit 4, and nothing was alive after.
  - It places the fault correctly, at code that runs when the file loads.
  - It gives no line, and the process is described only as "a fork".
  - It does not say what to change, or that the single server the tester wanted is impossible here. The form has no shared fixture, and Flask started 6 times for 5 cases.
- **Seed 2** prints, 5 times: `the load of tests/activesoup/test_forms.py left a process alive in the case (pid 3729567: …/python -m http.server 61124 --bind 127.0.0.1), which is ended`. Exit 4, and nothing was alive after. It gives the place and the exact command, so a grep for 61124 finds the line.
- **Seed 3** prints two lines for test 2:
  - `[unexpected-warning] the build of its inputs gave ResourceWarning: subprocess 3734532 is still running (…subprocess.py:1127), and a test expects a warning by warns`
  - `[process-left-alive] the case left a process alive (pid 3734532: …http.server 61125 --bind 127.0.0.1), which is ended`

  The count is `5 cases: 4 passed, 1 blocked; 2 project errors`, followed by `rerun 1 blocked: purba @.purba/failed.q`. Exit 4, and nothing was alive after. Together the lines give the test, show that one of its inputs did it, and give the command. They do not name `helper_port`.

PORT_W (purba, the "case" wording):
- **Seed 1** prints, 5 times: `[process-left-alive] the case left a process alive (pid 3726658: a fork of the case's process), which is ended`. Exit 4, and nothing was alive after. It blames the case, but none of the test bodies starts anything. It gives no command and no hint about the top of the file.
- **Seed 2** prints, 5 times: `the case left a process alive (pid 3732746: …python -m http.server 61124 --bind 127.0.0.1), which is ended`. Exit 4, and nothing was alive after. The command makes the line easy to grep for, but the place is attributed to the case, which is wrong.
- **Seed 3** printed the same two lines and the same count as PORT_R, with exit 4. Nothing was alive after.

**3. Strong and weak points**

ORIGINAL_pytest:
- Strong: it has no false alarm on seed 1.
- Weak: on seeds 2 and 3 there is not one line about the leak. Both runs exit 0 and leave a live server holding the port.

PORT_D:
- Strong: seed 3 ties the `ResourceWarning` to the test that took the fixture.
- Weak: seed 2's only clue sits outside the report frame, at interpreter exit, and points at the standard library's `subprocess.py`.
- Weak: no seed names a fixture or a command, every run exits 0, and the leaked servers stay alive.
- Weak: the count is misleading. A test with a warning drops out of "passed" (`3 passed · 2 warnings` when all 5 tests passed).

PORT_R:
- Strong: it is the only version that tells module-load code (seeds 1 and 2, "the load of …") apart from fixture code (seed 3, "the case").
- Strong: it names the exact command when one exists, it ends every process, and it exits 4.
- Weak: it never gives a line number or a fixture name.
- Weak: seed 1's "a fork of the case's process" names no command.
- Weak: no line says what to change. The seed 3 hint "a test expects a warning by warns" points toward expecting the warning, not stopping the server.

PORT_W:
- Strong: on seed 3 it matches PORT_R, and on seed 2 the command still makes the source easy to find.
- Weak: on seeds 1 and 2 "the case left a process alive" sends the tester into test bodies that start nothing. On seed 1 there is no command either, so the line gives almost no place to look.

**4. Bugs and rough edges (not scored)**

- **purba (both versions):**
  - On seed 3 the count says `1 blocked`, but no line shows that case as blocked (⊘). Its act did run: the server logged its GET and POST.
  - On seeds 1 and 2 the runner's first, discovery load of the file starts one extra server (6 Flask banners for 5 cases). It is ended but not reported.
  - Output from passing cases (Flask logs, `print(e)`) is shown, although FORM.md says output is shown only on failure.
  - `purba --help` gives `invocation error: --help names no test; the nearest is tests` with exit 3.
  - It writes `.purba/failed.q` into the folder it runs in.
- **oxitest:**
  - `-vv` prints only dots, no test names.
  - `--warnings` adds nothing to seed 3's warning.
  - On seed 2 the `ResourceWarning` appears only because Python runs `Popen.__del__` at exit. pytest filters that warning out.
- **ORIGINAL_pytest:** both leaked servers were re-parented to pid 1957 and would block the next run's port if not killed.

I did not run any seed a second time with the leftover server still alive, because your rules required killing it first. So my "second run" evidence only shows that each report repeats exactly. I did not check the PORT_D NOTES claims about `--json` counts or the type checkers.
