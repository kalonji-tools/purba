import os


def act() -> int:
    saved = os.dup(1)
    null = os.open("/dev/null", os.O_WRONLY)
    os.dup2(null, 1)
    breakpoint()
    os.dup2(saved, 1)
    os.close(saved)
    os.close(null)
    print("between the stops")
    return 3


def test_stops_again() -> None:
    got = act()
    breakpoint()
    assert got == 3
