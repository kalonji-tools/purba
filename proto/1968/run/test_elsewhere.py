import atexit
import os

from purba import use


def numbers() -> list[int]:
    breakpoint()
    return [3]


def test_fixture(got: list[int] = use(numbers)) -> None:
    got.append(4)
    assert got == [3, 4]


def late() -> None:
    breakpoint()


def test_atexit() -> None:
    atexit.register(late)
    assert 1 == 1


def forks() -> int:
    child = os.fork()
    if child == 0:
        breakpoint()
        os._exit(0)
    return os.waitpid(child, 0)[1]


def test_child() -> None:
    got = forks()
    assert got == 0
