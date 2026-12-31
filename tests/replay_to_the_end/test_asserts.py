from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from again import count, replayed


@contextmanager
def noted(run: int) -> Iterator[int]:
    yield run
    if run > 1:
        Path("../after").touch()


def checked(run: int) -> int:
    if run > 1:
        assert run > 0
    return 1


def test_a_replay_asserts_in_its_reading() -> None:
    replayed()
    with noted(count("asserts")) as run:
        assert run > 0
        assert checked(run) == 1
