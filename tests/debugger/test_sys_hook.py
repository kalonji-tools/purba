import sys

from debugger import ask

sys.breakpointhook = ask


def test_sys_hook() -> None:
    print("before the first stop")
    breakpoint()
    print("between the stops")
    breakpoint()
    got = 1
    assert got == 1
