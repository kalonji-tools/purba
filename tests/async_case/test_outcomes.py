import asyncio
import functools
import sys
import warnings
from collections.abc import Callable, Coroutine

from own import Books, Notes, double
from purba import case, raises, skip_if, use, warns


async def test_passes() -> None:
    got = await double(2)
    assert got == 4


async def test_fails(books: list[str] = use(Books)) -> None:
    got = await double(2)
    assert got == 5
    assert books == ["a"]
    assert len(books) == 2


async def test_raises() -> None:
    await double(-1)
    assert 1 == 1


async def test_awaits_in_expectations() -> None:
    assert await double(2) == 4
    assert await double(2) == 5
    assert await double(-1) == 4


async def test_reads_in_order(books: list[str] = use(Books)) -> None:
    assert books == ["a"]
    assert all(len(book) == 1 for book in books)
    assert any(book == "b" for book in books)


async def test_changes_in_reading(books: list[str] = use(Books)) -> None:
    assert books.append("b") is None
    assert books == ["a"]


async def test_doubles(number: int, want: int) -> None:
    got = await double(number)
    assert got == want


one = case(test_doubles, number=1, want=2)
two = case(test_doubles, number=2, want=5)


async def test_expects_a_raise() -> None:
    with raises(ValueError, match="below"):
        await double(-1)


async def test_misses_a_raise() -> None:
    with raises(ValueError, match="below"):
        await double(1)


async def bends() -> None:
    await asyncio.sleep(0)
    warnings.warn("a bent page", UserWarning, stacklevel=1)


async def test_expects_a_warning() -> None:
    with warns(UserWarning, match="bent"):
        await bends()


async def test_warns_alone() -> None:
    await bends()
    assert 1 == 1


async def test_warns_in_a_task() -> None:
    await asyncio.create_task(bends())
    assert 1 == 1


class Falls(Notes):
    async def discard(self, value: list[str], /) -> None:
        await asyncio.sleep(0)
        raise OSError("the shelf fell")


class Blurs(Notes):
    async def fingerprint(self, value: list[str], /) -> object:
        await asyncio.sleep(0)
        raise OSError("no print")


class More(Books):
    pass


async def test_undo_raises(notes: list[str] = use(Falls)) -> None:
    assert notes == []


async def test_fingerprint_raises(notes: list[str] = use(Blurs)) -> None:
    assert notes == []


async def test_second_stock_changes(
    books: list[str] = use(Books), more: list[str] = use(More)
) -> None:
    assert more.append("b") is None
    assert books == ["a"]


class Checked(Notes):
    def fingerprint(self, value: list[str], /) -> object:
        assert isinstance(value, list), "no list"
        return tuple(value)


class CheckedLater(Notes):
    async def fingerprint(self, value: list[str], /) -> object:
        await asyncio.sleep(0)
        assert isinstance(value, list), "no list"
        return tuple(value)


# An assert inside a reading is a breach, and a fingerprint runs outside each reading.
async def test_fingerprints_assert(
    notes: list[str] = use(Checked), later: list[str] = use(CheckedLater)
) -> None:
    assert notes == []
    assert later == []


def wrapped(test: Callable[[], Coroutine[None, None, None]]) -> Callable[[], object]:
    @functools.wraps(test)
    def gives() -> object:
        return test()

    return gives


# purba: suppress[foreign-decorator] the wrapper gives the coroutine of the test
@wrapped
async def test_wrapped() -> None:
    got = await double(2)
    assert got == 5


@skip_if(sys.platform != "none", "the shop is closed")
async def test_skipped() -> None:
    got = await double(2)
    assert got == 5


# purba: known_failure[the shop rounds down]
async def test_known_failure() -> None:
    got = await double(2)
    assert got == 5
