from collections.abc import AsyncIterator, Coroutine
from functools import partial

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


# A partial has no code of its own, so its line names no def. Its __name__
# keeps the address of the partial out of the line.
sized_pool = partial(pool)
sized_pool.__name__ = "sized_pool"  # type: ignore[attr-defined]
sized_lazy = partial(lazy)
sized_lazy.__name__ = "sized_lazy"  # type: ignore[attr-defined]


def test_sized(db: int = use(sized_pool)) -> None:
    got = db
    assert got == 1


def test_sized_lazy(db: int = use(sized_lazy)) -> None:
    got = db
    assert got == 1
