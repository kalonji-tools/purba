from processes import leave

SERVER = leave("sleep", "20")


def test_one() -> None:
    got = SERVER.poll()
    assert got is None


def test_two() -> None:
    got = SERVER.poll()
    assert got is None
