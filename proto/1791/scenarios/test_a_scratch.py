from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from again import replays


@contextmanager
def scratch() -> Iterator[Path]:
    path = Path("scratch.txt")
    path.write_text("a")
    try:
        yield path
    finally:
        path.unlink()


def test_a_with_removes_its_file() -> None:
    replays()
    with scratch() as path:
        got = path.read_text()
        assert len(got) == 1
        assert got == "a"


def test_no_file_is_left() -> None:
    got = Path("scratch.txt").exists()
    assert got is False
