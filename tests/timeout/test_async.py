import asyncio
import itertools
import time
from collections.abc import AsyncIterator
from pathlib import Path

from own import Rows
from purba import Fingerprints, Samples, use


async def sleeps() -> int:
    await asyncio.sleep(60)
    return 1


# The ask cancels the test, whose own cleanup can still wait on the loop.
async def test_awaits(rows: Path = use(Rows)) -> None:
    rows.write_text("left by test_awaits")
    try:
        await sleeps()
    finally:
        await asyncio.sleep(0.1)
        Path("../cleaned").touch()
    assert rows.read_text() == "left by test_awaits"


# A cancel waits for an await, and this `try` has none. So the ask raises there, and a cancel
# too would end the await of the cleanup. The loop is no `while`, because CPython 3.13 skips
# the `finally` when a signal lands on the jump back of one.
async def test_holds_the_loop(rows: Path = use(Rows)) -> None:
    rows.write_text("left by test_holds_the_loop")
    try:
        for n in itertools.count(): pass
    finally:
        await asyncio.sleep(0.1)
        Path("../let_go").touch()
    assert n == -1


async def holds() -> None:
    time.sleep(60)


async def test_starts_a_task_that_holds_the_loop() -> None:
    await asyncio.gather(sleeps(), holds())
    assert 1 == 1


async def test_input(n: int = use(sleeps)) -> None:
    assert n == 1


# The group cancels its tasks, and the ask names the line that waits for them.
async def test_group() -> None:
    async with asyncio.TaskGroup() as group:
        group.create_task(sleeps())
    assert 1 == 1


class Slow(Samples[list[int]], Fingerprints[list[int]]):
    async def sample(self) -> list[int]:
        return []

    async def discard(self, value: list[int], /) -> None:
        await asyncio.sleep(0.1)
        Path("../discarded").touch()

    async def fingerprint(self, value: list[int], /) -> object:
        return await sleeps() if value else ()


async def test_fingerprint(slow: list[int] = use(Slow)) -> None:
    slow.append(1)
    assert slow == [1]


# Its undo is at work as the limit of 2 seconds passes.
class Late(Slow):
    async def discard(self, value: list[int], /) -> None:
        await asyncio.sleep(3)
        Path("../undone").touch()

    async def fingerprint(self, value: list[int], /) -> object:
        return tuple(value)


async def test_undoes_late(late: list[int] = use(Late)) -> None:
    late.append(1)
    assert late == [1]


async def numbers() -> AsyncIterator[int]:
    yield await sleeps()


async def test_for() -> None:
    got = [number async for number in numbers()]
    assert got == [1]


def spins() -> None:
    for _ in itertools.count(): pass


async def test_waits_as_a_callback_holds_the_loop(rows: Path = use(Rows)) -> None:
    rows.write_text("left by test_waits_as_a_callback_holds_the_loop")
    asyncio.get_running_loop().call_soon(spins)
    got = await sleeps()
    assert got == 1


async def test_takes_the_rows(rows: Path = use(Rows)) -> None:
    assert rows.read_text() == ""
