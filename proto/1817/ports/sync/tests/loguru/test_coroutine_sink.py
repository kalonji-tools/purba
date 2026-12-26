"""A port of loguru's tests/test_coroutine_sink.py (MIT, Delgan/loguru@28349be), with what it takes
from loguru's tests/conftest.py, and a stand-in for pytest's `capsys`."""

import asyncio
import contextlib
import io
import sys

import loguru
from loguru import logger

from purba import skip_if, use


def reset_logger():
    loguru.logger.remove()
    loguru.logger.__init__(
        loguru._logger.Core(), None, 0, False, False, False, False, True, [], {}
    )
    loguru._logger.context.set({})


reset_logger()  # the conftest's autouse `reset_logger`: each case forks from this state


@contextlib.contextmanager
def new_event_loop_context():
    loop = asyncio.new_event_loop()
    try:
        yield loop
    finally:
        loop.close()


class Capsys:
    """pytest's `capsys`, as far as these tests use it: `sys.stdout` and `sys.stderr` into buffers."""

    def __init__(self) -> None:
        self.out, self.err = io.StringIO(), io.StringIO()
        sys.stdout, sys.stderr = self.out, self.err

    def readouterr(self) -> tuple[str, str]:
        return self.out.getvalue(), self.err.getvalue()


async def async_writer(msg):
    await asyncio.sleep(0.01)
    print(msg, end="")


class AsyncWriter:
    async def __call__(self, msg):
        await asyncio.sleep(0.01)
        print(msg, end="")


def test_coroutine_function(capsys: Capsys = use(Capsys)) -> None:
    async def worker():
        logger.debug("A message")
        await logger.complete()

    logger.add(async_writer, format="{message}")

    asyncio.run(worker())

    out, err = capsys.readouterr()
    assert err == ""
    assert out == "A message\n"


def test_async_callable_sink(capsys: Capsys = use(Capsys)) -> None:
    async def worker():
        logger.debug("A message")
        await logger.complete()

    logger.add(AsyncWriter(), format="{message}")

    asyncio.run(worker())

    out, err = capsys.readouterr()
    assert err == ""
    assert out == "A message\n"


def test_concurrent_execution(capsys: Capsys = use(Capsys)) -> None:
    async def task(i):
        logger.debug("=> {}", i)

    async def main():
        tasks = [task(i) for i in range(10)]
        await asyncio.gather(*tasks)
        await logger.complete()

    logger.add(async_writer, format="{message}")

    asyncio.run(main())

    out, err = capsys.readouterr()
    assert err == ""
    assert sorted(out.splitlines()) == [
        "=> 0", "=> 1", "=> 2", "=> 3", "=> 4", "=> 5", "=> 6", "=> 7", "=> 8", "=> 9"
    ]


def test_recursive_coroutine(capsys: Capsys = use(Capsys)) -> None:
    async def task(i):
        if i == 0:
            await logger.complete()
            return
        logger.info("{}!", i)
        await task(i - 1)

    logger.add(async_writer, format="{message}")

    asyncio.run(task(9))

    out, err = capsys.readouterr()
    assert err == ""
    assert sorted(out.splitlines()) == ["1!", "2!", "3!", "4!", "5!", "6!", "7!", "8!", "9!"]


@skip_if(sys.version_info < (3, 5, 3), "Coroutine can't access running loop")
def test_using_another_event_loop(capsys: Capsys = use(Capsys)) -> None:
    async def worker():
        logger.debug("A message")
        await logger.complete()

    with new_event_loop_context() as loop:
        logger.add(async_writer, format="{message}", loop=loop)

        loop.run_until_complete(worker())

    out, err = capsys.readouterr()
    assert err == ""
    assert out == "A message\n"


def test_run_multiple_different_loops(capsys: Capsys = use(Capsys)) -> None:
    async def worker(i):
        logger.debug("Message {}", i)
        await logger.complete()

    logger.add(async_writer, format="{message}", loop=None)

    asyncio.run(worker(1))
    asyncio.run(worker(2))

    out, err = capsys.readouterr()
    assert err == ""
    assert out == "Message 1\nMessage 2\n"


@skip_if(sys.version_info < (3, 5, 3), "Coroutine can't access running loop")
def test_run_multiple_same_loop(capsys: Capsys = use(Capsys)) -> None:
    async def worker(i):
        logger.debug("Message {}", i)
        await logger.complete()

    with new_event_loop_context() as loop:
        logger.add(async_writer, format="{message}", loop=loop)

        loop.run_until_complete(worker(1))
        loop.run_until_complete(worker(2))

    out, err = capsys.readouterr()
    assert err == ""
    assert out == "Message 1\nMessage 2\n"
