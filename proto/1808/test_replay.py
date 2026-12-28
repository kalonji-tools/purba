import os


def test_replayed() -> None:
    held = os.open("held", os.O_CREAT | os.O_RDONLY)
    breakpoint()
    assert held > 2
    assert not os.isatty(held)
    assert not os.get_inheritable(held)


def test_other() -> None:
    got = 1
    assert got == 1
