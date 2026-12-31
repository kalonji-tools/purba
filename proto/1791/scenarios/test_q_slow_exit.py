import os
import time
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from again import replays

FLAG = Path(os.environ["SCEN_FLAG"])


@contextmanager
def slow() -> Iterator[int]:
    again = FLAG.exists()
    FLAG.touch()
    yield 1
    if again:
        Path(os.environ["SCEN_FLAG"] + ".exit").touch()
        time.sleep(5)


def test_a_replay_leaves_its_with_slowly() -> None:
    replays()
    with slow() as got:
        assert got == 1
        assert got > 0


def test_next() -> None:
    got = 1
    assert got == 1
