import asyncio


async def seven() -> int:
    return 7


async def test_plain() -> None:
    got = await seven()
    assert got == 7


async def test_run_until_complete() -> None:
    got = asyncio.get_event_loop().run_until_complete(seven())
    assert got == 7
