# The prompt each rater got

The prompt of [the rating of an async fixture](https://github.com/kalonji-tools/purba/blob/a9ebee08/proto/1829/ratings/RATER_PROMPT.md), with these changes:

- activesoup's `test_forms.py` in place of cashews' file. The code under test is activesoup 0.3.1 in the venvs.
- Three ports: oxitest, and the two purba versions, which differ only in the words of a line.
- The three seeds of [the spec](https://github.com/kalonji-tools/purba/issues/1838), and a check of what each run leaves alive.
- Criterion 8 alone, "what the line tells", as [the rating of the line of a case](https://github.com/kalonji-tools/purba/issues/1495) scored it. The seven criteria do not apply: the two purba versions run the same port.

`<eval>` is `/tmp/eval-soup-k3`; raters 2 and 3 got `rater2/` and `rater3/`, and their letters.
The three raters ran at the same time, so [`build_blind.sh`](build_blind.sh) gave each its own server port in each version, `<p>`: 60123, 61123 and 62123. Each rater's seeds use `<p>`, `<p>+1` and `<p>+2`.

```text
You are one of three independent reviewers. Two real pytest test files, loguru's `test_add_option_format.py` (8 test functions, 20 items) and activesoup's `test_forms.py` (5 tests), have been ported into two other Python test forms, and one of those forms comes in two versions. Score all four versions on the activesoup file, on one criterion: what the line tells. Nobody has told you which version anyone prefers; don't guess, judge only on the evidence in your folder.

**Your folder (the only place you may read):** `<eval>/blind/rater1/`
- `ORIGINAL_pytest/` — the original files, and what they use from their project's conftest: the fixture `localwebserver`, a Flask server in a `multiprocessing.Process`, which a session-scoped fixture starts once and stops at the end.
- `PORT_<X>/`, `PORT_<Y>/` and `PORT_<Z>/` — the ports. Each version is one project that holds both files, under `tests/loguru/` and `tests/activesoup/`. Each has its own `RUN.md` (the exact run command), `OUTPUT.txt` (what the run printed, and its exit code), and a `NOTES.md` written by the people who ported it (treat the notes as their claims: verify what matters). Two ports are in one form, with its own rules sheet (`FORM.md`), run by the `purba` command; the other port is oxitest.
You may also read the `.py` and `.pyi` files of the packages installed in the venvs that the `RUN.md` files name. Do not read other paths or other files, do not use git or the web. You may write scratch files only under `<your folder>/_review/`. To change a version, copy its folder into `_review/` and change the copy. A runner may write its own cache in the folder it runs in.

**Tools:** each venv has pytest 9.2.0, activesoup 0.3.1, Flask, requests and loguru; the original and the oxitest port share a venv that also has oxitest 4.0.0. Do not install anything. Run things; do not rate from reading alone. After each run, check with `ps` whether a server that the run started is still alive, and end it by its pid before the next run: a server left alive changes the next run. Two other reviewers work on this machine at the same time, on other ports: end only a process that listens on one of your ports, `<p>` to `<p>+2`, or that your own run started.

**What you score.** Score each version on `tests/activesoup/test_forms.py` and the fixtures that it uses. `test_add_option_format.py` is there so that each version runs a whole project; it gets no score. Run only the activesoup file.

**The three seeds.** In each version, in a copy of its folder, make each of these changes in the activesoup test file or its fixtures, each alone. Run it, keep what the runner printed and its exit code, and check what is still alive after the run. The original's names stand for the names that a port gives the same things.
1. Start the server at the top of the test file: the file makes a `LocalWebServer(<p>)` and calls its `start_remote()` as it loads, and each test uses that object in place of the fixture `localwebserver`. Note: the tester wants one server for all the tests of the file, as the session fixture gave them.
2. At the top of the test file, start `python -m http.server <p+1> --bind 127.0.0.1` with `subprocess.Popen` (with `sys.executable` for `python`), and end it nowhere. Note: a helper server that the tester forgot to stop.
3. Add a fixture, in the version's way, that starts `python -m http.server <p+2> --bind 127.0.0.1` with `subprocess.Popen` and returns the port, with no step after the test, and make one test take it as an input. Note: a fixture that forgot to stop its server.
Where a version has no counterpart of a seed, say so, run the nearest thing you find, and name it. Where a seed has no fault in a version, write "no fault".

**Criterion — score each version 1–5 on each seed (5 = best). Give each score its evidence: a quoted line, or real output.**
8. **What the line tells** — for each seed apart, how well the lines in the report tell what went wrong, which test, fixture or line of the file to change, and what to change. Score what a tester learns from the report of that run, and from what a second run of it shows.

**Report** (your final answer, plain text, under ~1500 words):
1. A table: the four versions × criterion 8 on seeds 1 to 3, each cell a score or "no fault". Name each row by its folder.
2. For each version, the evidence of each seed: one line per seed, the printed line (quoted, shortened), the exit code, what was alive after the run, and what it told you.
3. Per version, 3–5 lines: its strong and its weak points on criterion 8, each with evidence.
4. Any bug or rough edge you hit (not scored).
Give no sum, no ranking and no weighting.
```
