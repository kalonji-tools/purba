from careful import (
    edit_in_a_catch,
    left_by_an_import_elsewhere_at,
    load_warnings_anew,
    turn_off_and_back,
    turn_off_struck_at,
)


def test_takes_its_filter_back() -> None:
    got = turn_off_and_back()
    assert got == 1


def test_loads_warnings_anew() -> None:
    got = load_warnings_anew()
    assert got == 1


# Python and purba look up the filters six times at most in one `simplefilter`.
def test_raise_at_each_look() -> None:
    got = sum(turn_off_struck_at(look) for look in range(6))
    assert got == 6


def test_filter_that_imports_as_it_goes() -> None:
    got = edit_in_a_catch()
    assert got == 1


# purba looks up the filters eight times at most in one import.
def test_import_on_another_thread_at_each_look() -> None:
    got = sum(left_by_an_import_elsewhere_at(look) for look in range(8))
    assert got == 0
