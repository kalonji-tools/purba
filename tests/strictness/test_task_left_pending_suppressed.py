import asyncio


# purba: suppress[task-left-pending] this case shows the departure
async def test_suppressed() -> None:
    asyncio.create_task(asyncio.sleep(60))
    got = await asyncio.sleep(0, 1)
    assert got == 1
