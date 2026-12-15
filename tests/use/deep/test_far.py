from deep.far import broken, loop, wide
from purba import use


def far(url: str) -> int:
    return len(url)


def test_far(n: int = use(far)) -> None:
    got = n
    assert got == 1


def test_loop(n: int = use(loop)) -> None:
    got = n
    assert got == 1


def test_broken(n: int = use(broken)) -> None:
    got = n
    assert got == 1


def test_wide(n: int = use(wide)) -> None:
    got = n
    assert got == 1
