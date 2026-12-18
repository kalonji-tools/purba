from cases import raises, warns
from library import Closed, lend, shout

# R3: each failure line takes the words of a `try` of one path


def test_no_raise():
    with raises(Closed, match="closed"):
        lend("Emma")


def test_raise_no_match():
    with raises(Closed, match="shop"):
        lend("Dune")


def test_raise_of_another_type():
    with raises(KeyError, match="closed"):
        lend("Dune")


def test_no_warning():
    with warns(DeprecationWarning, match="^old$"):
        shout("")


def test_warning_no_match():
    with warns(DeprecationWarning, match="^old$"):
        shout("older", DeprecationWarning)


def test_deprecation_shows_inside_warns():
    with warns(DeprecationWarning, match="^old$"):
        shout("old", DeprecationWarning)
