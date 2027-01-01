import asyncio
import gc
from collections.abc import Awaitable, Coroutine
from typing import Any

from own import double, hangs
from purba import Fingerprints, Samples


async def waits(number: int) -> None:
    await asyncio.gather(*(asyncio.wait_for(hangs(), 60) for _ in range(number)))


# It keeps the work of an app until its undo, as the docs of asyncio ask for a task.
class Kept(Samples[list[Awaitable[int]]], Fingerprints[list[Awaitable[int]]]):
    async def sample(self) -> list[Awaitable[int]]:
        return []

    async def discard(self, value: list[Awaitable[int]], /) -> None:
        value.clear()
        await asyncio.sleep(0)

    def fingerprint(self, value: list[Awaitable[int]], /) -> object:
        return None


async def keeps_each(kept: list[Awaitable[int]]) -> None:
    kept.extend(asyncio.create_task(asyncio.wait_for(hangs(), 60)) for _ in range(2))
    await asyncio.gather(*kept)


async def counts(kept: list[Awaitable[int]]) -> int:
    await hangs()
    return len(kept)


# Its cleanup forgets an `await`, and its frame holds the work.
async def forgets() -> None:
    try:
        await hangs()
    finally:
        _work = double(1)
        await asyncio.sleep(0)


# Its cancel does not end it, and `bell` does. Then it drops `works`.
async def takes(
    works: list[Coroutine[Any, Any, int]], limit: asyncio.Semaphore, bell: asyncio.Event
) -> None:
    try:
        async with limit:
            await works.pop()
    except asyncio.CancelledError:
        await bell.wait()


# The same, and then it raises.
async def raises_at(bell: asyncio.Event, work: Coroutine[Any, Any, int]) -> None:
    try:
        await hangs()
        await work
    except asyncio.CancelledError:
        await bell.wait()
        raise ValueError("late") from None


class Collects(Exception):
    def __str__(self) -> str:
        gc.collect()
        return "collects"


async def raises_as_it_closes() -> None:
    try:
        await hangs()
    finally:
        raise Collects


async def breaks() -> None:
    raise ValueError("broken")


# It holds its own task, so only the garbage collector drops the two.
class Service:
    def __init__(self) -> None:
        self.task = asyncio.create_task(breaks())
        self.own = self
