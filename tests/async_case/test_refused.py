import asyncio
from collections.abc import AsyncIterator

from own import double
from purba import use


async def test_generator() -> AsyncIterator[int]:
    yield 1


async def test_awaits_in_all() -> None:
    got = [1, 2]
    assert all(await double(number) == 2 for number in got)


async def test_returns() -> int:
    return await double(1)


def nested() -> int:
    return asyncio.run(double(1))


async def test_runs_a_loop_in_an_input(got: int = use(nested)) -> None:
    assert got == 2


async def test_runs_a_loop() -> None:
    got = asyncio.run(double(1))
    assert got == 2


async def test_forgets_an_await() -> None:
    double(1)
    assert 1 == 1


async def test_runs_the_loop_of_the_case() -> None:
    got = asyncio.get_running_loop().run_until_complete(double(1))
    assert got == 2
