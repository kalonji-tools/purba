import asyncio
import sys

from purba import raises


async def leave():
    sys.exit(3)


async def test_exit():
    sys.exit(3)


async def test_exit_in_task():
    task = asyncio.create_task(leave())
    await asyncio.sleep(0.01)
    assert task.done()


async def test_stops_the_loop():
    asyncio.get_running_loop().stop()
    await asyncio.sleep(0.01)
    assert 1 + 1 == 2


async def test_cancels_itself():
    asyncio.current_task().cancel()
    await asyncio.sleep(0)
    assert 1 + 1 == 2


async def test_cancels_itself_late():
    got = asyncio.current_task().cancel()
    assert got is True


async def test_timeout():
    with raises(TimeoutError):
        async with asyncio.timeout(0.01):
            await asyncio.sleep(1)


async def test_thread():
    got = await asyncio.to_thread(lambda: 3)
    assert got == 3


async def test_after():
    got = await asyncio.sleep(0, 3)
    assert got == 3


async def boom():
    raise ValueError("boom")


async def test_group():
    async with asyncio.TaskGroup() as group:
        group.create_task(boom())
    assert 1 + 1 == 2


async def test_stop_iteration():
    raise StopIteration


async def test_leaves_a_task():
    task = asyncio.create_task(asyncio.sleep(5))
    await asyncio.sleep(0)
    assert not task.done()


async def test_reads_gen():
    async def agen():
        try:
            yield 1
            yield 2
        finally:
            await asyncio.sleep(0)

    gen = agen()
    got = await anext(gen)
    assert got == 1
