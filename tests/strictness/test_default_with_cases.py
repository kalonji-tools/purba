from purba import case


def test_refused(n=1):
    assert n == 1


one = case(test_refused, n=1)
