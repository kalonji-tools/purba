from decimal import Decimal
from fractions import Fraction

import purba
from purba import approx, case

TENTHS = 0.1 + 0.2


def test_share():
    got = TENTHS
    assert got == approx(0.3, rel=1e-9)


def test_left():
    got = TENTHS
    assert approx(0.3, abs=1e-9) == got


def test_through_purba():
    got = TENTHS
    assert got == purba.approx(0.3, abs=1e-9)


def test_deep():
    got = {"a": [(1, TENTHS)]}
    assert got == {"a": [(1, approx(0.3, abs=1e-9))]}


def test_each_item():
    got = [TENTHS, 0.3]
    assert all(item == approx(0.3, abs=1e-9) for item in got)


def test_int():
    got = 1 + 2
    assert got == approx(3.0, abs=1e-9)


def test_fraction():
    got = Fraction(3, 10)
    assert got == approx(0.3, abs=1e-9)


def test_complex():
    got = TENTHS + 1j
    assert got == approx(0.3 + 1j, abs=1e-9)


def test_decimal_beside_an_int():
    got = Decimal("3.0")
    assert got == approx(3, abs=1e-9)


def test_infinity():
    got = float("inf")
    assert got == approx(1e400, rel=1e-9)


def test_drift():
    drift = TENTHS - 0.3
    assert abs(drift) < 0.5


def test_two_readings():
    first, second = TENTHS, 0.3
    assert abs(first - second) < 0.5


def test_sum(a, b, expect):
    got = a + b
    assert got == expect


tenths = case(test_sum, a=0.1, b=0.2, expect=approx(0.3, abs=1e-9))
ones = case(test_sum, a=1, b=1, expect=2)
