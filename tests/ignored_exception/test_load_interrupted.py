import signal


class Shelf:
    def __del__(self) -> None:
        signal.raise_signal(signal.SIGTERM)


Shelf()


def test_one() -> None:
    got = 1
    assert got == 1
