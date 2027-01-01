import asyncio

from cleans_up import (
    KEPT,
    awaits_each,
    awaits_then_forgets,
    clears,
    closes_then_exits,
    exits_at,
    gathers,
    holds,
    reads,
    rings,
    waits_on_its_own_clock,
)
from own import Bells, Notes, hangs
from purba import Fingerprints, Samples, use

# In the first three tests, the code forgets an `await`.


async def test_reads() -> None:
    asyncio.create_task(reads())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_awaits_then_forgets() -> None:
    asyncio.create_task(awaits_then_forgets())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_keeps_what_a_task_clears() -> None:
    KEPT.append(hangs())
    asyncio.create_task(clears())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


# In the next two, purba's cancel stops what was to await `hangs`.
async def test_awaits_each() -> None:
    asyncio.create_task(awaits_each(hangs(), hangs()))
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_holds(bell: asyncio.Event = use(Bells)) -> None:
    asyncio.create_task(holds(hangs(), bell))
    await asyncio.sleep(0)
    got = bell.is_set()
    assert got is False


# The test cancels the task itself, which exits as the check waits for it.
async def test_fails_and_its_task_exits() -> None:
    task = asyncio.create_task(closes_then_exits())
    await asyncio.sleep(0)
    task.cancel()
    got = task.cancelling()
    assert got == 2


# The undo of `Notes` waits on the loop, after the task took its clock back.
async def test_waits_on_its_own_clock(notes: list[str] = use(Notes)) -> None:
    asyncio.create_task(waits_on_its_own_clock())
    await asyncio.sleep(0)
    got = len(notes)
    assert got == 0


# purba cancels `gathers`, which cancels the task that exits.
async def test_gathers_one_that_exits() -> None:
    asyncio.create_task(gathers(closes_then_exits()))
    await asyncio.sleep(0)
    await asyncio.sleep(0)
    got = 1
    assert got == 1


# It starts a task of its own, and its undo cancels it.
class Serves(Samples[asyncio.Task[None]], Fingerprints[asyncio.Task[None]]):
    async def sample(self) -> asyncio.Task[None]:
        task = asyncio.create_task(closes_then_exits())
        await asyncio.sleep(0)
        return task

    async def discard(self, value: asyncio.Task[None], /) -> None:
        value.cancel()

    def fingerprint(self, value: asyncio.Task[None], /) -> object:
        return id(value)


# In the next two, the task that exits is not one that the code of the test started by the loop.
async def test_gathers_a_task_of_a_stock(serves: asyncio.Task[None] = use(Serves)) -> None:
    asyncio.create_task(gathers(serves))
    await asyncio.sleep(0)
    got = serves.cancelling()
    assert got == 0


async def test_gathers_a_task_by_its_class() -> None:
    asyncio.create_task(gathers(asyncio.Task(closes_then_exits())))
    await asyncio.sleep(0)
    await asyncio.sleep(0)
    got = 1
    assert got == 1


# No cancel reaches the task that exits, so its exit is the outcome.
async def test_exits_beside_a_left_task() -> None:
    bell = asyncio.Event()
    task = asyncio.Task(exits_at(bell))
    asyncio.create_task(rings(bell))
    await asyncio.sleep(0)
    got = task.cancelling()
    assert got == 0
