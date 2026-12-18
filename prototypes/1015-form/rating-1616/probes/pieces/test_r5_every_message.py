from cases import raises
from library import Closed, lend

# R5: a `match=` that matches every message checks the type alone


def test_empty_pattern():
    with raises(Closed, match=""):
        lend("Dune")


def test_dot_star():
    with raises(Closed, match=".*"):
        lend("Dune")


def test_dot_star_and_a_check_of_the_value():
    with raises(Closed, match=".*") as caught:
        lend("Dune")
    assert str(caught.value) == "the library is closed"
