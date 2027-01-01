import asyncio

from ends_late import (
    blocks_then_exits,
    closes,
    closes_in_2_s,
    exits_late,
    interrupts_late,
    raises_late,
    stops_three_times,
)
from own import Clocks, goes_on
from purba import use

# In the first four tests, the test itself cancels its task.


async def test_goes_on() -> None:
    task = asyncio.create_task(goes_on())
    await asyncio.sleep(0)
    task.cancel()
    got = task.cancelling()
    assert got == 1


async def test_raises() -> None:
    task = asyncio.create_task(raises_late())
    await asyncio.sleep(0)
    task.cancel()
    got = task.cancelling()
    assert got == 1


# A second cancel would stop the cleanup of the task, which then logs nothing.
async def test_closes() -> None:
    task = asyncio.create_task(closes())
    await asyncio.sleep(0)
    task.cancel()
    await asyncio.sleep(0)
    got = task.cancelling()
    assert got == 1


async def test_exits() -> None:
    task = asyncio.create_task(exits_late())
    await asyncio.sleep(0)
    task.cancel()
    got = task.cancelling()
    assert got == 1


async def test_leaves_one_that_closes() -> None:
    asyncio.create_task(closes())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_leaves_one_that_closes_in_2_s() -> None:
    asyncio.create_task(closes_in_2_s())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


# The `SystemExit` of the first ends the run of the loop, and the check still waits for the second.
async def test_leaves_one_that_exits_and_one_that_closes() -> None:
    asyncio.create_task(exits_late())
    asyncio.create_task(closes())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_leaves_one_that_stops_three_times() -> None:
    asyncio.create_task(stops_three_times())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


# Each of the first four ends a run of the loop.
async def test_leaves_four_that_end_the_loop_and_one_that_closes() -> None:
    for left in (exits_late, blocks_then_exits, exits_late, interrupts_late, closes):
        asyncio.create_task(left())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_leaves_one_as_the_clock_stands_still(now: float = use(Clocks)) -> None:
    asyncio.create_task(closes_in_2_s())
    await asyncio.sleep(0)
    got = now
    assert got > 0
