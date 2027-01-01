import asyncio
import contextlib
import types
from collections.abc import Generator
from typing import Self

from own import Books, double
from purba import raises, use


class Shop:
    open = False

    async def __aenter__(self) -> Self:
        await asyncio.sleep(0)
        self.open = True
        return self

    async def __aexit__(self, *raised: object) -> bool | None:
        await asyncio.sleep(0)
        self.open = False
        return None


class Swallows(Shop):
    async def __aexit__(self, *raised: object) -> bool | None:
        await asyncio.sleep(0)
        return True


class Jammed(Shop):
    async def __aenter__(self) -> Self:
        await asyncio.sleep(0)
        raise OSError("the door jams")


class Stuck(Shop):
    async def __aexit__(self, *raised: object) -> bool | None:
        await asyncio.sleep(0)
        raise OSError("the door sticks")


async def test_reads_inside_and_after() -> None:
    async with Shop() as shop, Shop() as other:
        assert shop.open is True
        assert other.open is True
    assert shop.open is False
    assert other.open is False


async def test_fails_inside() -> None:
    async with Shop() as shop:
        assert shop.open is False


async def test_entry_raises() -> None:
    async with Jammed():
        got = 1
    assert got == 1


async def test_cleanup_raises() -> None:
    async with Stuck():
        got = 1
    assert got == 1


async def test_swallows_a_reading() -> None:
    async with Swallows():
        assert await double(-1) == 1


async def test_group_raises() -> None:
    async with asyncio.TaskGroup() as group:
        group.create_task(double(-1))
    assert 1 == 1


async def test_stack(books: list[str] = use(Books)) -> None:
    async with contextlib.AsyncExitStack() as stack:
        shop = await stack.enter_async_context(Shop())
        books.append("b")
    assert shop.open is False
    assert books == ["a", "b"]


async def test_timeout() -> None:
    with raises(TimeoutError) as caught:
        async with asyncio.timeout(0.01):
            await asyncio.sleep(60)
    assert str(caught.value) == ""


async def test_body_raises() -> None:
    lock = asyncio.Lock()
    with raises(ValueError, match="below"):
        async with lock:
            await double(-1)
    assert lock.locked() is False


# Python awaits its entry, though it has no `__await__`.
class Old(Shop):
    @types.coroutine
    def __aenter__(self) -> Generator[None, None, int]:  # type: ignore[override]
        yield
        return 1


async def test_entry_is_a_generator() -> None:
    async with Old() as got:
        assert got == 1


class Plain(Shop):
    def __aenter__(self) -> int:  # type: ignore[override]
        return 1


async def test_entry_gives_no_awaitable() -> None:
    async with Plain() as got:  # type: ignore[misc]
        assert got == 1


class Checked(Shop):
    async def __aexit__(self, *raised: object) -> bool | None:
        assert self.open is True
        return await super().__aexit__(*raised)


async def test_cleanup_asserts() -> None:
    async with Checked() as shop:
        got = shop.open
    assert got is True


async def visits() -> bool:
    async with Shop() as shop:
        return shop.open


async def test_helper() -> None:
    got = await visits()
    assert got is True


def test_helper_of_a_sync_test() -> None:
    got = asyncio.run(visits())
    assert got is True


async def catches() -> bool:
    try:
        async with Shop():
            return await double(-1) == 1
    except ValueError:
        return False


def test_helper_of_a_sync_test_catches() -> None:
    got = asyncio.run(catches())
    assert got is False
