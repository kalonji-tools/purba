import asyncio
from collections.abc import Awaitable

from cleans_up import holds
from keeps_tasks import (
    Kept,
    Service,
    counts,
    forgets,
    keeps_each,
    raises_as_it_closes,
    raises_at,
    takes,
    waits,
)
from own import Bells, double, hangs
from purba import use

# In the first five tests, purba's cancel stops what was to await `hangs`.


async def test_gathers() -> None:
    asyncio.create_task(waits(3))
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_a_stock_keeps_the_task(kept: list[Awaitable[int]] = use(Kept)) -> None:
    kept.append(asyncio.create_task(asyncio.wait_for(hangs(), 60)))
    got = 1
    assert got == 1


# The cancel of `keeps_each` cancels the two that the stock keeps.
async def test_a_stock_keeps_its_children(kept: list[Awaitable[int]] = use(Kept)) -> None:
    asyncio.create_task(keeps_each(kept))
    await asyncio.sleep(0)
    got = len(kept)
    assert got == 2


async def test_one_of_two_ends_in_the_undo(bell: asyncio.Event = use(Bells)) -> None:
    works, limit, rung = [hangs()], asyncio.Semaphore(0), asyncio.Event()
    rung.set()
    for each in (rung, bell):
        asyncio.create_task(takes(works, limit, each))
    del works
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_raises_in_the_undo(bell: asyncio.Event = use(Bells)) -> None:
    asyncio.create_task(raises_at(bell, hangs()))
    await asyncio.sleep(0)
    got = 1
    assert got == 1


# In the next three, the code forgets an `await`. In two of them, `holds` ends only in the undo.
async def test_a_stock_forgets(
    bell: asyncio.Event = use(Bells), kept: list[Awaitable[int]] = use(Kept)
) -> None:
    kept.append(double(1))
    asyncio.create_task(counts(kept))
    asyncio.create_task(holds(hangs(), bell))
    await asyncio.sleep(0)
    got = len(kept)
    assert got == 1


async def test_a_cleanup_forgets(bell: asyncio.Event = use(Bells)) -> None:
    asyncio.create_task(forgets())
    asyncio.create_task(holds(hangs(), bell))
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_cancels_it_itself() -> None:
    task = asyncio.create_task(asyncio.wait_for(hangs(), 60))
    task.cancel()
    got = task.cancelling()
    assert got == 1


# Python drops the task of `Service` as purba reads the raise of the other one.
async def test_collects_as_purba_reads() -> None:
    Service()
    asyncio.create_task(raises_as_it_closes())
    await asyncio.sleep(0)
    got = 1
    assert got == 1
