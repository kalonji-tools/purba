from purba import case


def test_nameless(n=1):
    assert n == 1


case(test_nameless, n=2)
