from cases import use, warns
from library import shout

# U1: a warning that the test does not expect, wherever the case's process gives it


def loud_number() -> int:
    return shout("from the fixture")


def test_act_user():
    got = shout("loud")
    assert got == 1


def test_act_deprecation():
    got = shout("old", DeprecationWarning)
    assert got == 1


def test_fixture(n: int = use(loud_number)):
    got = n + 1
    assert got == 2


def test_reading():
    got = 1
    assert shout("in the reading") + got == 2


def test_inside_warns_unmatched():
    with warns(UserWarning, match="loud"):
        got = shout("loud") + shout("old", DeprecationWarning)
    assert got == 2


def test_two_distinct_and_a_repeat():
    got = shout("a") + shout("b", FutureWarning) + shout("a")
    assert got == 3


def test_expected_by_warns():
    with warns(UserWarning, match="loud"):
        got = shout("loud")
    assert got == 1
