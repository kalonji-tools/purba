import asyncio
import sys
import threading

SEEN = []


def trace(frame, event, arg):
    if event == "call":
        SEEN.append(f"{frame.f_code.co_filename.rpartition('/')[2]}:{frame.f_code.co_name}")


async def fetch():
    await asyncio.sleep(0)
    return 3


async def test_trace():
    sys.settrace(trace)
    got = await asyncio.create_task(fetch())
    sys.settrace(None)
    print(SEEN)
    assert got == 3
