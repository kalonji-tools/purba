from cases import raises
from library import Closed, lend

# R2: one type, and `match=` by keyword alone


def test_match_by_position():
    with raises(Closed, "closed"):
        lend("Dune")


def test_two_types():
    with raises((Closed, KeyError), match="closed"):
        lend("Dune")
