from purba import case


def test_nameless(n=1):
    got = n
    assert got == 1


case(test_nameless, n=2)
