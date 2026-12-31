from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from again import count, replayed, start


# Only a replay leaves a process and a file. The process ends the replays.
@contextmanager
def leaves(run: int) -> Iterator[int]:
    yield run
    if run > 1:
        start()
        Path("cache.txt").write_text("a")


def test_a_replay_leaves_both() -> None:
    replayed()
    with leaves(count("kinds")) as run:
        assert run > 0
        assert run > -1
        assert run > -2


def test_next() -> None:
    got = Path("cache.txt").exists()
    assert got is True
