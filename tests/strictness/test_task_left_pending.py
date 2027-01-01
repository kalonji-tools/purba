import asyncio


async def test_refused() -> None:
    asyncio.create_task(asyncio.sleep(60))
    got = await asyncio.sleep(0, 1)
    assert got == 1
