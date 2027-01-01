import asyncio
import os
import signal
import time

from own import PURBA, Books, Notes, hangs, log
from purba import Fingerprints, Samples, use


# Sends purba the signal that `STOP` names.
def stop() -> None:
    os.kill(PURBA, signal.Signals[os.environ["STOP"]])


async def stops() -> int:
    stop()
    return await hangs()


class SlowNotes(Samples[list[str]], Fingerprints[list[str]]):
    async def sample(self) -> list[str]:
        return []

    async def discard(self, value: list[str], /) -> None:
        log("SlowNotes.discard starts")
        await stops()
        log("SlowNotes.discard ends")

    def fingerprint(self, value: list[str], /) -> object:
        return tuple(value)


class SlowPrint(Notes):
    async def fingerprint(self, value: list[str], /) -> object:
        return await stops() if value else ()


async def test_call(books: list[str] = use(Books), notes: list[str] = use(Notes)) -> None:
    notes.append("call")
    try:
        await stops()
    finally:
        await asyncio.sleep(0)
        log("finally")
    assert notes == ["call"]


async def test_input(notes: list[str] = use(Notes), late: int = use(stops)) -> None:
    log("test")
    assert late == 1


def stops_and_waits() -> None:
    stop()
    time.sleep(0.5)


# The first callback runs as this call ends. The second runs as purba hands the task the next
# call.
async def leaves() -> int:
    loop = asyncio.get_running_loop()
    loop.call_soon(loop.call_soon, stops_and_waits)
    return 1


async def test_between(notes: list[str] = use(Notes), n: int = use(leaves)) -> None:
    log("test")
    assert n == 1


async def test_reading(notes: list[str] = use(Notes)) -> None:
    notes.append("reading")
    assert await stops() == 1


async def test_fingerprint(notes: list[str] = use(Notes), slow: list[str] = use(SlowPrint)) -> None:
    slow.append("fingerprint")
    assert notes == []


async def test_undo(notes: list[str] = use(Notes), slow: list[str] = use(SlowNotes)) -> None:
    notes.append("undo")
    assert slow == []


# No await hears the signal until the sleep ends.
async def test_blocks(notes: list[str] = use(Notes)) -> None:
    notes.append("blocks")
    stop()
    time.sleep(0.5)
    log("the sleep ends")
    await asyncio.sleep(0)
    log("test")
    assert notes == ["blocks"]


async def test_catches(notes: list[str] = use(Notes)) -> None:
    notes.append("catches")
    try:
        await stops()
    except asyncio.CancelledError:
        log("caught")
    assert notes == ["catches"]


async def test_leaves_a_task() -> None:
    asyncio.create_task(hangs())
    got = await stops()
    assert got == 1


async def test_past_the_limit() -> None:
    asyncio.create_task(hangs())
    got = await hangs()
    assert got == 1
