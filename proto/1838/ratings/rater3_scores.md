PORT_M and PORT_R hold byte-identical test files. They differ only in the purba build, and in one example line of FORM.md. So they print the same report on every seed except one kind of line. When a process is started at the top of the file, PORT_R says "the load of tests/activesoup/test_forms.py left a process alive", and PORT_M says only "the case left a process alive". Both purba versions name the fault on every seed and exit 4. The original and oxitest print nothing on seed 2 and exit 0 on seed 3, and they leave the server running both times. On seed 1, the original and oxitest have no fault: one server serves the whole file, and atexit stops it.

**1. Table (criterion 8, what the line tells)**

| Version | Seed 1 | Seed 2 | Seed 3 |
|---|---|---|---|
| ORIGINAL_pytest | no fault | 1 | 1 |
| PORT_H | no fault | 1 | 2 |
| PORT_M | 2 | 3 | 4 |
| PORT_R | 3 | 3 | 4 |

- **Seed 2 has two forms.** I wrote it literally as a bare `subprocess.Popen([...])`, and the table scores that form. purba trips on the ResourceWarning first, while the file loads.
- **I also ran a variant that keeps the handle** (`helper_server = subprocess.Popen(...)`). It is given as extra evidence below. On it I would score PORT_M 3 and PORT_R 4, and the original and PORT_H stay at 1.
- **Seed 3 setup:** the fixture `helper_server` sits where each version keeps `localwebserver`: conftest.py, `__fixtures__.py`, or the test file for purba. The test that takes it is `test_can_submit_form_without_explicit_method`.
- **Second runs:** I ran every seed twice, and ended any leftover by its pid between runs. Each second run printed the same lines as the first.

**2. Evidence**

**ORIGINAL_pytest** (`pytest -v -p no:cacheprovider tests/activesoup/test_forms.py`)
- S1: `5 passed in 1.09s`, exit 0. Nothing alive after the run, because atexit stopped the server. One server for the file: no fault.
- S2: `5 passed in 1.10s`, exit 0. Alive after: pid 3721326 `python -m http.server 62124 --bind 127.0.0.1` (run 2: pid 3724706). No line mentions it, and the variant prints the same.
- S3: `5 passed in 1.09s`, exit 0. Alive after: pid 3743763 `http.server 62125` (run 2: pid 3745582). No line mentions it.

**PORT_H** (`oxitest -vv --color=never tests/activesoup/test_forms.py`)
- S1: `5 passed`, exit 0. One Flask start, nothing alive after: no fault.
- S2: `4 passed · 1 warning`, exit 0. That warning is the fork() DeprecationWarning that the baseline run also shows. Alive after: pid 3725666 `http.server 62124` (run 2: pid 3726653). The run tells nothing about the helper.
  - Variant: after the report, a bare `subprocess.py:1127: ResourceWarning: subprocess 3739171 is still running` appears, with no test or file named. The process is still alive.
- S3: `┌─ test_can_submit_form_without_explicit_method │ ResourceWarning: subprocess 3747633 is still running`, then `3 passed · 2 warnings`, exit 0.
  - Alive after: pid 3747633 `http.server 62125`. Run 2 gives the same lines.
  - It names the test, but not the fixture, the line or the command. `--warnings` adds nothing.

**PORT_M** (`purba tests/activesoup/test_forms.py`)
- S1: five times, `[process-left-alive] the case left a process alive (pid 3710856: a fork of the case's process), which is ended`. Then `5 cases: 5 passed; 5 project errors`, exit 4.
  - Nothing is alive after the run, but Flask started 6 times.
  - The line blames each case, though no test body starts a process. It does not mention the load, does not name the server, and gives no line.
- S2: `tests/activesoup/test_forms.py project error: [unexpected-warning] importing the file gave ResourceWarning: subprocess 3727615 is still running (…/python3.12/subprocess.py:1127)`. Then five times `blocked: tests/activesoup/test_forms.py did not load`, exit 4.
  - **Alive after: pid 3727615 `http.server 62124`** (run 2: pid 3728580), and nothing in the report says so.
  - Variant: five times `the case left a process alive (pid 3732860: …python -m http.server 62124 --bind 127.0.0.1), which is ended`, exit 4, nothing alive after.
