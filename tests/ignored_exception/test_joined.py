import atexit
import warnings
import weakref


class Shelf:
    def __del__(self) -> None:
        raise RuntimeError("left open")


class Ink:
    pass


def price() -> int:
    warnings.warn("old", UserWarning, stacklevel=1)
    return 1


def spill(_: object) -> None:
    raise LookupError("ink spilled")


def save() -> None:
    raise LookupError("no file")


def test_warns_too() -> None:
    got = price()
    Shelf()
    assert got == 1


def test_takes_two_paths() -> None:
    got = 1
    if got == 2:
        got = 3
    Shelf()
    assert got == 1


def test_as_its_process_ends_too() -> None:
    atexit.register(save)
    Shelf()
    got = 1
    assert got == 1


def test_in_a_callback_of_a_weakref() -> None:
    ink = Ink()
    held = weakref.ref(ink, spill)
    del ink
    got = held()
    assert got is None
