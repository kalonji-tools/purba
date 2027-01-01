import asyncio
import os
import random

from purba import Fingerprints, Samples, use

LOG = os.environ.get("PROBE_LOG", "/dev/null")


def note(line: str) -> None:
    with open(LOG, "a") as f:
        f.write(line + "\n")


async def flush_later(name: str) -> None:
    await asyncio.sleep(0.05)
    note(f"{name}: flushed")
    raise RuntimeError(f"{name}: flush failed")


# S1 the body of the issue: pending at the end, would raise later
async def test_s1_pending() -> None:
    asyncio.get_running_loop().create_task(flush_later("s1"))
    got = await asyncio.sleep(0, "pong")
    assert got == "pong"


async def boom() -> None:
    raise RuntimeError("s2: stray task raised")


# S2 raised before the end, nobody read it
async def test_s2_raised() -> None:
    asyncio.get_running_loop().create_task(boom())
    await asyncio.sleep(0.01)
    got = "pong"
    assert got == "pong"


async def quick() -> None:
    note("s3: done")


# S3 ended fine before the end, never awaited
async def test_s3_done() -> None:
    asyncio.get_running_loop().create_task(quick())
    await asyncio.sleep(0.01)
    got = "pong"
    assert got == "pong"


async def stubborn() -> None:
    while True:
        try:
            await asyncio.sleep(0.01)
        except asyncio.CancelledError:
            note("s4: swallowed a cancel")


# S4 swallows each cancel
async def test_s4_stubborn() -> None:
    asyncio.get_running_loop().create_task(stubborn())
    await asyncio.sleep(0)
    got = "pong"
    assert got == "pong"


async def bad_cleanup() -> None:
    try:
        await asyncio.sleep(10)
    finally:
        note("s5: finally ran")
        raise RuntimeError("s5: raised in its finally")


# S5 raises while it is cancelled
async def test_s5_raise_on_cancel() -> None:
    asyncio.get_running_loop().create_task(bad_cleanup())
    await asyncio.sleep(0)
    got = "pong"
    assert got == "pong"


async def pinger() -> int:
    async def ping() -> None:
        while True:
            await asyncio.sleep(0.01)

    asyncio.get_running_loop().create_task(ping())
    return 7


# S6 a fixture's task, no undo
async def test_s6_fixture_task(n: int = use(pinger)) -> None:
    got = await asyncio.sleep(0, n)
    assert got == 7


# S7 a sync test whose own loop leaves a task
def test_s7_sync_own_loop() -> None:
    async def main() -> str:
        asyncio.get_running_loop().create_task(flush_later("s7"))
        return "pong"

    got = asyncio.run(main())
    assert got == "pong"


async def racer() -> None:
    await asyncio.sleep(random.uniform(0.005, 0.015))
    raise RuntimeError("s8: raced the test")


# S8 the task ends near the end of the test
async def test_s8_race() -> None:
    asyncio.get_running_loop().create_task(racer())
    await asyncio.sleep(0.01)
    got = "pong"
    assert got == "pong"


async def answer() -> int:
    await asyncio.sleep(0.01)
    return 7


# S9 a task that the test awaits
async def test_s9_awaited() -> None:
    task = asyncio.get_running_loop().create_task(answer())
    got = await task
    assert got == 7


# S10 a task whose raise the test reads
async def test_s10_read_raise() -> None:
    task = asyncio.get_running_loop().create_task(boom())
    try:
        await task
    except RuntimeError as err:
        got = str(err)
    assert got == "s2: stray task raised"


async def sleeper() -> None:
    await asyncio.sleep(10)


# S11 a task that the test cancels and does not await
async def test_s11_cancelled_unawaited() -> None:
    task = asyncio.get_running_loop().create_task(sleeper())
    await asyncio.sleep(0)
    task.cancel()
    got = task.cancelling()
    assert got == 1


class Box(Samples[list[str]], Fingerprints[list[str]]):
    async def sample(self) -> list[str]:
        return []

    async def discard(self, value: list[str]) -> None:
        await asyncio.sleep(0)

    async def fingerprint(self, value: list[str]) -> int:
        return len(value)


async def write(box: list[str]) -> None:
    box.append("later")


# S12 a task that the test starts, and that ends in the undo of a stock
async def test_s12_ends_in_undo(box: list[str] = use(Box)) -> None:
    asyncio.get_running_loop().create_task(write(box))
    got = len(box)
    assert got == 0


class Gate(Samples[asyncio.Event], Fingerprints[asyncio.Event]):
    async def sample(self) -> asyncio.Event:
        return asyncio.Event()

    async def discard(self, value: asyncio.Event) -> None:
        value.set()
        await asyncio.sleep(0)

    async def fingerprint(self, value: asyncio.Event) -> bool:
        return value.is_set()


async def waiter(gate: asyncio.Event) -> None:
    await gate.wait()


# S13 a task that the test starts, and that the undo of a stock stops
async def test_s13_undo_stops_it(gate: asyncio.Event = use(Gate)) -> None:
    asyncio.get_running_loop().create_task(waiter(gate))
    await asyncio.sleep(0)
    got = gate.is_set()
    assert got is False