- S3: on `test_can_submit_form_without_explicit_method`, two lines:
  - `[unexpected-warning] the build of its inputs gave ResourceWarning: subprocess 3750599 is still running (…subprocess.py:1127), and a test expects a warning by warns`
  - `[process-left-alive] the case left a process alive (pid 3750599: …python -m http.server 62125 --bind 127.0.0.1), which is ended`
  - Then `4 passed, 1 blocked; 2 project errors`, exit 4, nothing alive after. Run 2 and `purba @.purba/failed.q` print the same.

**PORT_R** (same command, its own venv)
- S1: five times, `[process-left-alive] the load of tests/activesoup/test_forms.py left a process alive in the case (pid 3717071: a fork of the case's process), which is ended`. Exit 4, nothing alive after, Flask started 6 times. Run 2 gives the same lines.
- S2: the same lines as PORT_M: the unexpected-warning line, 5 blocked, exit 4. **Alive after: pid 3729863** (run 2: pid 3731500), not reported.
  - Variant: five times `the load of tests/activesoup/test_forms.py left a process alive in the case (pid 3734211: …python -m http.server 62124 --bind 127.0.0.1), which is ended`, nothing alive after.
- S3: the same two lines as PORT_M, exit 4, nothing alive after.

**3. Strong and weak points**

**ORIGINAL_pytest**
- Strong: seed 1 has no fault. The server started at import serves all 5 tests, and atexit stops it.
- Weak: seeds 2 and 3 print no line and exit 0. Only `ps` shows the leaked server, and a second run looks identical.
- Weak: the ResourceWarning that would point at the leak is hidden by the default warning filters.

**PORT_H**
- Strong: seed 1 has no fault, with one Flask start.
- Strong: on seed 3, a warning box names the test: `test_can_submit_form_without_explicit_method … ResourceWarning: subprocess … is still running`.
- Weak: it does not name the fixture `helper_server`, its line or the command. It exits 0 and leaves the process alive.
- Weak: seed 2 is silent.
- Weak: noise that looks like a fault appears in passing runs: the fork() DeprecationWarning, and `HTTPConnectionPool… Connection refused` printed after the summary.

**PORT_M**
- Strong: every seed gives exit 4 and a project-error line on the case.
- Strong: seed 3 names the test, "the build of its inputs", and the exact command with port 62125, and it ends the process.
- Weak: on seed 1, "the case left a process alive … a fork of the case's process" points the tester at the test bodies. The server was started at the top of the file.
- Weak: seed 2 gives stdlib `subprocess.py:1127` as the place, not the file's line, and leaves the server alive without saying so.
- Weak: "and a test expects a warning by warns" suggests the wrong fix for a warning that a fixture raises.

**PORT_R**
- Strong: it prints the same lines as PORT_M on seeds 2 and 3.
- Strong: on seed 1 and on the seed-2 variant, "the load of tests/activesoup/test_forms.py" sends the tester to the file's top-level code. This is the only difference from PORT_M.
- Weak: it gives no line number. The Flask server shows only as "a fork of the case's process".
- Weak: on the literal seed 2, it gives the same stdlib location as PORT_M and leaves the same server alive without a word.
- Weak: on seed 3, the process line still says "the case left" and does not name the fixture. It gives the same `warns` hint.

**4. Bugs and rough edges (not scored)**
- **purba leaves a process alive (PORT_M and PORT_R).** On the literal seed 2, the runner leaves `http.server 62124` running after the run, on both runs, and says nothing. FORM.md says the runner ends processes that the file's top starts. Here the load failed on the warning before that path ran.
- **purba points at the wrong place.** The warning location is stdlib `subprocess.py:1127`, not the test file's line.
- **purba gives a misleading hint.** It suggests `warns` for a warning that a fixture raises.
- **purba's seed-3 case has no line of its own.** The count says blocked, but no `blocked:` line appears for that case.
- **purba starts Flask 6 times on seed 1:** once at the runner's load, and once in each case.
- **purba's NOTES claims hold.** Passing cases print the Flask log and `print(e)`, the lines say `passed` and not `✓`, and the count gives no seed and no slowest case.
- **oxitest's counts.** A passing test that raised a warning is left out of "passed": `4 passed · 1 warning` for 5 passing tests.
- **oxitest's noise.** The `Connection refused` line follows the summary on every run.
- **My environment:** `ls` printed nothing and `bc` is missing, so I used `find` and `awk`.

I ended every leftover before the next run, as told, so no run of mine started with a stale server still alive. That leaves one gap: I did not see how any runner reports a port that is still busy. Nothing of mine is alive now. My scratch copies, the helper `run.sh` and every raw `.out` file are in `/tmp/eval-soup-k3/blind/rater3/_review/`.
