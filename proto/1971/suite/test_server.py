"""A server of a stock, whose task for a connection starts while the test runs, and ends in the undo."""

import asyncio

from purba import Fingerprints, Samples, use


class KeepAlive(Samples[asyncio.Server], Fingerprints[asyncio.Server]):
    """Its handler answers each line of a connection, until the undo closes it."""

    def __init__(self) -> None:
        self.writers: list[asyncio.StreamWriter] = []

    async def sample(self) -> asyncio.Server:
        async def answers(reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
            self.writers.append(writer)
            while line := await reader.readline():
                writer.write(line)

        return await asyncio.start_server(answers, "127.0.0.1", 0)

    async def discard(self, value: asyncio.Server, /) -> None:
        value.close()
        for writer in self.writers:
            writer.close()
        await asyncio.sleep(0.01)

    def fingerprint(self, value: asyncio.Server, /) -> object:
        return value.is_serving()


async def connected(server: asyncio.Server = use(KeepAlive)) -> tuple[object, object]:
    host, port = server.sockets[0].getsockname()
    return await asyncio.open_connection(host, port)


# The test asks a server that the stock holds, and leaves the connection for the undo.
async def test_server_keeps_a_connection(server: asyncio.Server = use(KeepAlive)) -> None:
    host, port = server.sockets[0].getsockname()
    reader, writer = await asyncio.open_connection(host, port)
    writer.write(b"book\n")
    line = await reader.readline()
    assert line == b"book\n"


jobs: "asyncio.Queue[int]" = asyncio.Queue()


async def work(queue: "asyncio.Queue[int]", done: list[int]) -> None:
    async def one(job: int) -> None:
        await asyncio.sleep(30)
        done.append(job)

    running = set()
    while True:
        running.add(asyncio.get_running_loop().create_task(one(await queue.get())))


class Worker(Samples["asyncio.Queue[int]"], Fingerprints["asyncio.Queue[int]"]):
    """A worker that starts a task for each job, and stops in the undo."""

    async def sample(self) -> "asyncio.Queue[int]":
        queue: asyncio.Queue[int] = asyncio.Queue()
        self.task = asyncio.get_running_loop().create_task(work(queue, []))
        return queue

    async def discard(self, value: "asyncio.Queue[int]", /) -> None:
        self.task.cancel()
        await asyncio.gather(self.task, return_exceptions=True)

    def fingerprint(self, value: "asyncio.Queue[int]", /) -> object:
        return 0


# The worker of the stock starts a task for a job of the test, and no one ends that task.
async def test_worker_leaves_a_job(queue: "asyncio.Queue[int]" = use(Worker)) -> None:
    queue.put_nowait(1)
    await asyncio.sleep(0.01)
    left = queue.qsize()
    assert left == 0
