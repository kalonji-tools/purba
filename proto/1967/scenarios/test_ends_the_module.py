"""What the module's process writes as it ends."""

import atexit


def fails() -> None:
    print("the module's own atexit function")
    raise OSError("cannot remove the lock")


atexit.register(fails)


def test_one() -> None:
    print("HIDDEN of a pass")
    got = 1
    assert got == 1
