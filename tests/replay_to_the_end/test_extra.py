from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from again import count, replayed

SEEN = []


def add() -> int:
    SEEN.append(1)
    return len(SEEN)


# The third run is the first extra run.
@contextmanager
def leaves(run: int) -> Iterator[int]:
    yield run
    if run > 2:
        Path("extra.txt").write_text("a")


def test_differs() -> None:
    replayed()
    with leaves(count("extra")):
        assert add() == 1
        assert len(SEEN) == 1


def test_next() -> None:
    got = Path("extra.txt").exists()
    assert got is True
