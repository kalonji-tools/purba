from library import fail_to_load, import_quietly, warn_now
from meets import filters_left_by_both
from purba import warns


def load_and_warn() -> int:
    import hides

    return hides.noisy()


def test_act() -> None:
    import hides

    got = hides.noisy()
    assert got == 1


def test_one_statement() -> None:
    got = load_and_warn()
    assert got == 1


def test_warns_holds_both() -> None:
    with warns(UserWarning, match="hidden by hides"):
        load_and_warn()


def test_import_in_an_import() -> None:
    import outer

    got = outer.VALUE
    assert got == 1


def test_import_that_raises() -> None:
    got = fail_to_load() + warn_now()
    assert got == 2


def test_two_threads() -> None:
    got = filters_left_by_both()
    assert got == 0


def test_import_that_a_library_hides() -> None:
    got = import_quietly()
    assert got == 1
