from purba import case


def test_unpacked(n):
    assert n == 1


table = {"n": 1}
wide = case(test_unpacked, **table)
