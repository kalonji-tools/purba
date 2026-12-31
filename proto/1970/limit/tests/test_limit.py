import asyncio
import os
import time
from pathlib import Path

from purba import Fingerprints, Samples, use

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


async def deep():
    await asyncio.sleep(60)


async def slow():
    await deep()
    return []


async def test_waits(users=use(Users)):
    users.append("waits")
    try:
        await deep()
    finally:
        await asyncio.sleep(0)
        say("waits finally")
    assert users == ["waits"]


async def test_spins(users=use(Users)):
    users.append("spins")
    try:
        while True:
            pass
    finally:
        await asyncio.sleep(0.01)
        say("spins finally")
    assert users == ["spins"]


async def test_other_task_spins(users=use(Users)):
    users.append("other")

    async def spin():
        time.sleep(60)

    try:
        await asyncio.gather(spin(), deep())
    finally:
        say("other finally")
    assert users == ["other"]


async def test_swallows(users=use(Users)):
    users.append("swallows")
    while True:
        try:
            await deep()
        except asyncio.CancelledError as err:
            say(f"swallowed {err}")
    assert users == ["swallows"]


async def test_input(users=use(Users), slow=use(slow)):
    assert slow == []
    assert users == []


async def test_group(users=use(Users)):
    users.append("group")
    async with asyncio.TaskGroup() as group:
        group.create_task(deep())
    assert users == ["group"]
