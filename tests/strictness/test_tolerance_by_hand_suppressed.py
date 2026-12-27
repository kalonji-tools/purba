# purba: suppress[tolerance-by-hand] this case shows the departure
def test_suppressed():
    total = 0.1 + 0.2
    assert abs(total - 0.3) < 1e-9
