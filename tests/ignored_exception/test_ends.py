import atexit


def save() -> None:
    raise LookupError("no file")


def later() -> int:
    atexit.register(save)
    return 1


def test_passes() -> None:
    got = later()
    assert got == 1


def test_fails() -> None:
    got = later()
    assert got == 2


# purba: suppress[ignored-exception] the library saves nothing
def test_suppressed() -> None:
    got = later()
    assert got == 1
