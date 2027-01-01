import asyncio
import os
import time
from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples

# Beside the folder of the run, since purba charges a case with a file that it writes there.
LOG = Path("../log.txt")
# The process of purba, whose child loads this module.
PURBA = os.getppid()
FIRST: list[object] = []
MONOTONIC = time.monotonic


def log(line: str) -> None:
    with LOG.open("a") as file:
        file.write(f"{line}\n")


# Logs the call, and whether it runs on the loop and in the task of the first call.
def runs(call: str) -> None:
    here = [asyncio.get_running_loop(), asyncio.current_task()]
    if not FIRST:
        FIRST.extend(here)
    log(f"{call} {'there' if here == FIRST else 'elsewhere'}")


async def double(number: int) -> int:
    await asyncio.sleep(0)
    if number < 0:
        raise ValueError("below zero")
    return number * 2


async def hangs() -> int:
    await asyncio.sleep(60)
    return 1


# Cancels the task that calls it, and says whether that took.
def cancels() -> bool:
    task = asyncio.current_task()
    return task is not None and task.cancel()


async def ticks() -> None:
    try:
        await hangs()
    finally:
        log("ticks ends")


async def goes_on() -> None:
    while True:
        try:
            await hangs()
        except asyncio.CancelledError:
            log("goes_on goes on")


# Forks the test, and names the process. The parent waits for the child to end. An await in
# the child hangs on CPython 3.14, also under `asyncio.run` with no purba.
async def forks() -> str:
    child = os.fork()
    if child == 0:
        return "child"
    _, status = await asyncio.to_thread(os.waitpid, child, 0)
    log(f"the child exits {os.waitstatus_to_exitcode(status)}")
    return "parent"


# Each of its methods waits on the loop.
class Books(Checkpoints[list[str], int], Fingerprints[list[str]]):
    async def open(self) -> list[str]:
        await asyncio.sleep(0)
        log("Books.open")
        return ["a"]

    async def checkpoint(self, value: list[str], /) -> int:
        await asyncio.sleep(0)
        log("Books.checkpoint")
        return len(value)

    async def restore(self, value: list[str], mark: int, /) -> None:
        await asyncio.sleep(0)
        del value[mark:]
        log(f"Books.restore {value}")

    async def fingerprint(self, value: list[str], /) -> object:
        await asyncio.sleep(0)
        return tuple(value)


# It logs each value that it discards.
class Notes(Samples[list[str]], Fingerprints[list[str]]):
    async def sample(self) -> list[str]:
        return []

    async def discard(self, value: list[str], /) -> None:
        await asyncio.sleep(0.01)
        log(f"Notes.discard {value}")

    def fingerprint(self, value: list[str], /) -> object:
        return tuple(value)


# Its undo sets the event, and then waits.
class Bells(Samples[asyncio.Event], Fingerprints[asyncio.Event]):
    async def sample(self) -> asyncio.Event:
        return asyncio.Event()

    async def discard(self, value: asyncio.Event, /) -> None:
        value.set()
        await asyncio.sleep(0.01)

    def fingerprint(self, value: asyncio.Event, /) -> object:
        return value.is_set()


# It stops the clock of the loop, as freezegun does, and its undo starts it again.
class Clocks(Samples[float], Fingerprints[float]):
    def sample(self) -> float:
        now = MONOTONIC()
        time.monotonic = lambda: now
        return now

    def discard(self, value: float, /) -> None:
        time.monotonic = MONOTONIC

    def fingerprint(self, value: float, /) -> object:
        return value
