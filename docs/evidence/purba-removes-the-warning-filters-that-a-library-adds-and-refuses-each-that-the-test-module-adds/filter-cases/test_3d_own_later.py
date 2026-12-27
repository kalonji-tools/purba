import warnings

from app import warn_now


def quietly():
    warnings.simplefilter("ignore")
    return warn_now()


def quietly_with():
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        return warn_now()




def test_act() -> None:
    warnings.simplefilter("ignore")
    got = warn_now()
    assert got == 1


def test_act_with() -> None:
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        got = warn_now()
    assert got == 1


def test_act_helper_with() -> None:
    got = quietly_with()
    assert got == 1


def test_reading() -> None:
    assert quietly() == 1


def test_reading_with() -> None:
    assert quietly_with() == 1


def test_catch_with_no_filter() -> None:
    with warnings.catch_warnings(record=True) as seen:
        warn_now()
    assert len(seen) == 1
