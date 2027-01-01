import asyncio
import errno
import os
import signal

from own import Books, Notes, forks, log
from purba import use


# The child goes on after the fork, as the test does, until the call of the test ends.
async def test_forks(notes: list[str] = use(Notes)) -> None:
    name = await forks()
    notes.append(name)
    assert notes == ["parent"]


def fork() -> int:
    if child := os.fork():
        _, status = os.waitpid(child, 0)
        log(f"the child exits {os.waitstatus_to_exitcode(status)}")
    return 1


async def fork_later() -> int:
    await asyncio.sleep(0)
    return fork()


# As in a sync test, the child builds the later inputs, and undoes those alone.
async def test_input_forks(
    notes: list[str] = use(Notes), n: int = use(fork), books: list[str] = use(Books)
) -> None:
    got = (notes, n, books)
    assert got == ([], 1, ["a"])


async def test_async_input_forks(
    notes: list[str] = use(Notes), n: int = use(fork_later), books: list[str] = use(Books)
) -> None:
    got = (notes, n, books)
    assert got == ([], 1, ["a"])


async def fork_then_wait() -> int:
    n = fork()
    await asyncio.sleep(0)
    return n


async def test_input_awaits_after_its_fork(
    notes: list[str] = use(Notes), n: int = use(fork_then_wait), books: list[str] = use(Books)
) -> None:
    got = (notes, n, books)
    assert got == ([], 1, ["a"])


async def test_expectation_awaits_after_its_fork(notes: list[str] = use(Notes)) -> None:
    assert await fork_then_wait() == 1


def rings(signum: int, frame: object) -> None:
    raise TimeoutError(errno.ETIMEDOUT, "rings")


# A `TimeoutError` is an `OSError`, as the error of a closed descriptor is, with another number.
# The loop starts the alarm: on CPython 3.14, asyncio first logs an error in the child, and the
# log would swallow the raise.
async def fork_then_ring() -> int:
    case, loop = os.getpid(), asyncio.get_running_loop()
    n = fork()
    if os.getpid() != case:
        signal.signal(signal.SIGALRM, rings)
        loop.call_soon(signal.setitimer, signal.ITIMER_REAL, 0.1)
        try:
            await loop.create_future()
        finally:
            log("the child cleans up")
    return n


async def test_handler_raises_in_a_fork() -> None:
    assert await fork_then_ring() == 1
