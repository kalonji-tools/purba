"""A task that no call of the loop starts, or that only the standard library starts."""

import asyncio
import threading
from asyncio import StreamReader, StreamWriter

from purba import use

KEPT: list[object] = []


async def hangs() -> None:
    await asyncio.sleep(60)


async def test_by_its_class() -> None:
    KEPT.append(asyncio.Task(hangs()))
    got = 1
    assert got == 1


async def test_from_a_thread() -> None:
    loop = asyncio.get_running_loop()
    thread = threading.Thread(target=lambda: asyncio.run_coroutine_threadsafe(hangs(), loop))
    thread.start()
    thread.join()
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1


async def both() -> int:
    KEPT.append(asyncio.Task(asyncio.sleep(60)))
    KEPT.append(asyncio.create_task(hangs()))
    return 1


async def test_by_its_class_first(number: int = use(both)) -> None:
    got = number
    assert got == 1


async def waits(_: StreamReader, _writer: StreamWriter) -> None:
    await hangs()


async def raises(_: StreamReader, _writer: StreamWriter) -> None:
    raise RuntimeError("no room")


async def joins(handler: object) -> None:
    server = await asyncio.start_server(handler, "127.0.0.1", 0)
    _, writer = await asyncio.open_connection(*server.sockets[0].getsockname())
    await asyncio.sleep(0.01)
    writer.close()
    server.close()


async def test_of_a_server() -> None:
    await joins(waits)
    got = 1
    assert got == 1


async def test_of_a_server_that_raises() -> None:
    await joins(raises)
    got = 1
    assert got == 1


async def boom() -> None:
    raise RuntimeError("no room")


# purba does not see the raise while the code of the test holds the task.
async def test_by_its_class_that_raised() -> None:
    KEPT.append(asyncio.Task(boom()))
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1
