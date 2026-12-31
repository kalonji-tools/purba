from collections.abc import Iterator
from contextlib import contextmanager

from again import replays


@contextmanager
def quiet() -> Iterator[None]:
    try:
        yield
    except ValueError:
        pass


def bad() -> int:
    raise ValueError("no")


# purba: suppress[swallowed-raise] the helper is under test
def test_a_with_swallows_the_raise() -> None:
    replays()
    with quiet():
        got = 1
        assert got == 1
        assert bad() == 1
