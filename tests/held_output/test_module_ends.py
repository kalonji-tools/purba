import atexit


def save() -> None:
    print("saving")
    raise OSError("disk full")


atexit.register(save)


def test_one() -> None:
    print("HIDDEN of a pass")
    got = 1
    assert got == 1
