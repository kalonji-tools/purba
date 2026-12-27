from purba import approx, case


def test_plain(value, want):
    assert value == want


given = case(test_plain, value=0.3, want=approx(0.3, abs=1e-9))


def test_act(value, want):
    got = value + 0.0
    assert got == want


act = case(test_act, value=0.3, want=approx(0.3, abs=1e-9))
