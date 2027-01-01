import asyncio
import sys
from collections.abc import AsyncIterator

from own import Notes, cancels, goes_on, log, ticks
from purba import use

LEFT: list[AsyncIterator[int]] = []


async def exits() -> None:
    sys.exit(3)


async def test_exits_in_a_task(notes: list[str] = use(Notes)) -> None:
    notes.append("exits")
    task = asyncio.create_task(exits())
    await asyncio.sleep(0.01)
    assert task.done() is True


async def test_stops_the_loop(notes: list[str] = use(Notes)) -> None:
    notes.append("stops")
    asyncio.get_running_loop().stop()
    await asyncio.sleep(0.01)
    assert 1 == 1


# The call gives 1, and then the loop raises. An undo needs the loop, so the test takes no stock.
async def breaks_the_loop() -> int:
    def select(timeout: float | None) -> list[object]:
        raise ValueError("the queue is gone")

    asyncio.get_running_loop()._selector.select = select
    return 1


async def test_breaks_the_loop() -> None:
    got = await breaks_the_loop()
    assert got == 1


async def test_cancels_itself(notes: list[str] = use(Notes)) -> None:
    notes.append("cancels")
    cancels()
    await asyncio.sleep(0)
    assert 1 == 1


# No await of the test hears the cancel, and no later call does.
async def test_cancels_itself_late(notes: list[str] = use(Notes)) -> None:
    notes.append("late")
    got = cancels()
    assert got is True


async def test_leaves_a_task(notes: list[str] = use(Notes)) -> None:
    notes.append("leaves")
    task = asyncio.create_task(ticks())
    await asyncio.sleep(0)
    assert task.done() is False


async def test_leaves_one_that_goes_on(notes: list[str] = use(Notes)) -> None:
    notes.append("goes on")
    task = asyncio.create_task(goes_on())
    await asyncio.sleep(0)
    assert task.done() is False


async def test_runs_a_thread() -> None:
    got = await asyncio.to_thread(len, "abc")
    assert got == 3


async def rows() -> AsyncIterator[int]:
    try:
        yield 1
        yield 2
    finally:
        log("rows ends")


async def first_row() -> int:
    LEFT.append(rows())
    return await anext(LEFT[0])


# The loop ends the generator as it closes.
async def test_leaves_a_generator(
    notes: list[str] = use(Notes), first: int = use(first_row)
) -> None:
    notes.append("a generator")
    got = [first]
    assert got == [1]
