"""A right suite of websockets: a stock holds the server, and the test opens and closes a client."""

from websockets.asyncio.client import connect
from websockets.asyncio.server import Server, ServerConnection, serve

from purba import Fingerprints, Samples, use


async def echoes(socket: ServerConnection) -> None:
    async for line in socket:
        await socket.send(line)


class Echo(Samples[Server], Fingerprints[Server]):
    async def sample(self) -> Server:
        return await serve(echoes, "127.0.0.1", 0)

    async def discard(self, value: Server, /) -> None:
        value.close()
        await value.wait_closed()

    def fingerprint(self, value: Server, /) -> object:
        return value.is_serving()


async def test_closes_its_client(server: Server = use(Echo)) -> None:
    port = server.sockets[0].getsockname()[1]
    async with connect(f"ws://127.0.0.1:{port}") as socket:
        await socket.send("book")
        got = await socket.recv()
    assert got == "book"


class Client(Samples[dict[int, object]], Fingerprints[dict[int, object]]):
    """The clients that a test opens, which the undo closes."""

    async def sample(self) -> dict[int, object]:
        return {}

    async def discard(self, value: dict[int, object], /) -> None:
        for socket in value.values():
            await socket.close()

    def fingerprint(self, value: dict[int, object], /) -> object:
        return len(value)


async def test_leaves_its_client(
    server: Server = use(Echo), clients: dict[int, object] = use(Client)
) -> None:
    port = server.sockets[0].getsockname()[1]
    clients[port] = socket = await connect(f"ws://127.0.0.1:{port}")
    await socket.send("book")
    got = await socket.recv()
    assert got == "book"
