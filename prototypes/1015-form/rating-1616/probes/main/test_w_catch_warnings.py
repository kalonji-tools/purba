import warnings

from library import Closed, lend, shout

# W1-W4 of the probe of `main`, run under the version "main"


def test_record_user():
    with warnings.catch_warnings(record=True) as seen:
        shout("loud")
    assert str(seen[0].message) == "loud"


def test_record_deprecation():
    with warnings.catch_warnings(record=True) as seen:
        shout("old", DeprecationWarning)
    assert len(seen) == 1


def test_record_always():
    with warnings.catch_warnings(record=True) as seen:
        warnings.simplefilter("always")
        shout("old", DeprecationWarning)
    assert len(seen) == 1


def test_try_no_raise():
    got = None
    try:
        lend("Emma")
    except Closed as e:
        got = str(e)
    assert got == "the library is closed"
