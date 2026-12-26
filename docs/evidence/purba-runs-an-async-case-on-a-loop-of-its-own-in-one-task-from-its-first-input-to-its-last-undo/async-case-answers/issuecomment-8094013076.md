## The answers of the grilling

The person answered in three rounds on 2026-12-26, with "agree" to each. Round 1 asked ten questions and put a candidate on each. [Do the candidates of an async test's details hold, with async fixtures and stocks?](https://github.com/kalonji-tools/purba/issues/1828) built the candidates, and round 2 decided what it held. [How do raters who know nothing of the design score an async fixture, and the lines where sync code meets async code?](https://github.com/kalonji-tools/purba/issues/1829) rated the forms and the lines, and round 3 decided them.

| | the decision | weighed and not chosen | where it lands |
|---|---|---|---|
| D1 | One asyncio loop runs each async case. The first call of the case opens it, after the case lists its descriptors, and it closes after the last undo. | a loop for each module, which the zygote holds; a loop for the run | the record of this issue |
| D2 | One task runs each call of the case: each async input, each method of a stock, the test and each undo. | a task for each phase; a loop for each phase | the record |
| D3 | The loop opens after the descriptors, so the case reads each later expectation by replay. | open the loop before the descriptors, so that a fork reads each later expectation | the record |
| D4 | The inputs build in the order of the test's parameters, inside the task. | build each sync input before the loop opens | the record |
| D5 | At an interrupt and at the time limit, purba cancels the test's task. When a stop lands between two calls, the next call does not start. | raise from the handler, inside the loop | the record; the limit and the lines of a stop go to [How long may a test run, who sets the limit, and what does purba print and undo when it stops a test?](https://github.com/kalonji-tools/purba/issues/1822) |
| D6 | The zygote compiles purba's module of the task before it forks. | compile it in each case | the record |
| D7 | purba refuses no async stock in a replay. The build waits until a replay runs to the end of its test, and so can await the async undo of a stock. | refuse an async stock in a replay | [A replay runs to the end of its test](https://github.com/kalonji-tools/purba/issues/1791) |
| D8 | The one-path rule holds each coroutine that the test runs: one that it awaits, one under `asyncio.run`, and one in a task that it creates. | a coroutine that the test awaits, and one under `asyncio.run`, only | the record |
| D9 | The loop is asyncio's, and purba reads no setting for it. A test that needs uvloop or trio runs its own loop in a sync test. | a setting that names a loop factory, such as `uvloop:new_event_loop`, which round 1 put as the candidate; a setting that names a backend, such as trio | the record |
| D10 | An async fixture and an async method of a stock run in the test's task. In an async test, a sync fixture may name an async fixture. purba refuses a sync test that names an async fixture or a stock with an async method, a sync fixture that gives a coroutine, and an async generator fixture. | build an async fixture for a sync test, on a loop of its own | the record |
| D11 | The lines that the raters scored. A line names `asyncio.run` or `loop.run_until_complete`, with its file and line, and says to await the coroutine. The four refusals drop "yet". | Python's own words | the record |
| D12 | The answer picks the candidate below pytest's mean on criterion 3. No loss on that criterion comes from an async form (a judgement). | rate again once a replay runs to the end of its test | the record |
| D13 | An async fixture builds in the test's task, on the loop of its case. So the risk that it leaves its loop or its task goes (a judgement). A task that the test leaves pending stays with [What does purba do with a task that a test started and did not await?](https://github.com/kalonji-tools/purba/issues/693). | | [The line of execution links its records, and execution leaves the order of design](https://github.com/kalonji-tools/purba/issues/1792) rewrites the risk |
| D14 | The build lifts the refusal of an `async def` test, of an async fixture and of a stock's async method. It waits for the talk of the shape of execution and for D7. | | Not yet specified, on the map |
| D15 | This issue closes through a pull request of its record, as the issues of the workers, of an async test and of the time limit did. | | this issue |

### The probe of D8

It ran a release wheel of `proto/1828-async-details` at [`033f656c`](https://github.com/kalonji-tools/purba/tree/033f656c), on CPython 3.13.13, with the async test and the walk of the one-path rule switched on. In a copy of the file below, it ran `env PYTHONPATH=. PURBA_PROTO_ASYNC=1 PURBA_PROTO_ONE_PATH=1 purba test_onepath.py`, as `run` in [`probes.sh` L11-L19](https://github.com/kalonji-tools/purba/blob/033f656c/proto/1828/scripts/probes.sh#L11-L19) runs a probe.

```python
import asyncio


async def pick(flag: bool) -> int:
    if flag:
        return 1
    return 2


def test_sync_own_loop() -> None:
    got = asyncio.run(pick(True))
    assert got == 1


async def test_async_awaits() -> None:
    got = await pick(True)
    assert got == 1


async def test_async_gather() -> None:
    got = await asyncio.gather(pick(True))
    assert got == [1]


async def test_async_create_task() -> None:
    t = asyncio.get_running_loop().create_task(pick(True))
    got = await t
    assert got == 1


async def test_async_taskgroup() -> None:
    async with asyncio.TaskGroup() as tg:
        t = tg.create_task(pick(True))
    assert t.result() == 1


async def gather_one() -> int:
    return (await asyncio.gather(pick(True)))[0]


def test_sync_gather() -> None:
    got = asyncio.run(gather_one())
    assert got == 1
```

```text
test_onepath.py::test_sync_own_loop project error: [second-path] line 11 reaches line 5 of pick, which went one way only, and the lines before the first expectation take one path; [second-path] line 11 reaches line 7 of pick, which did not run, and the lines before the first expectation take one path
test_onepath.py::test_async_awaits project error: [second-path] line 16 reaches line 5 of pick, which went one way only, and the lines before the first expectation take one path; [second-path] line 16 reaches line 7 of pick, which did not run, and the lines before the first expectation take one path
test_onepath.py::test_async_gather passed
test_onepath.py::test_async_create_task passed
test_onepath.py::test_async_taskgroup passed
test_onepath.py::test_sync_gather project error: [second-path] line 42 reaches line 5 of pick, which went one way only, and the lines before the first expectation take one path; [second-path] line 42 reaches line 7 of pick, which did not run, and the lines before the first expectation take one path
6 cases: 3 passed, 3 blocked; 3 project errors
rerun 3 blocked: purba @.purba/failed.q
exit 4
```

A task that an async test creates by `gather`, `create_task` or a `TaskGroup` passes, so the rule misses it. A task under `asyncio.run` in a sync test gets `[second-path]`, at the line of the `asyncio.run`.
