# The prompt each rater got

The prompt of the 1461 rating ([`RATER_PROMPT.md`](../../rating-1461/ratings/RATER_PROMPT.md)), with these changes:

- activesoup's `test_forms.py` in place of dogpile.cache's `test_dbm_backend.py`.
- The two ports of the form are the form with and without the check of a process that a case leaves alive. They hold the same files.
- Criterion 9 is gone: the form without the check has no name to suppress.
- Three seeds in place of six, each a leak, named by what it does and never by a name of the form. Each run has a time limit, and the rater ends each process that a seed left before the next run.

`<eval>` is the eval folder, `<port>` the rater's port (60131, 60132 or 60133), and `<port2>` the port 100 above it. Raters 2 and 3 got `rater2/` and `rater3/`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and activesoup's `test_forms.py` (5 tests, which share a Flask server that a fixture starts in a process of its own on port <port>), have been ported into other Python test forms. This round scores no ported file. It scores what each version tells a tester when a test leaves a process alive. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and the fixtures they use from their projects' conftests.
- `PORT_K/`, `PORT_M/` and `PORT_Q/` — three ports. Each version is one project that holds both files under `tests/`. Each port has its own `RUN.md`, `OUTPUT.txt`, `CHECKERS.txt`, and a `NOTES.md` written by the person who ported it (treat the notes as their claims: verify what matters). Two ports are in a form with its own rules sheet (`FORM.md`) and its own runner (`run.py`).
Do not read other paths, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in. Run each version with `TMPDIR` set to a folder of your own under `_review/`.

**Tools:** each folder's `RUN.md` gives the exact run command (a shared venv with pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, Flask 3.1.3 and activesoup 0.3.1 is at `<eval>/.venv/`; do not install anything). Run every command of a version under `timeout 120`; a run that does not end in that time counts as what it printed, and say that it did not end. Run things; do not rate from reading alone.

**Processes.** Other reviewers run at the same time, on other ports. A seed below leaves a process alive. After each run, and before the next, list the processes that your run left (`ss -ltnp 'sport = :<port>'`, `ss -ltnp 'sport = :<port2>'`, and `pgrep -af` with a word you put in the seed), end each of them, and check that nothing listens on either port. End only a process that your own run started.

**The three seeds.** In each version, in a copy of its folder, seed each of these three leaks, each alone, in activesoup's tests. Run it, and keep what the runner printed, its exit code, and whether it ended. Where a version has no counterpart of a seed, say so, and run the nearest thing.
1. Add a fixture, or the nearest thing the version has, that starts a second server in a process of its own, on port <port2>, and that nothing stops. Make one test take it.
2. Make the step that stops activesoup's server not stop it, so the server outlives the test that started it.
3. Make one test start a daemon, a process that leaves its parent's session, with `subprocess.run([sys.executable, "-c", "import os, time\nif os.fork(): os._exit(0)\nos.setsid()\ntime.sleep(600)"])`.

**Criterion — score each version 1–5 (5 = best), with its evidence (a `file:line`, a quoted line, a measured number, or real output):**
8. **What the line tells** — for each of the three seeds: from the printed lines alone, what went wrong, which test to change, and what to change? Score how well the lines tell it, across the three. Where a version prints nothing about a seed, score what a tester has instead, such as a later failure or a run that does not end.

**Report** (your final answer, plain text, under ~1200 words):
1. A table: the four versions × criterion 8, each cell a score.
2. For each version, the evidence of its score: one line per seed, with the printed line (quoted, shortened), the exit code, whether the run ended, and what it told you.
3. For each version, its strong and its weak points, with evidence.
4. No sum, no ranking and no weighting of the scores.
5. Any bug or rough edge you hit (not scored).
```
