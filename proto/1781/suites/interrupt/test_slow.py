import asyncio


async def test_0() -> None:
    await asyncio.sleep(3)
    got = 1
    assert got == 1


async def test_1() -> None:
    await asyncio.sleep(3)
    got = 1
    assert got == 1
