"""What the record of a task left does not say."""

import asyncio
import contextvars

KEPT: set[object] = set()


async def boom() -> None:
    raise RuntimeError("the flush failed")


async def hangs() -> None:
    await asyncio.sleep(30)


# A right test of the loop's own handler: the app reports each task that failed.
async def test_own_handler() -> None:
    seen: list[str] = []
    asyncio.get_running_loop().set_exception_handler(lambda _, got: seen.append(got["message"]))
    asyncio.create_task(boom())
    await asyncio.sleep(0.01)
    assert seen == ["Task exception was never retrieved"]


# A task that a global keeps, which asyncio reports only as the process ends.
async def test_kept_raises() -> None:
    KEPT.add(asyncio.create_task(boom()))
    await asyncio.sleep(0.01)
    got = len(KEPT)
    assert got == 1


# A done callback that reads the exception, as asyncio's documentation advises.
async def test_callback_reads() -> None:
    seen: list[str] = []
    task = asyncio.create_task(boom())
    task.add_done_callback(lambda done: seen.append(str(done.exception())))
    await asyncio.sleep(0.01)
    assert seen == ["the flush failed"]


async def test_eager() -> None:
    asyncio.get_running_loop().set_task_factory(asyncio.eager_task_factory)
    task = asyncio.create_task(hangs())
    await asyncio.sleep(0)
    got = task.done()
    assert got is False


async def test_direct() -> None:
    task = asyncio.Task(hangs(), loop=asyncio.get_running_loop())
    await asyncio.sleep(0)
    got = task.done()
    assert got is False


async def test_empty_context() -> None:
    task = asyncio.create_task(hangs(), context=contextvars.Context())
    await asyncio.sleep(0)
    got = task.done()
    assert got is False


# Each later expectation runs the test again.
async def test_three() -> None:
    task = asyncio.create_task(hangs())
    await asyncio.sleep(0)
    got = task.done()
    assert got is False
    assert task.cancelled() is False
    assert task.cancelling() == 0


async def test_three_raised() -> None:
    asyncio.create_task(boom())
    await asyncio.sleep(0.01)
    got = [1, 2, 3]
    assert got[0] == 1
    assert got[1] == 2
    assert got[2] == 3


async def test_two_tasks() -> None:
    first = asyncio.create_task(hangs())
    second = asyncio.ensure_future(asyncio.sleep(30))
    await asyncio.sleep(0)
    got = [first.done(), second.done()]
    assert got == [False, False]


async def test_fails_and_leaves() -> None:
    task = asyncio.create_task(hangs())
    await asyncio.sleep(0)
    got = task.done()
    assert got is True


async def test_raises_and_leaves() -> None:
    asyncio.create_task(hangs())
    await asyncio.sleep(0)
    got = int("x")
    assert got == 1


# asyncio keeps no strong reference, so CPython can drop a pending task.
async def waits_on_itself() -> None:
    await asyncio.get_running_loop().create_future()


async def test_dropped() -> None:
    import gc

    asyncio.create_task(waits_on_itself())
    await asyncio.sleep(0)
    got = gc.collect() > 0
    assert got is True


# gather with a raise leaves its other children.
async def test_gather_leaves() -> None:
    try:
        await asyncio.gather(boom(), hangs())
    except RuntimeError as err:
        got = str(err)
    assert got == "the flush failed"


# The timeout of a shield leaves the inner task.
async def test_shield_leaves() -> None:
    got = None
    try:
        await asyncio.wait_for(asyncio.shield(hangs()), 0.01)
    except TimeoutError as err:
        got = type(err).__name__
    assert got == "TimeoutError"


async def rows():
    try:
        yield 1
        yield 2
    finally:
        await asyncio.sleep(0)


# An async generator that a `break` left: asyncio starts a task for its aclose().
async def test_breaks_from_rows() -> None:
    got = []
    async for row in rows():
        got.append(row)
        break
    assert got == [1]
