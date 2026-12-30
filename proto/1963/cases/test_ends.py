import warnings

import keeps
from purba import raises


def edit_then_library():
    warnings.filters.insert(0, ("ignore", None, Warning, None, 0))
    return keeps.strict()


def test_reading_after_raises():
    with raises(ValueError, match="no"):
        keeps.adds_and_raises()
    assert keeps.warns() == 1


def test_reading_after_a_with():
    with keeps.adds_as_it_ends() as got:
        more = got + 1
    assert more + keeps.warns() == 3


def test_edit_before_a_library_call():
    got = edit_then_library()
    assert got == 1


def test_an_assert_and_then_a_filter():
    got = 1
    assert got == 1
    warnings.simplefilter("ignore")
    more = got + 1
    assert more == 2
