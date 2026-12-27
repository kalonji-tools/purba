from purba import approx, case

TENTHS = 0.1 + 0.2


def test_no_tolerance():
    got = TENTHS
    assert got == approx(0.3)


def test_two_tolerances():
    got = TENTHS
    assert got == approx(0.3, abs=1e-9, rel=1e-6)


def test_share_of_zero():
    got = TENTHS - TENTHS
    assert got == approx(0, rel=1e-6)


def test_list():
    got = [TENTHS]
    assert got == approx([0.3], abs=1e-9)


def test_text_as_tolerance():
    got = TENTHS
    assert got == approx(0.3, abs="x")


def test_below_zero():
    got = TENTHS
    assert got == approx(0.3, abs=-1.0)


def test_not_equal():
    got = TENTHS
    assert got != approx(0.3, abs=1e-9)


def test_set():
    got = {TENTHS}
    assert got == {approx(0.3, abs=1e-9)}


def test_key():
    got = {TENTHS: 1}
    assert got == {approx(0.3, abs=1e-9): 1}


def test_given(expect):
    got = TENTHS
    assert got == expect


bare = case(test_given, expect=approx(0.3))
