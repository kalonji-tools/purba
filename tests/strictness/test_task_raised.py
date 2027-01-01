import asyncio

KEPT = []


async def boom() -> None:
    raise RuntimeError("no room")


async def test_refused() -> None:
    KEPT.append(asyncio.create_task(boom()))
    got = await asyncio.sleep(0.01, 1)
    assert got == 1
