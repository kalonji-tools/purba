import asyncio

from purba import Fingerprints, Samples, use


# A server lives on the loop that starts it, and answers while that loop runs.
class Echo(Samples[asyncio.Server], Fingerprints[asyncio.Server]):
    async def sample(self) -> asyncio.Server:
        async def answers(reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
            writer.write(await reader.readline())
            writer.close()

        return await asyncio.start_server(answers, "127.0.0.1", 0)

    async def discard(self, value: asyncio.Server, /) -> None:
        value.close()
        await value.wait_closed()

    def fingerprint(self, value: asyncio.Server, /) -> object:
        return value.is_serving()


async def test_asks_a_server(server: asyncio.Server = use(Echo)) -> None:
    host, port = server.sockets[0].getsockname()
    reader, writer = await asyncio.open_connection(host, port)
    writer.write(b"book\n")
    line = await reader.readline()
    writer.close()
    assert line == b"book\n"
    assert len(line) == 5
