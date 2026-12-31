import time


# purba: known_failure[the server never answers]
def test_known_failure_hangs() -> None:
    time.sleep(300)
    got = 1
    assert got == 1


def test_ends() -> None:
    got = 1
    assert got == 1
