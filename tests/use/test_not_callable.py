from purba import use

LIMIT = 3


# A fixture before and after the refused input, so a call before the refusal raises.
def boom() -> int:
    raise ConnectionError("a fixture ran")


def test_join(first: int = use(boom), n: int = use(LIMIT), last: int = use(boom)) -> None:
    got = first + n + last
    assert got == 3


def test_other() -> None:
    total = 1
    assert total == 1
