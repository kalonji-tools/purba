import asyncio
import os

import forks
from purba import Fingerprints, Samples, use


class Users(Samples[list], Fingerprints):
    async def sample(self):
        return []

    async def discard(self, users):
        os.write(1, b"discard\n")

    def fingerprint(self, users):
        return tuple(users)


async def test_child_returns(users=use(Users)):
    pid = os.fork()
    users.append(pid == 0)
    await asyncio.to_thread(len, users)
    forks.wait_for(pid)
    got = await asyncio.to_thread(len, users)
    assert got == 1
