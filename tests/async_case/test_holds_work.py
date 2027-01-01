import asyncio

from cleans_up import awaits_each
from holds_work import Server, Still, answers, calls, counts, later, raises_as_it_closes, wraps
from own import hangs
from purba import use

# In the first two tests, the code forgets an `await`, and a frame of the raise holds the work.


async def test_raises_before_it_awaits() -> None:
    asyncio.create_task(counts("one"))
    await asyncio.sleep(0)
    got = 1
    assert got == 1


# The frame is one of the `ValueError`, which the raise of the task holds as its context.
async def test_wraps_the_raise() -> None:
    asyncio.create_task(wraps("one"))
    await asyncio.sleep(0)
    got = 1
    assert got == 1


# CPython 3.12 ends a coroutine that waits when code clears its frame.
async def test_hands_on_its_raise() -> None:
    answer = asyncio.get_running_loop().create_future()
    asyncio.create_task(asyncio.wait_for(answer, 60))
    task = asyncio.create_task(answers(answer))
    await asyncio.sleep(0.01)
    got = task.done()
    assert got is False


# In the next four, purba's cancel stops what was to await `hangs`.
async def test_raises_as_it_closes() -> None:
    asyncio.create_task(raises_as_it_closes(hangs()))
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_two_tasks_hold_one_coroutine() -> None:
    work = hangs()
    for first in (hangs(), hangs()):
        asyncio.create_task(awaits_each(first, work))
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_a_function_holds_it() -> None:
    asyncio.create_task(calls(later(hangs())))
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_a_pool_holds_it() -> None:
    server = Server()
    for rank in range(2):
        server.pool.works.put_nowait((rank, hangs()))
    asyncio.create_task(server.runs())
    await asyncio.sleep(0)
    got = server.pool.works.qsize()
    assert got == 1


async def test_gives_back_what_the_check_took(now: float = use(Still)) -> None:
    asyncio.create_task(awaits_each(hangs(), hangs()))
    await asyncio.sleep(0)
    got = now
    assert got == 5
