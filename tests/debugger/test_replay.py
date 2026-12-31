import os

from debugger import in_case


def test_replay() -> None:
    in_case()
    held = os.open("../held", os.O_CREAT | os.O_RDONLY)
    breakpoint()
    assert held > 2
    assert not os.isatty(held)
    assert not os.get_inheritable(held)
