import os
import sys

from purba import case, raises, use

LOADS = os.getpid()


def notes(event: str, args: tuple[object, ...]) -> None:
    if event == "import" and os.getpid() != LOADS:
        os.write(2, f"{args[0]}\n".encode())


sys.addaudithook(notes)


def number() -> int:
    return 1


def test_takes_nothing() -> None:
    got = 1
    assert got == 1


def test_three() -> None:
    got = 2
    assert got == 2
    assert got > 1
    assert got < 3


def test_raises() -> None:
    with raises(ValueError, match="no"):
        raise ValueError("no")


def test_input(one: int = use(number)) -> None:
    got = one
    assert got == 1
