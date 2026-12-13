# The blind rating of a line that names the case that left a process alive. Never merge.

Three raters, each in a fresh context, scored the form with and without the check of a process that a case leaves alive, beside pytest and oxitest.
The form with the check runs `run.py` and `FORM.md` of this folder's parent. The form without it runs those files at `e3fdfd67`. The two hold the same ported files.
Each rater seeded three leaks in each version, as [the prompt](ratings/RATER_PROMPT.md) says: a fixture that starts a second server and stops it nowhere, a stop of activesoup's server that does nothing, and a test that starts a daemon.

**A round compares only with itself.**

## The scores

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| criterion | pytest | oxitest | the form with the check | the form without it |
|---|--:|--:|--:|--:|
| **8, what the line tells** | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 1.00 (1 · 1 · 1) |

## The strong and the weak points of each version

A ✓ marks a claim that a fresh run confirmed, in fresh copies of rater 1's seeded folders, each with a `TMPDIR` of its own ([`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/redteam.txt`](ratings/redteam.txt)).

**The form with the check:**

- Strong: each seed prints a line under the test that left the process, the count line adds `· N project errors`, and the run exits 1 ✓ (3 of 3).
- Strong: the runner ends each process, so nothing outlives the run ✓ (3 of 3).
- Strong: it sees the daemon, which left the session of its parent, and names its whole command ✓ (3 of 3).
- Weak: a `multiprocessing.Process` is only "a fork of the case's process". The line names no port, no fixture and no line of the source (3 of 3).
- Weak: no line says what to change (3 of 3). `FORM.md` does not say that a fixture with no undo cannot stop a process, or that a stock's `discard` can (rater 2).
- Weak: when `discard` does not stop the server, the line falls on each of the five tests that take the stock. It names neither the stock nor `discard` (3 of 3).

**The form without the check:**

- Strong: none on this criterion (3 of 3).
- Weak: each seed passes with exit 0, and each leaked process outlives the run ✓ (3 of 3).
- Weak: when `discard` does not stop the server, cases 2 to 5 pass against the server of case 1. Only their lost times show it (3 of 3).

**pytest:**

- Strong: with seeds 1 and 2 the run does not end ✓, so a job with a time limit fails, and does not pass (3 of 3).
- Weak: no line names the test, the fixture or the port, and seeds 1 and 2 print the same lines (3 of 3). A Ctrl-C prints the join in `multiprocessing`'s exit function, and names no test (3 of 3).
- Weak: the daemon of seed 3 passes with exit 0 and outlives the run ✓ (3 of 3).

**oxitest:**

- Strong: with seed 1, Flask's own banner shows the second port, though no test owns the line (3 of 3).
- Weak: as pytest, seeds 1 and 2 do not end ✓, and the daemon of seed 3 passes with exit 0 and outlives the run ✓ (3 of 3).
- Weak: `-vv` prints no name of a test (raters 1 and 2). A line of the fixture's own start-up wait prints after the count, in each run (3 of 3).

## Faults of this runner and this kit, not of the line

No fresh run checked these, unless marked.

- The line of the check carries `⚠`, which `FORM.md` L234 calls "a report, which never changes the verdict", yet the run exits 1 ✓ (3 of 3).
- The form takes a fixture with no undo that starts a process, and says nothing before the run (rater 2).
- `discard` does not run when `sample()` raises, so the porter stopped the server in `sample()` itself ([`benchmark/form/NOTES.md`](benchmark/form/NOTES.md)).
- `pgrep` with a word of the seed cannot find a server that a `multiprocessing.Process` runs: it carries the runner's own command line (rater 2). That is also why the line says only "a fork of the case's process".
- The hang of pytest and oxitest comes from the join of each child that is not a daemon, at the exit of the process (3 of 3). No rater ran a server with `daemon=True`.

## What this kit chose

- **The notes of the form's port drop three mentions of the check** ([`benchmark/form/NOTES.md`](benchmark/form/NOTES.md)): a rule, the line of a probe, and a surprise. The two ports of the form share the notes, and the form without the check has no such line.
- **Each rater's copy of activesoup's server listens on a port of its own,** 60131, 60132 or 60133, in place of 60123, and seed 1 on that port plus 100. Three raters ran at once.
- **The check runs after the undo of each stock, and before the runner removes the case's temporary directory.** This runner ends a case by `os._exit(0)`, so no `atexit` function runs. On `main`, a case that leaves a `multiprocessing.Process` that is not a daemon never reaches the check ([the probe](https://github.com/kalonji-tools/purba/issues/1495#issuecomment-7673968601)).
- **Only Linux ran.** The case's process is a subreaper there. Elsewhere, the check sees nothing.
- **The ports reuse loguru's ports of [the 1438 rating](../rating-1438/benchmark),** and add activesoup's [`tests/test_forms.py`](https://github.com/jelford/activesoup/blob/3ae6c8301222824bb4fed151e8ca77ebebbbac66/tests/test_forms.py) at `3ae6c830`, with the three pages that it reads. Each version passes 25 and leaves no process alive, and the form's port does so under both runners.

## How it ran

| what | where |
|---|---|
| the form with the check | `run.py`, `cases.py` and `FORM.md` of this folder's parent at this commit |
| the form without it | `run.py` and `FORM.md` at `e3fdfd67`, and `cases.py` of this commit, which `e3fdfd67` holds unchanged |
| the venv | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, Flask 3.1.3, activesoup 0.3.1 at `3ae6c830` ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)); pyright and ty through `uvx` |
| the originals and the ports | [`benchmark/`](benchmark); the porters' prompts in [`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md), their folders from [`ratings/build_porter.sh`](ratings/build_porter.sh) |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probe | [`ratings/redteam.sh`](ratings/redteam.sh) after the raters |
