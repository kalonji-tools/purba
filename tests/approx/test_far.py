from decimal import Decimal

from purba import approx, case

TENTHS = 0.1 + 0.2


def test_left():
    got = 0.4
    assert approx(0.3, abs=1e-9) == got


def test_int_beside_a_float():
    got = [1000001, TENTHS]
    assert got == [1000000, approx(0.3, rel=1e-6)]


def test_small_gap():
    got = 0.3000001
    assert got == approx(0.3, abs=1e-9)


def test_first_far():
    got = [1, 5, 9]
    assert got == [approx(1, abs=1), approx(1, abs=1), approx(1, abs=1)]


def test_name_and_float():
    got = {"a": ("x", 0.4)}
    assert got == {"a": ("y", approx(0.3, abs=1e-9))}


def test_decimal():
    got = Decimal("0.3")
    assert got == approx(0.3, abs=1e-9)


def test_bool():
    got = bool(1)
    assert got == approx(1.0, abs=1e-9)


def test_nan():
    got = float("nan")
    assert got == approx(0.3, abs=1e-9)


def test_beside_infinity():
    got = 1.0
    assert got == approx(1e400, rel=1e-9)


def test_each_item():
    got = [0.3, 0.4]
    assert all(item == approx(0.3, abs=1e-9) for item in got)


def test_sum(a, b, expect):
    got = a + b
    assert got == expect


tenths = case(test_sum, a=0.1, b=0.3, expect=approx(0.3, abs=1e-9))
