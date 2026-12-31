import signal


class Shelf:
    def __del__(self) -> None:
        signal.raise_signal(signal.SIGTERM)


def test_one() -> None:
    Shelf()
    got = 1
    assert got == 1
