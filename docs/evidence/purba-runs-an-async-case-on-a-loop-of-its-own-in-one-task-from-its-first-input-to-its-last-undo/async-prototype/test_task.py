import asyncio
import contextvars

from purba import use

VAR: contextvars.ContextVar[int] = contextvars.ContextVar("VAR")


async def future() -> asyncio.Future[int]:
    made = asyncio.get_running_loop().create_future()
    asyncio.get_running_loop().call_later(0.01, made.set_result, 7)
    return made


async def setting() -> str:
    VAR.set(7)
    return "set"


async def task() -> asyncio.Task[object] | None:
    return asyncio.current_task()


async def server() -> int:
    async def greet(_: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
        writer.write(b"hi\n")
        await writer.drain()
        writer.close()

    started = await asyncio.start_server(greet, "127.0.0.1", 0)
    return started.sockets[0].getsockname()[1]


async def deadline() -> object:
    scope = asyncio.timeout(0.05)
    await scope.__aenter__()
    return scope


async def test_loop_bound(made: asyncio.Future[int] = use(future)) -> None:
    got = await made
    assert got == 7


async def test_contextvar(_: str = use(setting)) -> None:
    got = VAR.get(0)
    assert got == 7


async def test_same_task(built: asyncio.Task[object] | None = use(task)) -> None:
    same = asyncio.current_task() is built
    assert same is True


async def test_server_task(port: int = use(server)) -> None:
    reader, writer = await asyncio.open_connection("127.0.0.1", port)
    line = await reader.readline()
    writer.close()
    assert line == b"hi\n"


async def test_deadline(_: object = use(deadline)) -> None:
    await asyncio.sleep(0.2)
    got = "slept"
    assert got == "slept"
