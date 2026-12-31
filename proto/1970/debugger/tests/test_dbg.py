import asyncio


async def fetch():
    await asyncio.sleep(0)
    return 3


async def test_debugger():
    breakpoint()
    got = await fetch()
    more = got + 1
    assert more == 4
    assert got == 3
