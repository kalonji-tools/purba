import asyncio
import contextlib
import warnings

from purba import Fingerprints, Samples, case, raises, use, warns


class Session:
    """As aiohttp's ClientSession: its plain entry refuses."""

    def __init__(self):
        self.closed = False

    def __enter__(self):
        raise TypeError("Use async with instead")

    def __exit__(self, *args):
        pass

    async def __aenter__(self):
        await asyncio.sleep(0)
        return self

    async def __aexit__(self, *args):
        await asyncio.sleep(0)
        self.closed = True


class Swallows:
    async def __aenter__(self):
        return self

    async def __aexit__(self, *args):
        await asyncio.sleep(0)
        return True


class BadExit:
    async def __aenter__(self):
        return self

    async def __aexit__(self, *args):
        await asyncio.sleep(0)
        raise OSError("bad exit")


class BadEntry:
    async def __aenter__(self):
        await asyncio.sleep(0)
        raise OSError("bad entry")

    async def __aexit__(self, *args):
        pass


class NotAsync:
    def __enter__(self):
        return self

    def __exit__(self, *args):
        pass


class Users(Samples[list], Fingerprints):
    async def sample(self):
        return []

    async def discard(self, users):
        users.clear()

    async def fingerprint(self, users):
        await asyncio.sleep(0)
        if "boom" in users:
            raise KeyError("rows")
        return tuple(users)


def session():
    return Session()


async def test_session(session=use(session)):
    async with session as same:
        closed = same.closed
    assert session.closed is True
    assert closed is False


async def test_expectation_inside():
    async with Session() as session:
        assert session.closed is False


async def test_expectation_fails_inside():
    async with Session() as session:
        assert session.closed is True


async def test_swallows_a_raise():
    async with Swallows():
        raise ValueError("lost")
    assert 1 + 1 == 2


async def test_swallows_in_reading():
    async with Swallows():
        assert int("x") == 1


async def test_bad_exit():
    async with BadExit():
        got = 1
    assert got == 1


async def test_bad_entry():
    async with BadEntry():
        got = 1
    assert got == 1


async def test_not_async():
    async with NotAsync():
        got = 1
    assert got == 1


async def test_two():
    async with Session() as one, Session() as two:
        await asyncio.sleep(0)
    assert one.closed is True
    assert two.closed is True


async def test_exit_stack():
    async with contextlib.AsyncExitStack() as stack:
        session = await stack.enter_async_context(Session())
    assert session.closed is True


async def test_reading_raises(users=use(Users)):
    users.append("boom")
    assert users == ["boom"]


async def fetch(n):
    await asyncio.sleep(0)
    if n < 0:
        raise ValueError("negative")
    return n * 2


async def test_double(n, want):
    got = await fetch(n)
    assert got == want


one = case(test_double, 1, want=2)
two = case(test_double, n=2, want=5)


async def test_raises():
    with raises(ValueError, match="negative"):
        await fetch(-1)


async def test_raises_not():
    with raises(ValueError, match="negative"):
        await fetch(1)


async def noisy():
    await asyncio.sleep(0)
    warnings.warn("old", DeprecationWarning, stacklevel=1)
    return 1


async def test_warns():
    with warns(DeprecationWarning, match="old"):
        await noisy()


async def test_noisy():
    got = await noisy()
    assert got == 1


async def test_noisy_task():
    task = asyncio.create_task(noisy())
    got = await task
    assert got == 1


async def test_try():
    try:
        await fetch(-1)
    except ValueError as err:
        said = str(err)
    assert said == "negative"


async def test_in_order():
    got = [1]
    assert got == [1]
    assert await asyncio.sleep(0, got) == [1]
    assert all(x == 1 for x in got)
    assert any(x == 2 for x in got)


async def test_walrus_await():
    got = [await fetch(n) for n in range(3)]
    assert got == [0, 2, 4]
