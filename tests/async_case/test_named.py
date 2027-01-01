import asyncio
from typing import Any

from cachelib import later
from ends_late import hangs_later
from own import double, goes_on, hangs, log
from purba import use

KEPT: list[asyncio.Task[Any]] = []


async def boom() -> None:
    raise RuntimeError("no room")


async def test_leaves_three() -> None:
    asyncio.create_task(hangs())
    asyncio.create_task(goes_on())
    KEPT.append(asyncio.create_task(boom()))
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1


async def test_only_a_replay_leaves_it() -> None:
    asyncio.create_task(hangs_later())
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1
    assert got > 0


async def raises() -> int:
    KEPT.append(asyncio.create_task(boom()))
    await asyncio.sleep(0.01)
    return 8001


async def test_a_fixture_starts_one_that_raises(number: int = use(raises)) -> None:
    got = number
    assert got == 8001


async def three() -> int:
    asyncio.create_task(hangs())
    asyncio.create_task(goes_on())
    asyncio.create_task(asyncio.sleep(60))
    return 8001


async def test_a_fixture_leaves_three(number: int = use(three)) -> None:
    got = number
    assert got == 8001


async def test_a_library_starts_it() -> None:
    later(hangs())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


class Shop:
    async def sells(self) -> None:
        await hangs()


async def test_of_a_method() -> None:
    asyncio.create_task(Shop().sells())
    got = 1
    assert got == 1


# The task ends inside the call that starts it, and then holds no coroutine.
async def test_ends_as_it_starts() -> None:
    asyncio.get_running_loop().set_task_factory(asyncio.eager_task_factory)
    KEPT.append(asyncio.create_task(boom()))
    got = 1
    assert got == 1


# The task that is left can take the address of one that ended.
async def test_after_others_that_ended() -> None:
    for _ in range(4):
        await asyncio.create_task(double(2))
    asyncio.create_task(hangs())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


# No call of the loop starts the task, so purba names no line of a file, nor one of an earlier task.
async def test_by_its_class() -> None:
    for _ in range(4):
        await asyncio.create_task(double(2))
    KEPT.append(asyncio.Task(hangs()))
    await asyncio.sleep(0)
    got = 1
    assert got == 1


# purba asks no factory of the test for a task of its own.
async def test_sets_a_factory() -> None:
    def makes(loop: asyncio.AbstractEventLoop, coroutine: Any, **more: Any) -> asyncio.Task[Any]:
        log(f"makes {coroutine.__qualname__}")
        return asyncio.Task(coroutine, loop=loop, **more)

    asyncio.get_running_loop().set_task_factory(makes)
    asyncio.create_task(hangs())
    await asyncio.sleep(0)
    got = 1
    assert got == 1
