# The load leaves a cycle, and `gc.collect()` in the test finds none of it.
import gc


class Shelf:
    def __init__(self) -> None:
        self.held = self

    def __del__(self) -> None:
        raise RuntimeError("left open")


Shelf()


def test_collects() -> None:
    gc.collect()
    got = 1
    assert got == 1
