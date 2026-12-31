import pdb


def count() -> int:
    pdb.set_trace()
    return 3


def test_in_the_act() -> None:
    got = count()
    assert got == 3
    assert got != 4
    assert got < 5


def test_in_later_expectations() -> None:
    got = 3
    assert got == 3
    assert count() == 3
    assert count() == 3
