import asyncio


async def goes_on() -> int:
    while True:
        try:
            await asyncio.sleep(60)
        except asyncio.CancelledError:
            pass


async def test_goes_on() -> None:
    assert await goes_on() == 1


async def test_ends() -> None:
    assert 1 == 1
