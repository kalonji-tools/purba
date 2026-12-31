from pathlib import Path


def act() -> int:
    with Path("../acts").open("a") as acts:
        acts.write("act\n")
    breakpoint()
    return 3


def test_acts() -> None:
    got = act()
    assert got == 3
    assert got != 4
    assert got < 5
