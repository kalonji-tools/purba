import asyncio
import sys
import time
from collections.abc import AsyncIterator

from own import LOG, hangs, log


# It raises at its cancel.
async def raises_late() -> None:
    try:
        await hangs()
    finally:
        raise RuntimeError("not closed")


# It ends the loop at its cancel.
async def exits_late() -> None:
    try:
        await hangs()
    finally:
        sys.exit(3)


# Raises after `first` seconds in the first process that calls it with `name`, and after `later`
# seconds in each other one.
async def races(name: str, first: float, later: float) -> None:
    log(name)
    await asyncio.sleep(first if LOG.read_text().split().count(name) == 1 else later)
    raise RuntimeError("raced")


# Its cleanup takes ten steps of the loop, and no time.
async def closes() -> None:
    try:
        await hangs()
    finally:
        for _ in range(10):
            await asyncio.sleep(0)
        log("closed")


async def closes_in_2_s() -> None:
    try:
        await hangs()
    finally:
        await asyncio.sleep(2)


# Hangs in each process of a case but the first.
async def hangs_later() -> None:
    log("starts")
    if LOG.read_text().split().count("starts") > 1:
        await hangs()


# Once its task raises, the server and the task hold each other, and only a collection drops them.
class Server:
    def start(self) -> None:
        self.task = asyncio.create_task(self.serves())

    async def serves(self) -> None:
        raise RuntimeError("no room")


async def interrupts_late() -> None:
    try:
        await asyncio.sleep(60)
    finally:
        raise KeyboardInterrupt


# Each stop ends the run of the loop.
async def stops_three_times() -> None:
    try:
        await asyncio.sleep(60)
    finally:
        for _ in range(3):
            asyncio.get_running_loop().stop()
            await asyncio.sleep(0)
        log("closed")


# It blocks the loop for longer than the check waits.
async def blocks_then_exits() -> None:
    try:
        await asyncio.sleep(60)
    finally:
        time.sleep(0.25)
        sys.exit(3)


# Its cancel does not end it, and `bell` does.
async def raises_at(bell: asyncio.Event) -> None:
    try:
        await hangs()
    except asyncio.CancelledError:
        await bell.wait()
    raise RuntimeError("late")


# It does not await what its cleanup calls.
async def forgets() -> None:
    try:
        await hangs()
    finally:
        closes()


async def rows() -> AsyncIterator[int]:
    yield await hangs()


# It holds the work that it awaits once `limit` lets it.
class Job:
    def __init__(self) -> None:
        self.work = hangs()

    async def runs(self, limit: asyncio.Semaphore) -> None:
        async with limit:
            await self.work


# A callback exits as the check waits for the tasks that the test leaves.
def exits_as_the_check_waits() -> None:
    loop = asyncio.get_running_loop()
    loop.call_soon(loop.call_soon, sys.exit, 3)
