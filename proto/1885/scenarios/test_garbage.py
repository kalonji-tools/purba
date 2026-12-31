"""The load leaves a cycle, and the collector runs in a test that has no part in it."""

import gc


class Leaky:
    def __init__(self) -> None:
        self.me = self

    def __del__(self) -> None:
        raise RuntimeError("the load left it")


Leaky()


def test_makes_many_lists() -> None:
    many = [[] for _ in range(100_000)]
    assert len(many) == 100_000


def test_collects() -> None:
    found = gc.collect()
    assert found >= 0


def test_does_little() -> None:
    size = len("ink")
    assert size == 3
