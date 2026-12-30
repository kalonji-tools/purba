import sys
import warnings
from contextlib import nullcontext

import held
from library import edit, edits_as_it_begins, import_once, turn_off, warn_now
from made import edited_elsewhere
from purba import Fingerprints, Samples, raises, skip_if, use


def edited() -> int:
    warnings.filters.insert(0, ("ignore", None, Warning, None, 0))
    return warn_now()


def edited_after_a_library() -> int:
    turn_off()
    return edited()


def edited_before_a_library() -> int:
    edited()
    return turn_off()


def edits_and_raises() -> int:
    edited()
    raise ValueError("no")


class Undo(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    def discard(self, value: int, /) -> None:
        edited()

    def fingerprint(self, value: int, /) -> object:
        return value


def test_act() -> None:
    warnings.filters.append(("ignore", None, Warning, None, 0))
    got = 1
    assert got == 1


def test_library() -> None:
    got = edit()
    assert got == 1


def test_after_a_library() -> None:
    got = edited_after_a_library()
    assert got == 1


def test_before_a_library() -> None:
    got = edited_before_a_library()
    assert got == 1


def test_reading() -> None:
    assert edited() == 1


def test_fixture(n: int = use(edited)) -> None:
    got = n + 1
    assert got == 2


def test_fixture_of_another_file(n: int = use(edited_elsewhere)) -> None:
    got = n + 1
    assert got == 2


def test_undo(n: int = use(Undo)) -> None:
    got = n + 1
    assert got == 2


def test_raises() -> None:
    with raises(ValueError, match="no"):
        edits_and_raises()


def test_raised() -> None:
    got = edits_and_raises()
    assert got == 1


def test_raised_in_a_with() -> None:
    with nullcontext():
        got = edits_and_raises()
    assert got == 1


def test_first_of_two_fixtures(n: int = use(edited), m: int = use(warn_now)) -> None:
    got = n + m
    assert got == 2


def test_entry_of_a_with() -> None:
    with edits_as_it_begins():
        got = 1
    assert got == 1


def test_beside_an_import() -> None:
    thread = held.begin()
    edited()
    got = warn_now()
    held.ends.set()
    thread.join()
    assert got == 1


@skip_if(sys.platform == "none", "no such platform")
def test_under_a_decorator(n: int = use(edited_elsewhere)) -> None:
    got = n + 1
    assert got == 2


def kept(fixture):
    return fixture


@kept
def edited_under_a_decorator() -> int:
    return edited()


def test_fixture_under_a_decorator(n: int = use(edited_under_a_decorator)) -> None:
    got = n + 1
    assert got == 2


def test_as_a_library_left_it() -> None:
    one = turn_off()
    two = edited()
    assert one + two == 2


def test_as_an_import_left_it() -> None:
    got = import_once() + edited()
    assert got == 2
