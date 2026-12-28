import os


def refuse() -> int:
    raise OSError("the fork of the module")


os.fork = refuse


def test_replaces() -> None:
    got = os.fork.__name__
    assert got == "refuse"
