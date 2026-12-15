from purba import case


def fixture():
    return 1


def test_here():
    total = 1 + 1
    assert total == 2


mine = case(fixture)
