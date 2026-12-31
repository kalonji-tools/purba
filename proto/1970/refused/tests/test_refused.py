import asyncio

from purba import Fingerprints, Samples, use


async def cache():
    return 1


def coro():
    return cache()


async def yields():
    await asyncio.sleep(0)
    yield 1


def nested():
    return asyncio.run(cache())


class Backend(Samples[list], Fingerprints):
    async def sample(self):
        return []

    async def discard(self, value):
        pass

    def fingerprint(self, value):
        return 1


class Plain(Samples[list], Fingerprints):
    def sample(self):
        return cache()

    def discard(self, value):
        pass

    def fingerprint(self, value):
        return 1


class Yields(Samples[list], Fingerprints):
    async def sample(self):
        yield 1

    async def discard(self, value):
        pass

    def fingerprint(self, value):
        return 1


def through(cache=use(cache)):
    return cache


def test_sync(cache=use(cache)):
    assert cache == 1


def test_sync_through(got=use(through)):
    assert got == 1


async def test_through(got=use(through)):
    more = await asyncio.sleep(0, got + 1)
    assert more == 2


async def test_coro(got=use(coro)):
    assert got == 1


async def test_yields(got=use(yields)):
    assert got == 1


async def test_nested(got=use(nested)):
    assert got == 1


def test_backend(got=use(Backend)):
    assert got == []


async def test_plain(got=use(Plain)):
    assert got == 1


async def test_yielding_stock(got=use(Yields)):
    assert got == 1


async def test_run():
    got = asyncio.run(cache())
    assert got == 1


async def test_until_complete():
    loop = asyncio.new_event_loop()
    try:
        got = loop.run_until_complete(cache())
    finally:
        loop.close()
    assert got == 1


async def test_forgot():
    cache()
    assert 1 + 1 == 2


async def test_generator():
    yield 1


async def test_all():
    got = [1, 2]
    assert all(await asyncio.sleep(0, x) == x for x in got)


async def test_return():
    await asyncio.sleep(0)
    return 1
