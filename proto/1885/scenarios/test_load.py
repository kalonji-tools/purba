"""CPython ignores an exception as the module loads."""


class Leaky:
    def __del__(self) -> None:
        raise RuntimeError("never closed")


Leaky()


def test_one() -> None:
    size = len("ink")
    assert size == 3
