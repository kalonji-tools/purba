import asyncio
import contextlib

from purba import use


async def helper(flag):
    if flag:
        return 1
    return 2


async def outer(flag):
    return await helper(flag)


@contextlib.asynccontextmanager
async def opened(flag):
    if flag:
        yield 1
    else:
        yield 2
    await asyncio.sleep(0)


async def numbers(flag):
    if flag:
        yield 1
    yield 2


async def background(flag):
    while True:
        await asyncio.sleep(0)
        if flag:
            flag = False


async def ticks():
    return asyncio.create_task(background(True))


async def test_awaited():
    got = await helper(True)
    assert got == 1


async def test_awaited_deep():
    got = await outer(True)
    assert got == 1


async def test_task():
    got = await asyncio.create_task(helper(True))
    assert got == 1


async def test_gather_both():
    got = await asyncio.gather(helper(True), helper(False))
    assert got == [1, 2]


async def test_group():
    async with asyncio.TaskGroup() as group:
        one = group.create_task(outer(True))
    assert one.result() == 1


async def test_with():
    async with opened(True) as got:
        assert got == 1


async def test_async_for():
    got = [number async for number in numbers(False)]
    assert got == [2]


def test_run():
    got = asyncio.run(helper(True))
    assert got == 1


async def test_fixture_task_is_free(task=use(ticks)):
    await asyncio.sleep(0)
    done = task.done()
    task.cancel()
    assert not done
