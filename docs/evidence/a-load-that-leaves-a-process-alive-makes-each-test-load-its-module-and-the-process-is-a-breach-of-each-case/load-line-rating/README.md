# The blind rating of the line of a process that a module's load leaves alive. Never merge.

Three raters, each in a fresh context, scored four versions of activesoup's `tests/test_forms.py` at `3ae6c830` on criterion 8, "what the line tells", for each of three seeds.
The two purba versions run one port, under "each test loads its module", and differ only in the words of the line of a process that the load started:

- **A**, the words of a case: `the case left a process alive (pid …: …), which is ended`. A wheel of `e4b4a920`.
- **B**, words that name the load: `the load of tests/activesoup/test_forms.py left a process alive in the case (pid …: …), which is ended`. A wheel of `6def83e9`.

pytest is the original, and oxitest 4.0.0 is a port.

**A round compares only with itself.**

## The scores

5 is best. Each cell is the mean of the three raters, then each rater's score, rater 1 · rater 2 · rater 3 ([`ratings/means.sh`](ratings/means.sh), [`ratings/means.txt`](ratings/means.txt)).

| criterion 8, by seed | pytest | oxitest | A | B |
|---|--:|--:|--:|--:|
| 1. the server starts at the module's top | no fault (3 of 3) | no fault (3 of 3) | 2.00 (2 · 2 · 2) | 3.00 (3 · 3 · 3) |
| 2. a `Popen` at the module's top, never ended | 1.00 (1 · 1 · 1) | 1.67 (2 · 2 · 1) | 3.00 (3 · 3 · 3) | 3.67 (4 · 4 · 3) |
| 3. a fixture starts a server, and nothing ends it | 1.00 (1 · 1 · 1) | 2.33 (2 · 3 · 2) | 3.67 (3 · 4 · 4) | 3.67 (3 · 4 · 4) |

On seed 3, A and B print the same lines, because a fixture of the case started the process.

## Strong and weak points

- **pytest.** Strong: seed 1 gives one server for the file, which `atexit` stops (3 of 3). Weak: seeds 2 and 3 print no line and exit 0, and the server is alive after the run (3 of 3).
- **oxitest.** Strong: seed 1 is clean (3 of 3); on seed 3, a box of a `ResourceWarning` names the test that took the fixture (3 of 3). Weak: seed 2 gives at most a `ResourceWarning` of `subprocess.py:1127` after the summary (3 of 3); each run exits 0, and the server is alive after it (3 of 3); a test with a warning drops out of "passed" (3 of 3).
- **A.** Strong: each seed with a fault gets a `[process-left-alive]` line under each case, exit 4, and no process alive after the run; the line names the command when it has one (3 of 3). Weak: on seeds 1 and 2, "the case left a process alive" sends the tester to test bodies that start nothing (3 of 3); on seed 1, the process is only "a fork of the case's process" (3 of 3).
- **B.** Strong: on seeds 1 and 2, "the load of tests/activesoup/test_forms.py" sends the tester to the file's top (3 of 3); seed 3 is as A. Weak: no line number (3 of 3), and no line says what to change (raters 1 and 2); on seed 1, the process is unnamed (3 of 3); no line says that each case loads the file and starts its own server, so 6 servers start for 5 cases (raters 1 and 2).

## Found, about the prototype or about `main`, and not about a form of this rating

- **A load that fails leaves its process alive, and no line says so** (rater 3; [`ratings/failed-load.out`](ratings/failed-load.out)). A `Popen` at a module's top whose handle nobody keeps gives a `ResourceWarning` as the module loads, so the module does not load, and each case is blocked. The server is alive after the run, a child of the user's systemd. After a load that failed, the prototype's zygote ends before it checks its children ([`forked.rs` L93-L97](../../crates/execution/src/forked.rs#L93-L97)).
- **The first zygote's load starts a process that no line names** (3 of 3): 6 Flask servers for 5 cases on seed 1. The first zygote ends it.
- **A warning as a case's inputs are built counts the case as blocked, with no line that says so, and its line says `a test expects a warning by warns`** (3 of 3). A test cannot expect a warning of its inputs' build. `main` at `f6947c74` does the same ([`ratings/fixture-warning.out`](ratings/fixture-warning.out)).
- **Importing requests at a module's top gives `[hook-replaced] the module replaced the warning filters as it loaded`**, so the port imports activesoup inside `warnings.catch_warnings()` ([`ports/candidate/NOTES.md`](ports/candidate/NOTES.md)).
- **`FORM.md` no longer matches the runner**: the output of a passing case shows, a line says `passed` and not `✓`, and the count names no seed and no slowest case (the porter and 3 of 3).
- **A run whose output goes through a pipe waits while a leaked child holds its stdout**, under oxitest and pytest (rater 1).

## How it ran

| what | where |
|---|---|
| the runner | purba: wheels of `e4b4a920` (A) and `6def83e9` (B), each built in a fresh clone ([`ratings/build-wheel.sh`](ratings/build-wheel.sh)); oxitest: a wheel of `731c2b3f`, built in a fresh clone by purba's maturin ([`ratings/build-oxitest.sh`](ratings/build-oxitest.sh)) |
| the rules | [`rules/FORM_A.md`](rules/FORM_A.md) and [`rules/FORM_B.md`](rules/FORM_B.md): `FORM_candidate.md` of [the rating of an async fixture at `a9ebee08`](https://github.com/kalonji-tools/purba/blob/a9ebee08/proto/1829/rules/FORM_candidate.md), with a section "Processes left alive"; the two differ in one example line |
| the ports | [`ports/`](ports): loguru's format file from the rating of an async fixture, and a port of activesoup's file by a fresh context for each of purba and oxitest ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md), [`ratings/build_porter.sh`](ratings/build_porter.sh)); A and B run the same purba port |
| the venv | CPython 3.12.14, pytest 9.2.0, loguru 0.8.0, activesoup 0.3.1, Flask 3.1.3 and requests 2.34.2, with each purba wheel in a venv of its own; the original and oxitest share one ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the seeds | in [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md); [`ratings/seedprobe.out`](ratings/seedprobe.out) shows seeds 1 and 2 on A and B before the raters ran |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh), [`ratings/leakcheck.txt`](ratings/leakcheck.txt); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |

Where the rating departs from the spec, or from what a porter wrote:

- **Each rater got a server port of its own**, 60123, 61123 or 62123, in each version and in its seeds, because the three ran at the same time. For raters 2 and 3, that changes the original's port too.
- **Rater 3 scored seed 2 as a `Popen` whose handle nobody keeps**, so the module did not load in A or B. With the handle kept, it would score A 3 and B 4.
- **The seven criteria got no score.** A and B run the same port, as the spec says.

## After the rating: what a server in each case costs

[`overhead/run.sh`](overhead/run.sh) times the purba port, whose `Samples` stock starts a server in each case, beside the original, whose fixture of the session starts one. It ran in the venv of wheel A, `e4b4a920`. [`overhead/overhead.out`](overhead/overhead.out) holds the run: for 5 cases, 5.26 s beside 1.23 s as activesoup has it. activesoup sleeps 1 s after a poll of its server that fails. With that sleep cut to 20 ms, the run took 0.45 s beside 0.29 s.
