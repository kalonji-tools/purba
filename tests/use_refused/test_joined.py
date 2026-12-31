from collections.abc import Iterator
from pathlib import Path

from kept import Sized
from purba import use


def temp_db() -> Iterator[Path]:
    path = Path("../db.txt")
    yield path
    path.unlink()


def stocked(books: tuple[str, ...] = ("Dune",)) -> list[str]:
    return list(books)


def cat(library: list[str] = use(stocked, ("Emma",))) -> str:
    return library[0]


def no_default(url: str) -> str:
    return url


# The walk meets the stock first, so its faults lead, before the yield.
def test_joined(
    size: int = use(Sized, 3), db: Path = use(temp_db), member: str = use(cat, membr="Emma")
) -> None:
    got = member
    assert got == "Emma"


# A parameter with no default stops the walk, so its line stands alone.
def test_stop(db: Path = use(temp_db), url: str = use(no_default)) -> None:
    got = url
    assert got == ""
