from kept import Sized, Two
from purba import case, use


def boom() -> int:
    raise ConnectionError("a fixture ran")


def holder(size: int = use(Sized, size=3)) -> int:
    return size


def test_key(n: int = use(boom), size: int = use(Sized, size=3)) -> None:
    got = size
    assert got == 3


def test_place(size: int = use(Sized, 3)) -> None:
    got = size
    assert got == 3


def test_fixture(size: int = use(holder)) -> None:
    got = size
    assert got == 3


def test_case(size: int, want: int) -> None:
    got = size
    assert got == want


big = case(test_case, size=use(Sized, size=3), want=3)


def test_two(size: int = use(Two, size=2, colour=3)) -> None:
    got = size
    assert got == 5
