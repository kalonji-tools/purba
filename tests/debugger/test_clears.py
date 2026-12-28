import own


def count() -> int:
    breakpoint()
    return 3


def test_clears() -> None:
    own.clear()
    got = own.three()
    assert got == 3
    assert count() == 3
