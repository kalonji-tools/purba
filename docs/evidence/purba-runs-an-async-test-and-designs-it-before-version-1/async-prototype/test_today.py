import asyncio


async def fetch() -> int:
    await asyncio.sleep(0.001)
    return 7


def test_run_inside() -> None:
    got = asyncio.run(fetch())
    assert got == 7
