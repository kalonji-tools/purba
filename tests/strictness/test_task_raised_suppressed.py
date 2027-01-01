import asyncio

KEPT = []


async def boom() -> None:
    raise RuntimeError("no room")


# purba: suppress[task-raised] this case shows the departure
async def test_suppressed() -> None:
    KEPT.append(asyncio.create_task(boom()))
    got = await asyncio.sleep(0.01, 1)
    assert got == 1
