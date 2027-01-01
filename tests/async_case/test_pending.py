import asyncio
import contextlib
import sys
from collections.abc import Coroutine
from typing import Any

from ends_late import (
    Job,
    exits_as_the_check_waits,
    exits_late,
    forgets,
    interrupts_late,
    raises_at,
    raises_late,
    rows,
)
from own import Bells, Notes, hangs
from purba import use


async def test_raises_late() -> None:
    asyncio.create_task(raises_late())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_exits_late() -> None:
    asyncio.create_task(exits_late())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def writes(notes: list[str]) -> None:
    notes.append("later")


# The task would end in the undo of the stock, after the test returned.
async def test_ends_in_the_undo(notes: list[str] = use(Notes)) -> None:
    asyncio.create_task(writes(notes))
    got = len(notes)
    assert got == 0


async def starts(coroutine: Coroutine[Any, Any, Any]) -> None:
    asyncio.create_task(coroutine)


async def test_starts_in_a_task() -> None:
    await asyncio.create_task(starts(hangs()))
    got = 1
    assert got == 1


async def test_fails() -> None:
    asyncio.create_task(hangs())
    await asyncio.sleep(0)
    got = 1
    assert got == 2


async def test_raises() -> None:
    asyncio.create_task(hangs())
    await asyncio.sleep(0)
    exits_as_the_check_waits()
    got = int("x")
    assert got == 1


async def test_each_expectation() -> None:
    asyncio.create_task(hangs())
    await asyncio.sleep(0)
    got = 1
    assert got == 1
    assert got > 0
    assert got < 2


# One line of the test starts them all.
async def test_many() -> None:
    for _ in range(3000):
        asyncio.create_task(hangs())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


# The task that is left starts first, and each other one ends.
async def test_first_of_many() -> None:
    asyncio.create_task(hangs())
    for _ in range(3000):
        await asyncio.create_task(asyncio.sleep(0))
    got = 1
    assert got == 1


async def port() -> int:
    asyncio.create_task(hangs())
    return 8001


async def test_of_a_fixture(number: int = use(port)) -> None:
    got = number
    assert got == 8001


async def refuses() -> int:
    asyncio.create_task(hangs())
    raise ConnectionError("refused")


async def test_never_starts(number: int = use(refuses)) -> None:
    got = number
    assert got == 1


async def test_interrupts_late() -> None:
    asyncio.create_task(interrupts_late())
    await asyncio.sleep(0)
    got = 1
    assert got == 1


async def test_raises_in_the_undo(bell: asyncio.Event = use(Bells)) -> None:
    asyncio.create_task(raises_at(bell))
    await asyncio.sleep(0)
    got = bell.is_set()
    assert got is False


# One that no call of the loop starts can take the address of one that ended.
async def many() -> int:
    for task in [asyncio.create_task(asyncio.sleep(0)) for _ in range(50)]:
        await task
    asyncio.create_task(hangs())
    for _ in range(50):
        asyncio.Task(hangs())
    return 50


async def test_starts_one_by_its_class_last(number: int = use(many)) -> None:
    got = number
    assert got == 50


async def test_raises_late_and_a_callback_reads_it() -> None:
    task = asyncio.create_task(raises_late())
    task.add_done_callback(asyncio.Task.exception)
    await asyncio.sleep(0)
    got = 1
    assert got == 1


# The exit comes after the call of the test, as the loop runs for the last time.
async def test_exits_in_the_last_run(number: int = use(port)) -> None:
    loop = asyncio.get_running_loop()
    loop.call_soon(loop.call_soon, sys.exit, 3)
    got = number
    assert got == 8001


# The task waits for nothing yet, so Python warns that nothing awaited `hangs`.
async def test_waits_for_one() -> None:
    asyncio.create_task(asyncio.wait_for(hangs(), 60))
    got = 1
    assert got == 1


async def test_waits_for_a_step() -> None:
    asyncio.create_task(asyncio.wait_for(anext(rows()), 60))
    got = 1
    assert got == 1


async def test_waits_at_a_semaphore() -> None:
    limit = asyncio.Semaphore(1)
    for _ in range(2):
        asyncio.create_task(Job().runs(limit))
    await asyncio.sleep(0)
    got = 1
    assert got == 1


# The task that did not start hides no `await` that the other one forgets.
async def test_forgets_an_await() -> None:
    asyncio.create_task(forgets())
    await asyncio.sleep(0)
    asyncio.create_task(asyncio.wait_for(hangs(), 60))
    got = 1
    assert got == 1


# Each test that failed keeps its failure.
async def test_fails_and_a_callback_exits() -> None:
    asyncio.create_task(hangs())
    exits_as_the_check_waits()
    got = 1
    assert got == 2


async def test_swallows_and_a_callback_exits() -> None:
    asyncio.create_task(hangs())
    exits_as_the_check_waits()
    with contextlib.suppress(ValueError):
        assert int("x") == 1


async def test_misses_and_a_callback_exits() -> None:
    asyncio.create_task(hangs())
    exits_as_the_check_waits()
    try:
        int("3")
    except ValueError as error:
        assert str(error) == "no number"
