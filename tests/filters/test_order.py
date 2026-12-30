import warnings

from purba import use


def hushed() -> int:
    warnings.simplefilter("ignore")
    return 1


def test_fixture_then_assert(n: int = use(hushed)) -> None:
    assert n == 1
    got = n + 1
    assert got == 2


def test_filter_then_assert() -> None:
    warnings.simplefilter("ignore")
    assert 1 == 1
    got = 1
    assert got == 1


def test_assert_then_filter() -> None:
    assert 1 == 1
    warnings.simplefilter("ignore")
    got = 1
    assert got == 1
