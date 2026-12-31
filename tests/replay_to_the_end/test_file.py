from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from again import count, replayed


# Only the run of the case removes its file.
@contextmanager
def cache(run: int) -> Iterator[Path]:
    path = Path("cache.txt")
    path.write_text("a")
    yield path
    if run == 1:
        path.unlink()


def test_a_replay_leaves_a_file() -> None:
    replayed()
    with cache(count("file")) as path:
        assert path.name == "cache.txt"
        assert path.read_text() == "a"
        assert path.suffix == ".txt"


def test_next() -> None:
    got = Path("cache.txt").read_text()
    assert got == "a"
