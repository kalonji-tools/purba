import os
from collections.abc import Iterator
from contextlib import contextmanager

from again import count, replayed


# Each run but that of the case ends itself after its reading.
@contextmanager
def ending(run: int) -> Iterator[int]:
    yield run
    if run > 1:
        os._exit(3)


def test_a_replay_ends_itself() -> None:
    replayed()
    with ending(count("ends")) as run:
        assert run > 0
        assert run < 9
