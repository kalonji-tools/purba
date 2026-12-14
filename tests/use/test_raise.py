from pathlib import Path

from purba import use


def db() -> int:
    raise ConnectionError("no")


def test_join(n: int = use(db)) -> None:
    Path("called").touch()
    got = n
    assert got == 1


def test_other() -> None:
    total = 1
    assert total == 1
