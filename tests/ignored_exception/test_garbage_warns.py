import gc
import warnings


class Shelf:
    def __init__(self) -> None:
        self.held = self

    def __del__(self) -> None:
        warnings.warn("left open", UserWarning, stacklevel=1)


Shelf()


def test_collects() -> None:
    gc.collect()
    got = 1
    assert got == 1
