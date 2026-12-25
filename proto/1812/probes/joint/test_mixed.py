import asyncio
import pathlib
import signal
import subprocess
import time

MARKS = pathlib.Path("/tmp/claude-1812/marks")


def mark(name: str) -> None:
    MARKS.mkdir(exist_ok=True)
    (MARKS / name).write_text("undo ran\n")


def test_sync_0() -> None:
    time.sleep(0.2)
    got = 1
    assert got == 1


def test_sync_1() -> None:
    time.sleep(0.2)
    got = 1
    assert got == 1


async def test_async_0() -> None:
    await asyncio.sleep(0.2)
    got = 1
    assert got == 1


async def test_async_1() -> None:
    await asyncio.sleep(0.2)
    got = 1
    assert got == 1


async def test_async_fails() -> None:
    await asyncio.sleep(0.05)
    got = 1
    assert got == 2


def test_hang_sync() -> None:
    try:
        time.sleep(60)
    finally:
        mark("sync")
    got = 1
    assert got == 1


async def test_hang_async() -> None:
    try:
        await asyncio.sleep(60)
    finally:
        mark("async")
    got = 1
    assert got == 1


def test_hang_swallows() -> None:
    try:
        time.sleep(60)
    except Exception:
        mark("swallowed")
    got = 1
    assert got == 1


def test_hang_masked() -> None:
    signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGUSR1})
    time.sleep(60)
    got = 1
    assert got == 1


def test_hang_with_child() -> None:
    subprocess.Popen(["sleep", "61"])
    time.sleep(60)
    got = 1
    assert got == 1


def test_leaves_child() -> None:
    child = subprocess.Popen(["sleep", "62"])
    child.returncode = 0  # keep ResourceWarning quiet: the zygote ends it
    got = 1
    assert got == 1
