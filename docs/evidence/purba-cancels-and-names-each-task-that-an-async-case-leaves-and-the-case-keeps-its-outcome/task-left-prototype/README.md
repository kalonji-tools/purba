# proto/693: what the end of a case does with a task it left

Throwaway. The base is `proto/1829-async-fixture-rating` at `a9ebee08`, whose wheel runs each async case on a loop of its own, in one task. `92fda7ba` adds the switch `PURBA_PROTO_STRAY`, read by `crates/fixtures/src/proto_1781.py`:

- `cancel`: the base. Closing the loop cancels each task left, and nothing is said.
- `wait`: the end waits for each task left, as a task group does.
- `breach`: the end cancels each task left, waits at most 100 ms, as the check of a child does, and names each one. The case keeps its outcome, and each line is a project error under the case.

In `wait` and `breach`, a task that raised and that nothing read gets `[task-raised]`. The end tells such a task by `_log_traceback`, a private attribute of CPython.

## How it ran

A release wheel of `92fda7ba`, built in a fresh clone by [`../1829/ratings/build-wheel.sh`](../1829/ratings/build-wheel.sh), in a venv of CPython 3.12.15.

- `V=<venv> ./run.sh` runs [`suite/test_stray.py`](suite/test_stray.py) in each mode, with S4 and without it, then S8 20 times in each mode. Output: `raw/<mode>.*`, `raw/<mode>-no-s4.*`, `raw/race/`, `raw/race-<mode>.txt`.
- `V=<venv> ./cost.sh` times 200 async cases that start no task, 5 runs in each of `cancel` and `breach`. Output: [`raw/cost.txt`](raw/cost.txt).

## What it showed

| scenario | `cancel` | `wait` | `breach` |
|---|---|---|---|
| S1 pending, would raise later | passed | `[task-raised]` after the wait | `[task-left-pending]`, cancelled |
| S2 raised, nothing read it | passed; CPython's traceback on stderr names no test | `[task-raised]` | `[task-raised]` |
| S3 ended, never awaited | passed | passed | passed |
| S4 swallows each cancel | the run hangs | the run hangs | `[task-left-pending]`, did not end when cancelled |
| S5 raises when cancelled | passed; CPython's traceback on stderr | `[task-raised]` after the wait | `[task-left-pending]`, cancelled, and it raised |
| S6 the task of a fixture, which never ends | passed | the run hangs | `[task-left-pending]`, cancelled |
| S7 a sync test whose `asyncio.run` leaves a task | `[second-path]` | `[second-path]` | `[second-path]` |
| S8 the task ends near the end of the test, 20 runs | 20 passed; the traceback on stderr in 11 | 20 `[task-raised]` | 20 project errors: 16 `[task-raised]`, 4 `[task-left-pending]` |
| S9 a task that the test awaits | passed | passed | passed |
| S10 a task whose raise the test reads | passed | passed | passed |

200 async cases that start no task took 703 ms in `cancel` and 689 ms in `breach`, the mean of 5 runs each.

## Two checks

`f9fc1fb1` and `c6170835` add the switch `PURBA_PROTO_STRAY_CHECKS`, read under `breach`:

- `one`: the end looks for tasks left only after the undo of the stocks.
- `two`, the default: the case's task also cancels each task that the test started and left pending, in the step where the test returns, before the loop runs any of them. The test's call names them; the end names what is left after the undo.

The lines keep the words of `b8d80349`, which the blind rating scored.

A release wheel of `c6170835`, in a venv of CPython 3.12.15 with cashews 7.6.0.

- `V=<venv> ./checks.sh` runs the suite with S4 left out, under each switch. Output: `raw/checks-<one|two>.*`.
- `V=<venv> ./realsuite.sh` runs cashews' `test_add_prefix.py`, as [the rating of an async fixture](../1829/ports/candidate) ported it, with no seed and with seed 1a of [the rating of the line of a task left](https://github.com/kalonji-tools/purba/blob/260da738/proto/1845/ratings/seedprobe.sh): a test starts `cache.set` and never awaits it. Output: [`raw/realsuite.out`](raw/realsuite.out).
- `V=<venv> ./cost2.sh` times the 200 cases of `cost.sh`, 5 runs under each switch. Output: [`raw/cost2.out`](raw/cost2.out).

| scenario | `one` | `two` |
|---|---|---|
| S1, S2, S5, S6 and S8 | the same line in each | the same line in each |
| S12 a task of the test that ends in the undo of a stock | passed | `[task-left-pending]`, cancelled |
| S13 a task of the test that the undo of a stock stops | passed | `[task-left-pending]`, cancelled |
| cashews, no seed | 16 passed | 16 passed |
| cashews, seed 1a | 16 passed | 2 `[task-left-pending]`: the two cases of the test, on its two backends |

S13 is the cost of `two`: a task that the test leaves for a stock's undo to end is named.

The 200 cases took 690 ms under `one` and 708 ms under `two`, the mean of 5 runs each; the runs spread from 665 to 754 ms.
