import atexit

atexit.register(print, "HIDDEN of the module")


def test_one() -> None:
    got = 1
    assert got == 1
