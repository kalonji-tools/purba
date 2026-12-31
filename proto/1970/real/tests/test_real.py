import asyncio
import contextvars
import os
import sys
import threading

from purba import Fingerprints, Samples, use

var = contextvars.ContextVar("var", default=0)


class Server(Samples[asyncio.Server], Fingerprints):
    async def sample(self):
        async def echo(reader, writer):
            writer.write(await reader.readline())
            await writer.drain()
            writer.close()

        return await asyncio.start_server(echo, "127.0.0.1", 0)

    async def discard(self, server):
        server.close()
        await server.wait_closed()

    def fingerprint(self, server):
        return server.is_serving()


async def test_echo(server=use(Server)):
    port = server.sockets[0].getsockname()[1]
    reader, writer = await asyncio.open_connection("127.0.0.1", port)
    writer.write(b"hello\n")
    line = await reader.readline()
    writer.close()
    await writer.wait_closed()
    assert line == b"hello\n"
    assert len(line) == 6


async def test_subprocess():
    process = await asyncio.create_subprocess_exec(
        sys.executable, "-c", "print(7)", stdout=asyncio.subprocess.PIPE
    )
    out, _ = await process.communicate()
    assert out == b"7\n"
    assert process.returncode == 0


async def test_executor():
    loop = asyncio.get_running_loop()
    name = await loop.run_in_executor(None, lambda: threading.current_thread().name)
    assert name.startswith("asyncio_0")
    assert len(name) == 9


async def test_fork():
    pid = os.fork()
    if pid == 0:
        os._exit(7)
    _, status = os.waitpid(pid, 0)
    assert os.waitstatus_to_exitcode(status) == 7


async def child():
    var.set(5)
    await asyncio.sleep(0)
    return var.get()


async def test_context():
    var.set(1)
    inner = await asyncio.create_task(child())
    assert inner == 5
    assert var.get() == 1


async def test_queue():
    queue = asyncio.Queue(1)
    seen = []

    async def consume():
        while (item := await queue.get()) is not None:
            seen.append(item)

    task = asyncio.create_task(consume())
    for item in (1, 2, None):
        await queue.put(item)
    await task
    assert seen == [1, 2]
    assert queue.empty()


async def test_uncancel():
    task = asyncio.current_task()
    assert task.cancelling() == 0
    assert len(asyncio.all_tasks()) == 1


async def test_random_loop():
    assert sys.version_info >= (3, 12)
    assert asyncio.get_running_loop().is_running() is True
