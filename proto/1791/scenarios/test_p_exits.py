import os
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from again import replays

FLAG = Path(os.environ["SCEN_FLAG"])


@contextmanager
def ends() -> Iterator[int]:
    again = FLAG.exists()
    FLAG.touch()
    yield 1
    if again:
        os._exit(3)


def test_only_a_replay_ends_itself_after_its_reading() -> None:
    replays()
    with ends() as got:
        assert got == 1
        assert got > 0
