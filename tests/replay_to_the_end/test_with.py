import contextlib
from collections.abc import Iterator

from again import count, replayed


def late(run: int) -> int:
    if run > 1:
        raise ValueError("only when read alone")
    return 1


def test_a_with_swallows_the_raise() -> None:
    run = count("swallows")
    replayed()
    with contextlib.suppress(ValueError):
        assert run > 0
        assert late(run) == 1


@contextlib.contextmanager
def raises(run: int) -> Iterator[int]:
    yield 1
    if run > 1:
        raise RuntimeError("after the reading")


def test_a_raise_follows_a_reading_that_fails() -> None:
    run = count("fails")
    replayed()
    with raises(run) as one:
        assert one == 1
        assert one == 2
