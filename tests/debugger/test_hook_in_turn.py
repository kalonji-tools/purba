from pdb import set_trace


def shelf() -> int:
    breakpoint()
    return 3


def desk() -> int:
    set_trace()
    return 4


def test_in_turn() -> None:
    got = shelf() + desk()
    assert got == 7
