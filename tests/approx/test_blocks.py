from purba import approx, case


def test_given(expect):
    got = 0.1 + 0.2
    assert got == expect


bare = case(test_given, expect=approx(0.3))


def test_healthy():
    got = 1 + 1
    assert got == 2
