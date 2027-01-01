import os
import pdb


def act() -> int:
    saved = os.dup(1)
    null = os.open("/dev/null", os.O_WRONLY)
    os.dup2(null, 1)
    pdb.set_trace()
    os.dup2(saved, 1)
    os.close(saved)
    os.close(null)
    print("between the stops")
    return 3


def test_set_trace_again() -> None:
    got = act()
    pdb.set_trace()
    assert got == 3
