import signal


def test_one() -> None:
    print("connecting")
    signal.raise_signal(signal.SIGTERM)
    got = 1
    assert got == 1
