## Resolved

**Each rater gave each version the same score on criterion 8, what the line tells. The form with the check holds 4.00, pytest and oxitest hold 2.00, and the form without the check holds 1.00.** In the form with the check, the runner lists each process that a case left alive, after the undo of each stock. It names each one under the case, as a project error that keeps the case's outcome, and then ends it. The form without the check is the runner at `e3fdfd67`.

The rating is [`proto/1487-process-left-alive` at `b87d472b`](https://github.com/kalonji-tools/purba/tree/b87d472b/prototypes/1015-form/rating-1495): [the prompt](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/rating-1495/ratings/RATER_PROMPT.md), [the ported tests](https://github.com/kalonji-tools/purba/tree/b87d472b/prototypes/1015-form/rating-1495/benchmark), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/rating-1495/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/rating-1495/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/rating-1495/ratings/rater3_scores.md). The second real test is activesoup's `tests/test_forms.py` at `3ae6c830`. Its fixture `localwebserver` runs a Flask server in a `multiprocessing.Process`.

A round compares only with itself.

5 is best. Each cell is the mean of the three raters, then each rater's score.

| criterion | pytest | oxitest | the form with the check | the form without it |
|---|--:|--:|--:|--:|
| **8. what the line tells** | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 1.00 (1 · 1 · 1) |

What each version printed for each seed, confirmed by [a fresh run of rater 1's seeded copies](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/rating-1495/ratings/redteam.txt), under `timeout 30`:

| seed | the form with the check | pytest and oxitest | the form without it |
|---|---|---|---|
| 1. a fixture starts a second server, and nothing stops it | `⚠ [process-left-alive] the case left a process alive (pid N: a fork of the case's process), which is ended` under the test, `· 1 project error`, exit 1 | `25 passed`, and the run does not end | `25 passed`, exit 0, and the server outlives the run |
| 2. the stop of activesoup's server does nothing | the same line under each of the 5 tests, `· 5 project errors`, exit 1 | `25 passed`, and the run does not end | `25 passed`, exit 0, and a server outlives the run |
| 3. a test starts a daemon | `⚠ [process-left-alive] the case left a process alive (pid N: python -c import os, time if os.fork(): os._exit(0) os.setsid() time.sleep(600) r1seed3), which is ended`, exit 1 | `25 passed`, exit 0, and the daemon outlives the run | `25 passed`, exit 0, and the daemon outlives the run |

The strong and the weak points, as the raters wrote them:

- **the form with the check**: each seed prints a line under the test that left the process, a count of project errors and exit 1, and nothing outlives the run (3 of 3). It names the whole command of the daemon (3 of 3). A `multiprocessing.Process` is only "a fork of the case's process", with no port and no fixture, and no line says what to change (3 of 3). When the stop does nothing, the line falls on each of the five tests, and names neither the stock nor `discard` (3 of 3).
- **the form without it**: nothing on this criterion (3 of 3). On seed 2, cases 2 to 5 pass against the server of case 1, and only their lost times show it (3 of 3).
- **pytest**: with seeds 1 and 2 the run does not end, so a job with a time limit fails (3 of 3). No line names the test, the fixture or the port, and seeds 1 and 2 print the same lines (3 of 3). A Ctrl-C prints the join in the exit function of `multiprocessing`, and names no test (3 of 3).
- **oxitest**: as pytest. With seed 1, Flask's own banner shows the second port, though no test owns it (3 of 3). `-vv` prints no name of a test (raters 1 and 2).

Faults of the runner and the kit, not of the line. The line carries `⚠`, which `FORM.md` calls "a report, which never changes the verdict", yet the run exits 1 (3 of 3). The form takes a fixture with no undo that starts a process, and says nothing before the run (rater 2). `discard` does not run when `sample()` raises (the porter). The hang of pytest and oxitest comes from the join of each child that is not a daemon, at the exit of the process. On `main`, the same join keeps such a case from reaching the check ([the probe](https://github.com/kalonji-tools/purba/issues/1495#issuecomment-7673968601)). [The README](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/rating-1495/README.md) lists each fault, with the raters who named it, and what the kit chose: the notes of the form's port drop three mentions of the check, each rater's server listens on a port of its own, and only Linux ran.

Unchecked: one porter ported each form, each rater ran each seed once, and macOS did not run.

## What comes next

[Does purba see a process that a case leaves alive?](https://github.com/kalonji-tools/purba/issues/1487) decides. Its candidate holds 4.00, beside 2.00 for pytest and oxitest. The weak points ask for the words of the line: how it names a fork, and whether it names the stock when `discard` leaves the process. Where the check runs on `main`, before or after `atexit`, stays open there ([the status comment](https://github.com/kalonji-tools/purba/issues/1487#issuecomment-7673975214)).

Assisted-by: Claude:claude-opus-5-5
