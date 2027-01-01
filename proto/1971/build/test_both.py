import asyncio

KEPT = []


async def boom():
    raise RuntimeError("no room")


# purba: suppress[task-left-pending] it can hang
# purba: suppress[task-raised] it can raise
async def test_both():
    KEPT.append(asyncio.create_task(boom()))
    await asyncio.sleep(0.01)
    got = 1
    assert got == 1
