import asyncio
from collections.abc import Coroutine
from typing import Any

from own import hangs, log
from purba import Fingerprints, Samples, use


KEPT: list[asyncio.Task[Any]] = []


# The server starts a task for a client while the test runs, and the task ends in the undo.
class Library(Samples[asyncio.Server], Fingerprints[asyncio.Server]):
    async def sample(self) -> asyncio.Server:
        async def answers(reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
            while line := await reader.readline():
                writer.write(line)
            writer.close()
            log("the task of the server ends")

        return await asyncio.start_server(answers, "127.0.0.1", 0)

    async def discard(self, value: asyncio.Server, /) -> None:
        log("Library.discard")
        value.close()
        await asyncio.sleep(0.1)

    def fingerprint(self, value: asyncio.Server, /) -> object:
        return value.is_serving()


async def test_closes_its_client(server: asyncio.Server = use(Library)) -> None:
    host, port = server.sockets[0].getsockname()
    reader, writer = await asyncio.open_connection(host, port)
    writer.write(b"book\n")
    line = await reader.readline()
    writer.close()
    assert line == b"book\n"


async def boom() -> None:
    raise RuntimeError("no room")


# `KEPT` holds the task after the test, so the last check of the case meets it.
async def test_reads_the_raise() -> None:
    task = asyncio.create_task(boom())
    KEPT.append(task)
    await asyncio.wait([task])
    got = str(task.exception())
    assert got == "no room"


async def test_cancels_its_task() -> None:
    task = asyncio.create_task(hangs())
    await asyncio.sleep(0)
    task.cancel()
    got = task.cancelling()
    assert got == 1


async def test_sets_a_handler() -> None:
    heard: list[str] = []
    loop = asyncio.get_running_loop()
    before = loop.get_exception_handler()
    loop.set_exception_handler(lambda _, context: heard.append(str(context["exception"])))
    asyncio.create_task(boom())
    await asyncio.sleep(0.01)
    got = [before, *heard]
    assert got == [None, "no room"]


async def test_sets_a_factory() -> None:
    made: list[str] = []

    def makes(
        loop: asyncio.AbstractEventLoop, coroutine: Coroutine[Any, Any, Any], **more: Any
    ) -> asyncio.Task[Any]:
        made.append(coroutine.__qualname__)
        return asyncio.Task(coroutine, loop=loop, **more)

    loop = asyncio.get_running_loop()
    before = loop.get_task_factory()
    loop.set_task_factory(makes)
    await asyncio.create_task(asyncio.sleep(0))
    got = [before, *made]
    assert got == [None, "sleep"]


def falls() -> None:
    raise RuntimeError("no room")


# asyncio tells the loop of this raise too, and it is that of no task.
async def test_a_callback_raises() -> None:
    asyncio.get_running_loop().call_soon(falls)
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1
