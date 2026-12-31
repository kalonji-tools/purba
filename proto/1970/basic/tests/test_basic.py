import asyncio
import contextvars

from purba import Checkpoints, Fingerprints, Samples, use

seen = contextvars.ContextVar("seen", default="none")


async def pool():
    await asyncio.sleep(0)
    seen.set("pool")
    return ["pool", asyncio.get_running_loop()]


def sync_reads_loop(pool=use(pool)):
    return asyncio.get_running_loop() is pool[1]


class Users(Checkpoints[list, int], Fingerprints):
    async def open(self, pool=use(pool)):
        await asyncio.sleep(0)
        return ["a"]

    async def checkpoint(self, users):
        await asyncio.sleep(0)
        return len(users)

    async def restore(self, users, mark):
        await asyncio.sleep(0)
        del users[mark:]

    async def fingerprint(self, users):
        await asyncio.sleep(0)
        return tuple(users)


class Temp(Samples[dict], Fingerprints):
    def sample(self):
        return {}

    async def discard(self, temp):
        await asyncio.sleep(0)
        temp.clear()

    def fingerprint(self, temp):
        return tuple(temp)


async def test_one(pool=use(pool)):
    await asyncio.sleep(0)
    assert pool[0] == "pool"
    assert seen.get() == "pool"


async def test_loop(same=use(sync_reads_loop)):
    here = [same, asyncio.get_running_loop().is_running()]
    assert here == [True, True]


async def test_users(users=use(Users)):
    users.append("b")
    await asyncio.sleep(0)
    assert users == ["a", "b"]
    assert len(users) == 2


async def test_temp(temp=use(Temp)):
    temp["x"] = 1
    assert temp == {"x": 1}


async def test_fails(users=use(Users)):
    got = await asyncio.sleep(0, 3)
    assert got == 4
    assert len(users) == 2


async def test_raises():
    await asyncio.sleep(0)
    raise ValueError("no")


async def test_await_in_expectation():
    assert await asyncio.sleep(0, 5) == 5
    assert await asyncio.sleep(0, 5) == 6


async def test_changes_in_reading(users=use(Users)):
    assert users.append("z") is None
    assert users == ["a"]
