## Findings of the prototype

The branch is [`proto/1828-async-details` at `033f656c`](https://github.com/kalonji-tools/purba/tree/033f656c/proto/1828). Its [README](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/README.md) lists each switch and how to run each probe.

The base is [the workers prototype](https://github.com/kalonji-tools/purba/issues/1812#issuecomment-8089245929) at `e169c440`, with the commits of [the prototype of an async test on a loop](https://github.com/kalonji-tools/purba/blob/991b5224/proto/1781/summary.md) replayed on it. So the workers, the time limit and the async test run together. It ran in one timebox, 11:04 to 11:27 UTC. Each probe ran the wheel of `8d4e9d23`, with CPython 3.13.13, on Linux. Over `e169c440`, it adds 278 lines to the crates and removes 30. It picks no shape of execution.

The first call of an async case opens a loop and one task on it. Rust sends each input, each method of a stock, the test and each undo to that task, in the order of its build ([`in_task`, L85](https://github.com/kalonji-tools/purba/blob/033f656c/crates/fixtures/src/proto_1781.py#L85)). The loop closes after the undo ([`close`, L131](https://github.com/kalonji-tools/purba/blob/033f656c/crates/fixtures/src/proto_1781.py#L131)).

### Q1: How long does a loop live?

- One loop for each case holds. 48 mixed tests gave the same screen at N=1, N=4 and N=16, in 9 of 9 runs, and all passed ([mixed-summary.txt L1-L9](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/grid/mixed-summary.txt#L1-L9)). They hold async tests, async fixtures, async stocks, sync tests and replays.
- An async case costs about 2.4 ms more than a sync case: 100 tests took 763 ms against 526 ms ([time-summary.txt L2-L4](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/grid/time-summary.txt#L2-L4)).
- That needs the zygote to compile the module of the task once, before it forks. Without it, the same 100 tests took 1,057 ms ([L13](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/grid/time-summary.txt#L13)).

### Q2: Which task runs what?

- One task holds for the build, the test and the undo. The async `sample` and `open` of a stock note their task. The test, `discard` and `restore` assert that they run in it, and each test passed ([stock.out L1-L2](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stock.out#L1-L2)). The async `checkpoint` and `fingerprint` run there too, and assert nothing.
- An async `fingerprint` still finds a stock that `restore` left changed ([stock-broken.out L3-L5](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stock-broken.out#L3-L5)).
- The tests of a future, a `ContextVar` and the same task pass, as in the first prototype ([task.out L1-L3](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/task.out#L1-L3)).
- **It breaks in a replay.** See "What breaks".

### Q3: When does the loop open?

- Late holds. The loop opens at the first call, after the case lists its descriptors. 4 of 4 later expectations passed, including one that awaits and one that reads the current task ([read.out L1-L5](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/read.out#L1-L5)).
- 100 async tests of 3 expectations took 1,801 ms. The first prototype took 2,430 ms ([time-summary.txt L5-L6](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/grid/time-summary.txt#L5-L6)).

### Q4: In which order does purba build the inputs?

- The order of the parameters holds, inside the task. An async fixture first and a sync one second were built in that order ([rows.out L1](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/rows.out#L1)). A sync fixture sees the test's running loop ([L2](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/rows.out#L2)).
- Each call in the task costs about 0.1 ms: 100 async tests of 3 sync inputs took 797 ms, against 763 ms with none ([time-summary.txt L4](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/grid/time-summary.txt#L4), [L10](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/grid/time-summary.txt#L10)).

### Q5: Where does sync meet async?

- Each of the five rows holds ([rows.out L3-L6](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/rows.out#L3-L6), [stock.out L1-L2](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stock.out#L1-L2)):
  - A sync test that names an async fixture is refused.
  - A sync fixture that names an async fixture, in an async test, is built.
  - A sync fixture that gives a coroutine is refused.
  - An async generator fixture is refused.
  - The async methods of a stock run in the test's task.
- A sync test that names a stock with async methods is refused as the stock opens ([stock.out L4](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stock.out#L4)).

### Q6: What does a tester read when a test opens its own loop?

- purba names the call and its line: `asyncio.run at test_rows.py:75 opens a loop inside the loop of the case: await the coroutine instead`. It does the same in a sync fixture, at line 41 ([rows.out L7-L9](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/rows.out#L7-L9)). The words are a draft, unrated.
- `loop.run_until_complete` inside the task keeps Python's words, with no line ([edge.out L2](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/edge.out#L2)).

### Q7: Which coroutines does the one-path rule hold?

- **Why `asyncio.run` escapes it.** A code joins the watch of a case only when its caller is a code of the case ([`paths.rs` L197](https://github.com/kalonji-tools/purba/blob/ed8820ae/crates/execution/src/paths.rs#L197), [L234](https://github.com/kalonji-tools/purba/blob/ed8820ae/crates/execution/src/paths.rs#L234)). A coroutine under `asyncio.run` starts beneath the frames of asyncio, so it never joins.
- The prototype walks past those frames to the first frame outside asyncio ([`paths.rs` L208-L223](https://github.com/kalonji-tools/purba/blob/033f656c/crates/execution/src/paths.rs#L208-L223)). Both forms then get `[second-path]`. Without the walk, only the awaited coroutine gets it ([onepath-on.out L1-L2](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/onepath-on.out#L1-L2), [onepath-off.out L1-L2](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/onepath-off.out#L1-L2)).
- Its cost is unmeasured. Runs of 20 tests of 2,000 coroutines show no cost, but the two runs report different verdicts ([onepath2000.txt L1-L2](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/onepath2000.txt#L1-L2)).
- A task that an async test creates still starts beneath those frames, then beneath the frames of the task's module, so it does not join.

### Q8: Can a tester pick the loop?

- `uvloop:new_event_loop` gave the verdicts of asyncio ([task-uvloop.out L1-L5](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/task-uvloop.out#L1-L5)). The mixed suite on uvloop at N=4 gave the screen of asyncio at N=1 (48 passed, [mixed-uvloop-n4.out L49](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/mixed-uvloop-n4.out#L49)).
- A name that does not import raises in each async test, and the frame names purba's module ([edge-badfactory.out L1-L4](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/edge-badfactory.out#L1-L4)). A dial would check it once, as the run starts.

### Q9: How does purba stop an async test?

- A cancel holds at both stops. At the time limit, the test raised `TimeLimit`, its `finally` ran, then the async `discard` ran ([stop-limit.out L1](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stop-limit.out#L1), [stop-limit.mark](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stop-limit.mark)).
- At an interrupt, the test was interrupted, its `finally` and `discard` ran, and no process was left ([stop-int.out](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stop-int.out), [stop-int.exit](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stop-int.exit), [stop-int.mark](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stop-int.mark)).
- At N=4, 4 of 4 cases were interrupted, 4 `finally` ran, and no process was left ([stop4-int-n4.out](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stop4-int-n4.out), [.exit](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stop4-int-n4.exit), [.mark](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stop4-int-n4.mark)).
- The probes send SIGTERM, since a background job of a script ignores SIGINT, and purba keeps the ignore.

### What breaks

- **An async undo in a replay.** A replay ends at its expectation, inside the test, and undoes its stocks there ([`Replays::end`, `forked.rs` L829-L842](https://github.com/kalonji-tools/purba/blob/033f656c/crates/execution/src/forked.rs#L829-L842)). The loop still runs, so no async method can be awaited. `Rows.restore` gives `purba cannot await Rows.restore at the end of a replay, inside the test` ([stock.out L6-L11](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stock.out#L6-L11)).
- A sync stock replays well ([L12](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stock.out#L12)).
- [A replay runs to the end of its test](https://github.com/kalonji-tools/purba/issues/1791) removes the cause: a judgement, unbuilt.

### What it does not show

- macOS, CPython 3.12 and 3.14, and a free-threaded build.
- The words of three refusals still say "yet" ([rows.out L3-L6](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/rows.out#L3-L6)).
- The frame of a `TimeLimit` names purba's module, not the tester's line ([stop-limit.out L2](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/stop-limit.out#L2)).
- A loop that the undo closes warns under `the undo of its stocks gave` ([task.out L4](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/raw/task.out#L4)).
- A stop that lands between two calls, such as during a reading, is dropped. The SIGKILL after the grace is unmeasured here.
- A task that the test leaves pending is cancelled with no line: [What does purba do with a task that a test started and did not await?](https://github.com/kalonji-tools/purba/issues/693)
