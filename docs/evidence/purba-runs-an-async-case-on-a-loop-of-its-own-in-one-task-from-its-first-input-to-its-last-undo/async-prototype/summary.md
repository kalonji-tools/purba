# proto/1781: an async test on a loop

Throwaway. The code is commit `396b7605` on this branch; its release wheel ran each probe (`raw/machine.txt`). `main` is the release wheel of `c1792f58`, and execution, fixtures, selection, assertion and kit are the same on `ec981eba`.

`crates/fixtures/src/proto_1781.py` runs the test. `PURBA_PROTO_TASK` picks `one` (each async input and the test in one task), `phase` (a task for each top-level input, then one for the test, on one loop) or `loop` (a loop for each). `PURBA_PROTO_LOOP=early` opens the loop before purba lists the case's descriptors. `PURBA_PROTO_FACTORY=uvloop` uses uvloop 0.24.0.

## The task (`scripts/probes.sh`, `raw/probes/task-*`)

| test | one | phase | loop | uvloop, one |
|---|---|---|---|---|
| a future the fixture made, awaited | passed | passed | raised: attached to a different loop | passed |
| a `ContextVar` the fixture set | passed | passed | failed: reading 0 | passed |
| the fixture's task is the test's | passed | failed | failed | passed |
| a server task the fixture started | its socket unclosed: `[unexpected-warning]` | the same | raised: ConnectionRefusedError | the same |
| a 50 ms deadline the fixture entered, a 200 ms test | raised: CancelledError | passed | passed | raised: CancelledError |

## Later expectations (`raw/probes/read-*`, with a log of each run of a test)

| test | loop opens late (default) | loop opens early |
|---|---|---|
| three plain expectations | passed, 3 runs: the case and 2 replays | passed, 1 run: reader forks |
| a later `assert await asyncio.sleep(0.001, 8) == 8` | passed, 2 runs | `[readings-differ]` … raises when read alone |
| a later `assert isinstance(asyncio.current_task(), asyncio.Task)` | passed, 2 runs | `[readings-differ]` … raises when read alone |
| a sync test of three | passed, 1 run | passed, 1 run |

## Beside an async fixture (`raw/probes/sync-*`)

- A sync test that names an async fixture keeps today's refusal: `seven at test_sync.py:6, the fixture of n, is async, and purba runs no async fixture yet: make seven a sync function`.
- A sync fixture that names an async fixture: the prototype refuses it, since it builds each sync input before the loop opens.
- A sync fixture that gives a coroutine, in an async test: the prototype awaits it, and the test passed.
- A task the test left pending: the test passed, and nothing names the task.
- A task the test left that raised: the test passed, and stderr got `Task exception was never retrieved`.
- An async generator fixture keeps the refusal `is async`.
- The order of the build (`suites/order`, `raw/probes/order-proto.*`): the test names an async fixture first and a sync one second, and the reading is `['second, sync', 'first, async']`. The prototype builds each sync input before the loop opens, so it breaks the order of the test's parameters.

## Interrupt (`scripts/interrupt.sh`, `raw/interrupt/`)

SIGINT to the group 1 s into an async test of 3 s: `test_0 interrupted`, `1 unreached`, exit 130, 70 ms to the end, no process left.

## Time (`scripts/time.sh`, `raw/time/`, 100 tests, mean of 5)

| module | main | prototype |
|---|---|---|
| sync, 1 expectation | 276 ms | 286 ms |
| sync, 3 expectations | 568 ms | 556 ms |
| async, 1 expectation, module imports asyncio | | 506 ms |
| async, 1 expectation, module imports nothing | | 3,178 ms |
| async, 3 expectations, loop late: 2 replays | | 1,270 ms |
| async, 3 expectations, loop early: 2 reader forks | | 792 ms |

A case of the prototype also compiles `proto_1781.py` once in its own process, so part of the 2.3 ms an async case adds is the prototype's (unmeasured apart).
