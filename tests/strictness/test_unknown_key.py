from purba import case


def test_unknown_key(n):
    assert n == 1


typo = case(test_unknown_key, n=1, m=2)
