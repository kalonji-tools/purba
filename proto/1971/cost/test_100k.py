import asyncio


async def test_100k() -> None:
    got = 0
    for _ in range(1000):
        got += len(await asyncio.gather(*(asyncio.sleep(0) for _ in range(100))))
    assert got == 100_000
