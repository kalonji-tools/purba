from purba import use


def one() -> int:
    return 1


# No case of this module names test_format, so it runs once, on its default.
def test_format(n: int = use(one)) -> None:
    got = n
    assert got == 1
