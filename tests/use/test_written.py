from collections.abc import Iterator
from contextlib import AbstractContextManager, contextmanager
from pathlib import Path

from purba import use


def listed(urls: list[str]) -> int:
    return len(urls)


@contextmanager
def opened(path: str) -> Iterator[str]:
    yield path


def located(where: Path) -> int:
    return len(where.parts)


def test_listed(n: int = use(listed)) -> None:
    got = n
    assert got == 1


def test_opened(handle: AbstractContextManager[str] = use(opened)) -> None:
    got = handle
    assert got is not None


def test_located(n: int = use(located)) -> None:
    got = n
    assert got == 1
