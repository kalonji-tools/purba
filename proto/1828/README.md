# proto/1828: the candidates of an async test's details, together

Throwaway. The base is the workers prototype (`proto/1812-joint` at `e169c440`), with the commits of the async test prototype (`proto/1781-async-test` at `991b5224`) replayed on it, `85230cb0` to `84b6f450`. Each probe ran the release wheel of `8d4e9d23` (sha256 `b40dbf9b…`) on Python 3.13.13, Linux. The crates of `main` at `ed8820ae` are the same as at `c1792f58`.

## How it runs

The first call of an async case opens a loop and one task on it ([`proto_1781.py`](../../crates/fixtures/src/proto_1781.py)). Rust sends each input, each method of a stock, the test and each undo to that task, in the order of its build, and closes the loop after the undo.

| switch | what it does |
|---|---|
| `PURBA_PROTO_ASYNC=1` | runs an `async def` test, and lets a stock have async methods |
| `PURBA_PROTO_CASES=N` | runs up to N cases of a module side by side |
| `PURBA_PROTO_LIMIT_MS` | the time limit of a case |
| `PURBA_PROTO_LOOP_FACTORY=module:callable` | the loop factory (Q8) |
| `PURBA_PROTO_ONE_PATH=1` | holds a coroutine under `asyncio.run` to the one-path rule (Q7) |
| `PURBA_PROTO_HOLD_TASK=1` | the zygote compiles the module of the task once, before it forks |

`scripts/probes.sh` runs the behaviour probes, `scripts/grid.sh` the grid and the times, and `scripts/gen.sh` writes the generated suites. Each output is under `raw/`.

## Each candidate

| | candidate | holds? | probe |
|---|---|---|---|
| Q1 | a loop for each case | yes | 48 mixed tests give the same screen at N=1, 4 and 16, 9 of 9 runs, all passed (`raw/grid/mixed-summary.txt`) |
| Q2 | one task builds, runs and undoes | yes, but not in a replay | the test, `discard` and `restore` assert that they run in the task of `sample` or `open`, and pass (`raw/stock.out`); a replay of a test with an async stock fails, see below |
| Q3 | the loop opens late | yes | 4 of 4 later expectations pass (`raw/read.out`) |
| Q4 | the order of the parameters, inside the task | yes | `test_order` and `test_sync_fixture_in_task` pass (`raw/rows.out`) |
| Q5 | the five rows | yes | rows a, c and d refuse, row b builds, row e runs in the task (`raw/rows.out`, `raw/stock.out`) |
| Q6 | purba names the `asyncio.run` call | yes | `asyncio.run at test_rows.py:75` in a test, `:41` in a sync fixture (`raw/rows.out`) |
| Q7 | the one-path rule holds `asyncio.run` too | yes | with the switch, both tests get `[second-path]`; without it, only the awaited one (`raw/onepath-on.out`, `raw/onepath-off.out`) |
| Q8 | a loop factory dial | yes | uvloop gives the verdicts of asyncio (`raw/task-uvloop.out`), and the mixed screen at N=4 (`raw/mixed-uvloop-n4.out`) |
| Q9 | cancel the task at a stop | yes | time limit and interrupt: the test's `finally` runs, then the async `discard`; at N=4, 4 of 4 interrupted; 0 processes left (`raw/stop-*.mark`, `raw/stop4-int-n4.*`) |

## What breaks

- **An async undo in a replay.** A replay ends at its expectation, inside the test ([`forked.rs`, `Replays::end`](../../crates/execution/src/forked.rs)), so the loop still runs when the undo starts. `Rows.restore` gives `purba cannot await Rows.restore at the end of a replay, inside the test` (`raw/stock.out`). A sync stock replays well. The task "A replay runs to the end of its test" removes the cause: a judgement, unbuilt.
- **Q7's cause.** A code joins the watch only when its caller is a code of the case ([`paths.rs` `started`](../../crates/execution/src/paths.rs)). A coroutine under `asyncio.run` starts beneath the frames of asyncio, so it never joins. The prototype walks past them. A task that an async test creates still starts beneath them, then beneath the frames of the helper, so it does not join.

## Time (100 tests, mean of 5)

| module | `main` | proto/1781 | proto/1828 |
|---|---|---|---|
| sync, 1 expectation | 520 ms | | 526 ms |
| sync, 3 sync inputs | 560 ms | | 574 ms |
| async, 1 expectation | | 982 ms | 763 ms (1,057 ms without the hold) |
| async, 3 expectations, 2 replays | | 2,430 ms | 1,801 ms |
| async, 3 sync inputs | | 1,010 ms | 797 ms |

An async case costs about 2.4 ms more than a sync case. Each call in the task costs about 0.1 ms. The mixed suite takes 1,281 ms at N=1, 916 ms at N=4 and 905 ms at N=16; its stocks run alone. The one-path walk shows no cost at 20 × 200 or 20 × 2,000 coroutines (`raw/grid/time-summary.txt`, `raw/onepath2000.txt`), but the two runs report different verdicts, so its cost is unmeasured.

## What it does not show

- macOS, Python 3.12 and 3.14, and a free-threaded build.
- The words of rows a, c and d, and of a sync test that names an async stock, still say "yet".
- The frame of a `TimeLimit` and of a bad loop factory names purba's helper, not the tester's line (`raw/stop-limit.out`, `raw/edge-badfactory.out`).
- A loop that the undo closes warns under `the undo of its stocks gave` (`raw/task.out`).
- `loop.run_until_complete` inside the task keeps Python's words, with no line (`raw/edge.out`).
- A stop that lands between two calls, such as during a reading, is dropped; the SIGKILL after the grace is unmeasured here.
- A task that the test leaves pending is cancelled with no line: "What does purba do with a task that a test started and did not await?".
- An interrupt probe sends SIGTERM, since a background job of a script ignores SIGINT, and purba keeps the ignore.
