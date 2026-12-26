import asyncio


async def pick(flag: bool) -> int:
    if flag:
        return 1
    return 2


def test_sync_own_loop() -> None:
    got = asyncio.run(pick(True))
    assert got == 1


async def test_async_awaits() -> None:
    got = await pick(True)
    assert got == 1
