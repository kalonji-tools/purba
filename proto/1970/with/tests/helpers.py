import asyncio


async def fetch(n):
    await asyncio.sleep(0)
    if n < 0:
        raise ValueError("negative")
    return n * 2
