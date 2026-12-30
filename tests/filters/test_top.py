import edits
import hides


def test_nothing_warns() -> None:
    got = edits.VALUE + 1
    assert got == 2


def test_warns_later() -> None:
    got = hides.noisy()
    assert got == 1
