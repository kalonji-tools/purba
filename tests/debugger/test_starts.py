import os
import signal
import threading
import time

from debugger import trace
from purba import Checkpoints, Fingerprints, Samples, use


def count() -> int:
    return 3


def late() -> None:
    time.sleep(0.5)


def first() -> list[int]:
    trace()
    return [3]


def second(one: list[int] = use(first)) -> list[int]:
    return [*one, 4]


def test_fixture(two: list[int] = use(second)) -> None:
    two.append(5)
    assert two == [3, 4, 5]


class Marked(Checkpoints[list[int], int], Fingerprints[list[int]]):
    def open(self) -> list[int]:
        trace()
        return [3]

    def checkpoint(self, value: list[int], /) -> int:
        return len(value)

    def restore(self, value: list[int], mark: int, /) -> None:
        del value[mark:]

    def fingerprint(self, value: list[int], /) -> object:
        return tuple(value)


def test_marked(books: list[int] = use(Marked)) -> None:
    books.append(4)
    assert books == [3, 4]


def test_thread() -> None:
    threading.Thread(target=late).start()
    trace()
    got = count()
    assert got == 3


class Sampled(Samples[list[int]], Fingerprints[list[int]]):
    def sample(self) -> list[int]:
        trace()
        return [3]

    def discard(self, value: list[int], /) -> None:
        value.clear()

    def fingerprint(self, value: list[int], /) -> object:
        return tuple(value)


def test_interrupt(books: list[int] = use(Sampled)) -> None:
    os.kill(os.getpid(), signal.SIGINT)
    books.append(4)
    assert books == [3, 4]
