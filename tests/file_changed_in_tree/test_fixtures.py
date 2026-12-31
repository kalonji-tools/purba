import os
from pathlib import Path

from purba import Fingerprints, Samples, use


class Prices(Samples[list[int]], Fingerprints[list[int]]):
    def sample(self) -> list[int]:
        return [3]

    def discard(self, value: list[int], /) -> None:
        pass

    def fingerprint(self, value: list[int], /) -> object:
        return list(value)


def sales() -> list[str]:
    return ["tea", "milk"]


def report(rows: list[str] = use(sales)) -> Path:
    path = Path("sales.csv")
    path.write_text("\n".join(rows))
    return path


def broken(rows: list[str] = use(sales)) -> Path:
    Path("broken.csv").write_text("\n".join(rows))
    raise OSError("the disk is full")


def test_returns(path: Path = use(report)) -> None:
    got = path.read_text().splitlines()
    assert got == ["tea", "milk"]


# `os._exit` runs no code of purba in the process of the case.
def test_ends(prices: list[int] = use(Prices), path: Path = use(report)) -> None:
    path.with_name("ended.csv").write_text(str(prices))
    os._exit(3)


def test_is_not_called(path: Path = use(broken)) -> None:
    got = path.read_text()
    assert got == ""
