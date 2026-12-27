from purba import approx


def report():
    return [("work", 0.4), ("idle", 0.7)]


def test_report():
    rows = report()
    assert rows == [("work", approx(0.3, abs=1e-9)), ("idle", approx(0.7, rel=1e-6))]
