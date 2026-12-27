import warnings

from app import matrix, scoped, warn_now
from purba import warns


def load_and_warn():
    import hides

    return hides.noisy()


def test_warns_holds_the_import() -> None:
    with warns(UserWarning, match="hidden by hides"):
        load_and_warn()


def test_catch_holds_the_import() -> None:
    with warnings.catch_warnings():
        import hides
    got = warn_now()
    assert got == 1


def test_a_library_scopes_its_own_filter() -> None:
    got = scoped()
    assert got == 1
