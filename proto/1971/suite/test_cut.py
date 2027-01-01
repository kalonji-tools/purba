"""What a case shows when something ends its test, and forms that the first scenarios lack."""

import asyncio
import os
import signal
import sys
from collections.abc import Coroutine

from purba import Samples, Fingerprints, use


async def hangs() -> None:
    await asyncio.sleep(30)


async def boom() -> None:
    raise RuntimeError("the flush failed")


# The test awaits its task, but after the first expectation.
async def slow() -> int:
    await asyncio.sleep(0.01)
    return 7


async def test_awaits_later() -> None:
    task = asyncio.create_task(slow())
    await asyncio.sleep(0)
    got = task.done()
    assert got is False
    assert await task == 7


async def exits() -> None:
    sys.exit(3)


async def test_exits_in_a_task() -> None:
    task = asyncio.create_task(exits())
    await asyncio.sleep(0.01)
    assert task.done() is True


async def exits_late() -> None:
    try:
        await asyncio.sleep(30)
    finally:
        sys.exit(4)


async def test_exits_when_cancelled() -> None:
    asyncio.create_task(exits_late())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_many() -> None:
    tasks = [asyncio.create_task(hangs()) for _ in range(1000)]
    await asyncio.sleep(0)
    got = len(tasks)
    assert got == 1000


async def test_gather_unread() -> None:
    asyncio.gather(boom(), boom())
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1


async def test_callback_raises() -> None:
    asyncio.get_running_loop().call_soon(int, "x")
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1


class Refuses(Samples[int], Fingerprints[int]):
    """Its sample starts a task, and then raises."""

    async def sample(self) -> int:
        asyncio.create_task(hangs())
        await asyncio.sleep(0)
        raise ConnectionError("refused")

    async def discard(self, value: int, /) -> None: ...

    def fingerprint(self, value: int, /) -> object:
        return value


async def test_build_raises(port: int = use(Refuses)) -> None:
    got = port
    assert got == 1


async def test_sets_a_future() -> None:
    made: list[Coroutine[object, object, None]] = [hangs()]
    got = len(made)
    asyncio.ensure_future(made[0])
    assert got == 1


# purba: suppress[task-left-pending] the test shows a suppression
async def test_suppressed() -> None:
    asyncio.create_task(hangs())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


# purba: suppress[task-raised] the test shows a suppression
async def test_raised_suppressed() -> None:
    asyncio.create_task(boom())
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1


# purba: timeout[1 s]
async def test_past_the_limit() -> None:
    asyncio.create_task(hangs())
    got = await asyncio.sleep(20, 1)
    assert got == 1


async def test_interrupted() -> None:
    asyncio.create_task(hangs())
    await asyncio.sleep(0)
    os.kill(os.getpid(), signal.SIGTERM)
    got = await asyncio.sleep(20, 1)
    assert got == 1
