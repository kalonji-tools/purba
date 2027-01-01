import asyncio
from gc import collect
from typing import Any

from ends_late import Server, races

KEPT: list[asyncio.Task[Any]] = []


async def boom() -> None:
    raise RuntimeError("no room")


async def test_raised() -> None:
    asyncio.create_task(boom())
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1


# Python tells the loop of this raise only as it drops the task, and here it never drops it.
async def test_raised_and_kept() -> None:
    KEPT.append(asyncio.create_task(boom()))
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1


# In the process that reads the second expectation, the task is pending as the test returns.
async def test_raises_then_hangs() -> None:
    KEPT.append(asyncio.create_task(races("raises", 0, 60)))
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1
    assert got > 0


# In the process that reads the second expectation, the task raises before the test returns.
async def test_hangs_then_raises() -> None:
    KEPT.append(asyncio.create_task(races("hangs", 60, 0)))
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1
    assert got > 0


# The collection clears each weak reference to the task before asyncio tells of its raise.
async def test_raised_in_a_cycle() -> None:
    Server().start()
    await asyncio.sleep(0.01)
    collect()
    got = 1
    assert got == 1


async def raises_no_words() -> None:
    raise ValueError


async def test_raised_with_no_words() -> None:
    KEPT.append(asyncio.create_task(raises_no_words()))
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1


async def raises_a_colon() -> None:
    raise ValueError("bad: ")


async def test_raised_with_a_colon_last() -> None:
    KEPT.append(asyncio.create_task(raises_a_colon()))
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1
