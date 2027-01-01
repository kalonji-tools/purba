from pathlib import Path

from purba import use
from stocks import Counts, Kept, Shop, Web, add


def test_both(shop: str = use(Shop), rows: Path = use(Web)) -> None:
    got = (shop, rows.read_text())
    assert got == ("shop", "")


def test_adds(rows: Path = use(Web), kept: Path = use(Kept)) -> None:
    add(rows)
    got = (rows.read_text(), kept.read_text())
    assert got == ("x", "")


def test_shop(shop: str = use(Shop), kept: Path = use(Kept)) -> None:
    got = (shop, kept.read_text())
    assert got == ("shop", "")


# One change, which both stocks read.
def test_adds_to_both(count: str = use(Counts), rows: Path = use(Web)) -> None:
    add(rows)
    got = (count, rows.read_text())
    assert got == ("shop", "x")
