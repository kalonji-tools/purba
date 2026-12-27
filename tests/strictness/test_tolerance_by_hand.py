def test_refused():
    total = 0.1 + 0.2
    assert abs(total - 0.3) < 1e-9
