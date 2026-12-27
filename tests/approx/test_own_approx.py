def approx(value):
    return value + 0.0


def test_own(value=0.3):
    assert approx(value) == 0.3


def test_flipped():
    assert 0.3 == approx(0.4)
