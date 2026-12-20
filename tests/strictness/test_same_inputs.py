from purba import case


def test_refused(n):
    got = n
    assert got == 1


one = case(test_refused, n=1)
again = case(test_refused, n=1)
