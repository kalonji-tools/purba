import asyncio

from purba import use

ORDER: list[str] = []


async def first_async() -> str:
    ORDER.append("first, async")
    await asyncio.sleep(0)
    return "a"


def second_sync() -> str:
    ORDER.append("second, sync")
    return "s"


def loop_of() -> object:
    return asyncio.get_running_loop()


async def seven() -> int:
    await asyncio.sleep(0)
    return 7


def doubled(n: int = use(seven)) -> int:
    return n * 2


def lazy() -> object:
    return seven()


async def agen():
    yield 1


def opens_loop() -> int:
    return asyncio.run(seven())


async def test_order(a: str = use(first_async), s: str = use(second_sync)) -> None:
    got = list(ORDER)
    assert got == ["first, async", "second, sync"]


async def test_sync_fixture_in_task(loop: object = use(loop_of)) -> None:
    same = asyncio.get_running_loop() is loop
    assert same is True


def test_sync_names_async(n: int = use(seven)) -> None:
    got = n + 0
    assert got == 7


async def test_sync_fixture_names_async(n: int = use(doubled)) -> None:
    got = n + 0
    assert got == 14


async def test_sync_fixture_gives_coroutine(n: object = use(lazy)) -> None:
    got = n
    assert got == 7


async def test_async_generator_fixture(n: int = use(agen)) -> None:
    got = n
    assert got == 1


async def test_runs_own_loop() -> None:
    got = asyncio.run(seven())
    assert got == 7


async def test_fixture_runs_own_loop(n: int = use(opens_loop)) -> None:
    got = n
    assert got == 7
