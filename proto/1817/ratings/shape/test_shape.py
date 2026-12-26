import asyncio


async def fetch() -> int:
    await asyncio.sleep(0.001)
    return 7


def test_nested_worker() -> None:
    got = []

    async def worker() -> None:
        got.append(await fetch())

    asyncio.run(worker())
    assert got == [7]


async def test_awaits() -> None:
    got = await fetch()
    assert got == 7
