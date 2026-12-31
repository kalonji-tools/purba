import ipdb


def test_ipdb() -> None:
    for n in range(2):
        print("turn", n)
        ipdb.set_trace()
    assert 1 == 1
