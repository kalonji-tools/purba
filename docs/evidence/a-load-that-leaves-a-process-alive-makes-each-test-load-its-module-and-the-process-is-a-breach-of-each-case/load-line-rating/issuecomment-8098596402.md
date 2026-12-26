## Findings

The rating is on [`proto/1838-load-line-rating` at `6dae4f4f`](https://github.com/kalonji-tools/purba/tree/6dae4f4f/proto/1838), and its [`README.md`](https://github.com/kalonji-tools/purba/blob/6dae4f4f/proto/1838/README.md) holds the whole report. Three raters, each in a fresh context, scored four versions of activesoup's `tests/test_forms.py` at `3ae6c830` on criterion 8, "what the line tells", for three seeds. The two purba versions run one port under "each test loads its module", and differ only in the words of the line of a process that the load started:

- **A**: `the case left a process alive (pid …: …), which is ended`, a wheel of `e4b4a920`.
- **B**: `the load of tests/activesoup/test_forms.py left a process alive in the case (pid …: …), which is ended`, a wheel of `6def83e9`.

**A round compares only with itself.**

### Scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`means.txt`](https://github.com/kalonji-tools/purba/blob/6dae4f4f/proto/1838/ratings/means.txt)).

| criterion 8, by seed | pytest | oxitest | A | B |
|---|--:|--:|--:|--:|
| 1. the server starts at the module's top | no fault (3 of 3) | no fault (3 of 3) | 2.00 (2 · 2 · 2) | 3.00 (3 · 3 · 3) |
| 2. a `Popen` at the module's top, never ended | 1.00 (1 · 1 · 1) | 1.67 (2 · 2 · 1) | 3.00 (3 · 3 · 3) | 3.67 (4 · 4 · 3) |
| 3. a fixture starts a server, and nothing ends it | 1.00 (1 · 1 · 1) | 2.33 (2 · 3 · 2) | 3.67 (3 · 4 · 4) | 3.67 (3 · 4 · 4) |

On seed 3, A and B print the same lines, because a fixture of the case started the process. Rater 3 scored seed 2 as a `Popen` whose handle nobody keeps, so the module did not load in A or B; with the handle kept, it would score A 3 and B 4 ([`rater3_scores.md`](https://github.com/kalonji-tools/purba/blob/6dae4f4f/proto/1838/ratings/rater3_scores.md)).

### Strong and weak points

- **pytest.** Strong: seed 1 gives one server for the file, which `atexit` stops (3 of 3). Weak: seeds 2 and 3 print no line and exit 0, and the server is alive after the run (3 of 3).
- **oxitest.** Strong: seed 1 is clean, and on seed 3 a box of a `ResourceWarning` names the test (3 of 3). Weak: seed 2 gives at most a `ResourceWarning` of `subprocess.py:1127` after the summary; each run exits 0, and the server is alive after it (3 of 3).
- **A.** Strong: each seed with a fault gets a line under each case, exit 4, and no process alive after the run; the line names the command when it has one (3 of 3). Weak: on seeds 1 and 2, "the case left a process alive" sends the tester to test bodies that start nothing (3 of 3).
- **B.** Strong: on seeds 1 and 2, "the load of tests/activesoup/test_forms.py" sends the tester to the file's top (3 of 3). Weak: no line number (3 of 3), and no line says what to change (raters 1 and 2); on seed 1 the process is only "a fork of the case's process" (3 of 3); no line says that each case starts its own server, 6 for 5 cases (raters 1 and 2).

### Found, and not about a form of this rating

- **A load that fails leaves its process alive, and no line says so** ([`failed-load.out`](https://github.com/kalonji-tools/purba/blob/6dae4f4f/proto/1838/ratings/failed-load.out)). A `Popen` at the module's top whose handle nobody keeps gives a `ResourceWarning` as the module loads, so each case is blocked, and the server outlives the run. After a load that failed, the prototype's zygote ends before it checks its children ([`forked.rs` L93-L97](https://github.com/kalonji-tools/purba/blob/6dae4f4f/crates/execution/src/forked.rs#L93-L97)).
- **A warning as a case's inputs are built counts the case as blocked, with no line that says so, and its line says `a test expects a warning by warns`.** `main` at `f6947c74` does the same ([`fixture-warning.out`](https://github.com/kalonji-tools/purba/blob/6dae4f4f/proto/1838/ratings/fixture-warning.out)).
- **Importing requests at a module's top gives `[hook-replaced] the module replaced the warning filters as it loaded`** ([the purba port's notes, L14](https://github.com/kalonji-tools/purba/blob/6dae4f4f/proto/1838/ports/candidate/NOTES.md?plain=1#L14)).

