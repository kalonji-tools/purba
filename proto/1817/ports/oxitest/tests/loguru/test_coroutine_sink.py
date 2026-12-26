"""loguru's tests/test_coroutine_sink.py, ported to oxitest.

Every test runs inside the autouse ``reset_logger`` fixture from
``__fixtures__.py``. A test is ``async def`` and awaits its coroutine on
oxitest's event loop, except the three that must run a loop of their own:
``asyncio.run`` and ``loop.run_until_complete`` refuse to start while a loop
runs, so those stay sync, as in the original.
pytest's ``capsys`` becomes oxitest's built-in ``StdCapture``; its
``readouterr()`` returns a dataclass, not a tuple, so it is not unpacked.
"""

import asyncio
import contextlib
import sys

import oxitest as oxi
from oxitest import StdCapture
from loguru import logger


async def _async_writer(msg: str) -> None:
    await asyncio.sleep(0.01)
    print(msg, end="")


class AsyncWriter:
    async def __call__(self, msg: str) -> None:
        await asyncio.sleep(0.01)
        print(msg, end="")


async def test_coroutine_function(capsys: StdCapture) -> None:
    logger.add(_async_writer, format="{message}")

    logger.debug("A message")
    await logger.complete()

    captured = capsys.readouterr()
    out, err = captured.out, captured.err
    assert err == "", "a coroutine function sink writes nothing to stderr"
    assert out == "A message\n", "complete() awaits the coroutine sink's write"


async def test_async_callable_sink(capsys: StdCapture) -> None:
    logger.add(AsyncWriter(), format="{message}")

    logger.debug("A message")
    await logger.complete()

    captured = capsys.readouterr()
    out, err = captured.out, captured.err
    assert err == "", "an async callable sink writes nothing to stderr"
    assert out == "A message\n", "an object with an async __call__ works as a coroutine sink"


async def test_concurrent_execution(capsys: StdCapture) -> None:
    async def task(i: int) -> None:
        logger.debug("=> {}", i)

    logger.add(_async_writer, format="{message}")

    await asyncio.gather(*[task(i) for i in range(10)])
    await logger.complete()

    captured = capsys.readouterr()
    out, err = captured.out, captured.err
    assert err == "", "concurrent logging writes nothing to stderr"
    assert sorted(out.splitlines()) == sorted("=> %d" % i for i in range(10)), (
        "every message from ten concurrent tasks reaches the sink"
    )


async def test_recursive_coroutine(capsys: StdCapture) -> None:
    async def task(i: int) -> None:
        if i == 0:
            await logger.complete()
            return
        logger.info("{}!", i)
        await task(i - 1)

    logger.add(_async_writer, format="{message}")

    await task(9)

    captured = capsys.readouterr()
    out, err = captured.out, captured.err
    assert err == "", "recursive logging writes nothing to stderr"
    assert sorted(out.splitlines()) == sorted("%d!" % i for i in range(1, 10)), (
        "complete() at the bottom of the recursion awaits every message logged above it"
    )


# Sync: the sink is added for a loop that is not running yet, then the test runs that loop.
# contextlib.closing() is loguru conftest's new_event_loop_context: close the loop on exit.
@oxi.mark.skip(when=sys.version_info < (3, 5, 3), reason="Coroutine can't access running loop")
def test_using_another_event_loop(capsys: StdCapture) -> None:
    async def worker() -> None:
        logger.debug("A message")
        await logger.complete()

    with contextlib.closing(asyncio.new_event_loop()) as loop:
        logger.add(_async_writer, format="{message}", loop=loop)

        loop.run_until_complete(worker())

    captured = capsys.readouterr()
    out, err = captured.out, captured.err
    assert err == "", "a sink bound to its own loop writes nothing to stderr"
    assert out == "A message\n", "a sink added with loop= runs on that loop"


# Sync: the test needs two different loops, one after the other.
def test_run_multiple_different_loops(capsys: StdCapture) -> None:
    async def worker(i: int) -> None:
        logger.debug("Message {}", i)
        await logger.complete()

    logger.add(_async_writer, format="{message}", loop=None)

    asyncio.run(worker(1))
    asyncio.run(worker(2))

    captured = capsys.readouterr()
    out, err = captured.out, captured.err
    assert err == "", "two asyncio.run() loops write nothing to stderr"
    assert out == "Message 1\nMessage 2\n", (
        "a sink added with loop=None follows whichever loop is running"
    )


# Sync: the test stops one loop and starts it again.
@oxi.mark.skip(when=sys.version_info < (3, 5, 3), reason="Coroutine can't access running loop")
def test_run_multiple_same_loop(capsys: StdCapture) -> None:
    async def worker(i: int) -> None:
        logger.debug("Message {}", i)
        await logger.complete()

    with contextlib.closing(asyncio.new_event_loop()) as loop:
        logger.add(_async_writer, format="{message}", loop=loop)

        loop.run_until_complete(worker(1))
        loop.run_until_complete(worker(2))

    captured = capsys.readouterr()
    out, err = captured.out, captured.err
    assert err == "", "two runs on one loop write nothing to stderr"
    assert out == "Message 1\nMessage 2\n", "a sink bound to one loop serves every run of it"
