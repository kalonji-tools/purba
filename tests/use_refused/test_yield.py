import sys
from collections.abc import Iterator
from contextlib import AbstractContextManager, contextmanager
from pathlib import Path

from kept import counted
from purba import use


def boom() -> int:
    raise ConnectionError("a fixture ran")


def temp_db() -> Iterator[Path]:
    path = Path("db.txt")
    yield path
    path.unlink()


def app(conn: Path = use(temp_db)) -> Path:
    return conn


def pool(conn: Path = use(app)) -> Path:
    return conn


# Its yield sits in a branch that never runs.
def never() -> Iterator[int]:
    if len(sys.argv) < 0:
        yield 1
    return iter([1])


@contextmanager
def opened() -> Iterator[int]:
    yield 1


def numbers() -> Iterator[int]:
    return (n for n in [1, 2])


def test_insert(n: int = use(boom), db: Path = use(temp_db)) -> None:
    got = db.name
    assert got == "db.txt"


def test_deep(n: int = use(boom), db: Path = use(app)) -> None:
    got = db.name
    assert got == "db.txt"


def test_deeper(db: Path = use(pool)) -> None:
    got = db.name
    assert got == "db.txt"


def test_never(n: Iterator[int] = use(never)) -> None:
    got = list(n)
    assert got == [1]


def test_both(n: int = use(boom), db: Path = use(temp_db), m: Iterator[int] = use(never)) -> None:
    got = db.name
    assert got == "db.txt"


def test_counted(n: Iterator[int] = use(counted)) -> None:
    got = list(n)
    assert got == [0, 1]


def test_opened(cm: AbstractContextManager[int] = use(opened)) -> None:
    got = type(cm).__name__
    assert got == "_GeneratorContextManager"


def test_numbers(n: Iterator[int] = use(numbers)) -> None:
    got = list(n)
    assert got == [1, 2]
