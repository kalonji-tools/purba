import asyncio

from purba import use


async def seven() -> int:
    await asyncio.sleep(0)
    return 7


def doubled(n: int = use(seven)) -> int:
    return n * 2


def lazy() -> object:
    return seven()


def test_sync_names_async(n: int = use(seven)) -> None:
    got = n + 0
    assert got == 7


async def test_sync_fixture_names_async(n: int = use(doubled)) -> None:
    got = n + 0
    assert got == 14


async def test_sync_fixture_gives_coroutine(n: object = use(lazy)) -> None:
    got = n
    assert got == 7


async def test_stray_pending() -> None:
    asyncio.create_task(asyncio.sleep(10))
    got = 1
    assert got == 1


async def test_stray_raises() -> None:
    async def boom() -> None:
        raise RuntimeError("stray")

    asyncio.create_task(boom())
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1


async def agen():
    yield 1


async def test_async_generator_fixture(n: int = use(agen)) -> None:
    got = n
    assert got == 1
