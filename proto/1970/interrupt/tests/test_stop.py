import asyncio
import os
import signal
import sys
import time
from pathlib import Path

from purba import Fingerprints, Samples, raises, use

LOG = Path(os.environ["LOG"])


def say(words):
    with LOG.open("a") as log:
        log.write(words + "\n")


class Users(Samples[list], Fingerprints):
    async def sample(self):
        return []

    async def discard(self, users):
        await asyncio.sleep(0.01)
        say(f"discard {users}")

    def fingerprint(self, users):
        return tuple(users)


class Slow(Samples[list], Fingerprints):
    async def sample(self):
        return []

    async def discard(self, users):
        say("slow undo starts")
        await asyncio.sleep(1)
        say("slow undo ends")

    def fingerprint(self, users):
        return tuple(users)


async def deep():
    await asyncio.sleep(3)


async def slow():
    say("ready")
    await deep()
    return []


async def test_waits(users=use(Users)):
    users.append("waits")
    say("ready")
    try:
        await deep()
    finally:
        await asyncio.sleep(0)
        say("waits finally")
    assert users == ["waits"]


async def test_input(users=use(Users), slow=use(slow), other=use(Slow)):
    users.append("never")
    assert slow == []


async def test_undo(users=use(Users), slow=use(Slow)):
    users.append("undo")
    say("ready")
    assert users == ["undo"]


async def test_sleeps(users=use(Users)):
    users.append("sleeps")
    say("ready")
    time.sleep(1)
    await asyncio.sleep(0)
    say("never here")
    assert users == ["sleeps"]


async def test_swallows(users=use(Users)):
    users.append("swallows")
    say("ready")
    try:
        await deep()
    except asyncio.CancelledError as err:
        say(f"swallows {err}")
    assert users == ["swallows"]


async def leave():
    sys.exit(3)


async def test_exit_in_task(users=use(Users)):
    task = asyncio.create_task(leave())
    await asyncio.sleep(0.01)
    done = task.done()
    assert done is True


async def test_timeout():
    with raises(TimeoutError) as caught:
        async with asyncio.timeout(0.01):
            await asyncio.sleep(1)
    assert str(caught.value) == ""


async def test_own_handler():
    got = []
    loop = asyncio.get_running_loop()
    loop.add_signal_handler(signal.SIGINT, got.append, 1)
    os.kill(os.getpid(), signal.SIGINT)
    await asyncio.sleep(0.05)
    assert got == [1]


async def test_debugger():
    breakpoint()
    got = await asyncio.sleep(0, 3)
    assert got == 3
