import asyncio
import pathlib

MARKS = pathlib.Path("/tmp/claude-1812/marks-soft")


def mark(name: str) -> None:
    MARKS.mkdir(exist_ok=True)
    (MARKS / name).write_text("finally ran\n")


async def test_awaits() -> None:
    try:
        await asyncio.sleep(60)
    finally:
        mark("awaits")
    got = 1
    assert got == 1


async def test_spins() -> None:
    try:
        while True:
            pass
    finally:
        mark("spins")
    got = 1
    assert got == 1


async def test_swallows_cancel() -> None:
    try:
        await asyncio.sleep(60)
    except asyncio.CancelledError:
        mark("swallowed")
        await asyncio.sleep(60)
    got = 1
    assert got == 1


async def test_many_awaits() -> None:
    try:
        for _ in range(10**9):
            await asyncio.sleep(0)
    finally:
        mark("many")
    got = 1
    assert got == 1
