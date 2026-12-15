from collections.abc import AsyncIterator, Coroutine

from kept import Kept, later
from purba import use


def boom() -> int:
    raise ConnectionError("a fixture ran")


async def pool() -> int:
    return 1


async def rows() -> AsyncIterator[int]:
    yield 1


def lazy() -> Coroutine[None, None, int]:
    return later()


def stream() -> AsyncIterator[int]:
    return rows()


def test_query(n: int = use(boom), db: int = use(pool)) -> None:
    got = db
    assert got == 1


def test_rows(r: AsyncIterator[int] = use(rows)) -> None:
    got = r
    assert got == 1


def test_lazy(kept: int = use(Kept), db: int = use(lazy), n: int = use(boom)) -> None:
    got = db
    assert got == 1


def test_stream(r: AsyncIterator[int] = use(stream)) -> None:
    got = r
    assert got == 1
