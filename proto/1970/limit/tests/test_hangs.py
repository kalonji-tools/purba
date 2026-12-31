import asyncio

from purba import Fingerprints, Samples, use


class Hangs(Samples[list], Fingerprints):
    calls = 0

    async def sample(self):
        return []

    async def discard(self, users):
        users.clear()

    async def fingerprint(self, users):
        Hangs.calls += 1
        if Hangs.calls == 3:
            await asyncio.sleep(60)
        return tuple(users)


class Door:
    async def __aenter__(self):
        await asyncio.sleep(60)

    async def __aexit__(self, *args):
        pass


async def test_print_hangs(users=use(Hangs)):
    users.append(1)
    assert users == [1]
    assert len(users) == 1


async def test_entry_hangs():
    async with Door():
        got = 1
    assert got == 1


async def ignores():
    while True:
        try:
            await asyncio.sleep(60)
        except asyncio.CancelledError as err:
            print("ignored", str(err))


async def stubborn():
    return asyncio.create_task(ignores())


async def test_leaves_one_that_ignores(task=use(stubborn)):
    await asyncio.sleep(0)
    done = task.done()
    assert done is False
