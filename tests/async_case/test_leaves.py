import asyncio
import sys
from collections.abc import AsyncIterator

from ends_late import closes
from own import Notes, cancels, goes_on, log, ticks
from purba import use

LEFT: list[AsyncIterator[int]] = []
WORKS: list[asyncio.Future[list[None]]] = []


async def exits() -> None:
    sys.exit(3)


async def test_exits_in_a_task(notes: list[str] = use(Notes)) -> None:
    notes.append("exits")
    task = asyncio.create_task(exits())
    await asyncio.sleep(0.01)
    assert task.done() is True


async def test_stops_the_loop(notes: list[str] = use(Notes)) -> None:
    notes.append("stops")
    asyncio.get_running_loop().stop()
    await asyncio.sleep(0.01)
    assert 1 == 1


# The call gives 1, and then the loop raises. An undo needs the loop, so the test takes no stock.
async def breaks_the_loop() -> int:
    def select(timeout: float | None) -> list[object]:
        raise ValueError("the queue is gone")

    asyncio.get_running_loop()._selector.select = select
    return 1


async def test_breaks_the_loop() -> None:
    got = await breaks_the_loop()
    assert got == 1


async def test_cancels_itself(notes: list[str] = use(Notes)) -> None:
    notes.append("cancels")
    cancels()
    await asyncio.sleep(0)
    assert 1 == 1


# No await of the test hears the cancel, and no later call does.
async def test_cancels_itself_late(notes: list[str] = use(Notes)) -> None:
    notes.append("late")
    got = cancels()
    assert got is True


async def test_leaves_a_task(notes: list[str] = use(Notes)) -> None:
    notes.append("leaves")
    task = asyncio.create_task(ticks())
    await asyncio.sleep(0)
    assert task.done() is False


async def test_leaves_one_that_goes_on(notes: list[str] = use(Notes)) -> None:
    notes.append("goes on")
    task = asyncio.create_task(goes_on())
    await asyncio.sleep(0)
    assert task.done() is False


async def test_runs_a_thread() -> None:
    got = await asyncio.to_thread(len, "abc")
    assert got == 3


async def rows() -> AsyncIterator[int]:
    try:
        yield 1
        yield 2
    finally:
        log("rows ends")


async def first_row() -> int:
    LEFT.append(rows())
    return await anext(LEFT[0])


# The loop ends the generator as it closes.
async def test_leaves_a_generator(
    notes: list[str] = use(Notes), first: int = use(first_row)
) -> None:
    notes.append("a generator")
    got = [first]
    assert got == [1]


# The loop runs no more, so the cancel never reaches the task.
async def test_breaks_the_loop_beside_a_task() -> None:
    asyncio.create_task(goes_on())
    got = await breaks_the_loop()
    assert got == 1


async def interrupts() -> None:
    raise KeyboardInterrupt


async def test_interrupts_in_a_task() -> None:
    task = asyncio.create_task(interrupts())
    await asyncio.sleep(0.01)
    assert task.done() is True


# The loop fails as the test returns, and again as the check waits. Then it works.
def breaks_the_loop_twice() -> None:
    selector = asyncio.get_running_loop()._selector
    works, fails = selector.select, [1, 2]

    def select(timeout: float | None) -> list[object]:
        if fails:
            fails.pop()
            raise ValueError("the queue is gone")
        return works(timeout)

    selector.select = select


async def test_breaks_the_loop_twice() -> None:
    asyncio.create_task(goes_on())
    got = 1
    breaks_the_loop_twice()
    assert got == 1


# The case shows the raise, since no line of a task does.
async def test_exits_in_a_callback_beside_a_task() -> None:
    asyncio.create_task(goes_on())
    asyncio.get_running_loop().call_soon(sys.exit, 3)
    got = 1
    assert got == 1


# No call of the loop starts the task, so the first check does not see it.
async def test_exits_in_a_task_by_its_class() -> None:
    asyncio.Task(exits())
    got = 1
    assert got == 1


async def exits_at(bell: asyncio.Event) -> None:
    await bell.wait()
    sys.exit(3)


async def worker() -> asyncio.Event:
    bell = asyncio.Event()
    WORKS.append(asyncio.gather(exits_at(bell)))
    return bell


# The gather reads the raise before a check of purba does.
async def test_exits_in_a_gather(bell: asyncio.Event = use(worker)) -> None:
    await asyncio.sleep(0)
    bell.set()
    got = 1
    assert got == 1


# The cancelled task cleans up for ten steps of the loop, and the exit is in the third.
async def test_exits_in_a_callback_as_the_check_waits() -> None:
    task = asyncio.create_task(closes())
    await asyncio.sleep(0)
    got = task.cancel()
    loop = asyncio.get_running_loop()
    loop.call_soon(loop.call_soon, loop.call_soon, sys.exit, 3)
    assert got is True
