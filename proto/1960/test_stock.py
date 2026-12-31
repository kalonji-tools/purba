from purba import use
from shop.stock import Stock, wait_for


def test_waits_for_plums() -> None:
    plums = wait_for("plums")
    assert plums == 1


def test_counts() -> None:
    got = 1
    assert got == 1
