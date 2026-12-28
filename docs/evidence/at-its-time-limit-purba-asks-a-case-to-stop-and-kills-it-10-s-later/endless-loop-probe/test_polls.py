"""Tests that never end, and that wait in a loop of their own body."""

import asyncio
import time


def test_sync_sleeps() -> None:
    n = 0
    while n >= 0:
        time.sleep(0.05)
    assert n == 1


async def test_async_blocks() -> None:
    n = 0
    while n >= 0:
        time.sleep(0.05)
    assert n == 1


async def test_async_awaits() -> None:
    n = 0
    while n >= 0:
        await asyncio.sleep(0.05)
    assert n == 1
