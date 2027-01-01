import asyncio
import contextlib
from collections.abc import AsyncIterator

from purba import use


async def picks(first: bool) -> int:
    if first:
        return 1
    return 2


async def asks(first: bool) -> int:
    return await picks(first)


@contextlib.asynccontextmanager
async def opened(first: bool) -> AsyncIterator[int]:
    if first:
        await asyncio.sleep(0)
    yield 1


async def numbers(first: bool) -> AsyncIterator[int]:
    if first:
        yield 1
    yield 2


async def test_await() -> None:
    got = await picks(True)
    assert got == 1


async def test_await_of_an_await() -> None:
    got = await asks(True)
    assert got == 1


async def test_task() -> None:
    got = await asyncio.create_task(picks(True))
    assert got == 1


async def test_group() -> None:
    async with asyncio.TaskGroup() as group:
        task = group.create_task(picks(True))
    assert task.result() == 1


async def test_with() -> None:
    async with opened(True) as got:
        assert got == 1


async def test_for() -> None:
    got = [number async for number in numbers(False)]
    assert got == [2]


def test_run() -> None:
    got = asyncio.run(picks(True))
    assert got == 1


async def test_both_ways() -> None:
    got = await asyncio.gather(picks(True), picks(False))
    assert got == [1, 2]


# A task that a fixture starts is no line of the test.
async def ticks() -> asyncio.Task[int]:
    return asyncio.create_task(picks(True))


async def test_task_of_a_fixture(task: asyncio.Task[int] = use(ticks)) -> None:
    got = await task
    assert got == 1


async def test_stack() -> None:
    async with contextlib.AsyncExitStack() as stack:
        got = await stack.enter_async_context(opened(True))
    assert got == 1
