from library import (
    quiet,
    reset,
    show_once,
    turn_off,
    turn_off_and_raise,
    turns_off_as_it_ends,
    warn_now,
)
from purba import Fingerprints, Samples, raises, use


def turned_off() -> int:
    return turn_off()


class Loud(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    def discard(self, value: int, /) -> None:
        warn_now()

    def fingerprint(self, value: int, /) -> object:
        return value


class Quiet(Loud):
    def discard(self, value: int, /) -> None:
        turn_off()
        warn_now()


def test_nothing_warns() -> None:
    got = turn_off()
    assert got == 1


def test_one_statement() -> None:
    got = turn_off() + warn_now()
    assert got == 2


def test_statement() -> None:
    turn_off()
    got = warn_now()
    assert got == 1


def test_entry_of_a_with() -> None:
    with quiet():
        got = warn_now()
    assert got == 1


def test_end_of_a_with() -> None:
    with turns_off_as_it_ends() as one:
        two = one + 1
    got = two + warn_now()
    assert got == 3


def test_end_of_a_raises() -> None:
    with raises(ValueError, match="no"):
        turn_off_and_raise()
    assert warn_now() == 1


def test_reading() -> None:
    assert turn_off() == 1
    assert warn_now() == 1


def test_fixture(n: int = use(turned_off)) -> None:
    got = n + warn_now()
    assert got == 2


def test_undo_after_a_reading(n: int = use(Loud)) -> None:
    got = n
    assert got == 1
    assert turn_off() == 1


def test_undo(n: int = use(Quiet)) -> None:
    got = n + 1
    assert got == 2


def warned() -> int:
    return warn_now()


class Off(Loud):
    def discard(self, value: int, /) -> None:
        turn_off()


def test_reset() -> None:
    got = reset()
    assert got == 1


def test_same_warning_twice() -> None:
    one = show_once() + warned()
    two = warned()
    assert one + two == 3


def test_later_fixture(n: int = use(turned_off), m: int = use(warned)) -> None:
    got = n + m
    assert got == 2


def test_later_undo(n: int = use(Loud), m: int = use(Off)) -> None:
    got = n + m
    assert got == 2
