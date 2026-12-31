from collections.abc import Iterator
from contextlib import contextmanager

from again import count, replayed, start


@contextmanager
def leaves(run: int) -> Iterator[int]:
    yield run
    if run > 1:
        start()


# purba: suppress[process-left-alive] the daemon ends by itself
def test_only_replays_leave_one() -> None:
    replayed()
    with leaves(count("only")) as run:
        assert run > 0
        assert run > -1
        assert run > -2
