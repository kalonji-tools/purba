from pathlib import Path

from purba import Checkpoints, Fingerprints, use
from stocks import Server, Users, log


def boom() -> int:
    log("boom")
    raise ConnectionError("no")


class Late(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        log("Late.open")
        raise OSError("down")

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        log("Late.restore")

    def fingerprint(self, value: int, /) -> object:
        return value


def test_fixture_raises(users: Path = use(Users), n: int = use(boom)) -> None:
    Path("../called").touch()
    got = n
    assert got == 1


def test_stock_raises(url: str = use(Server), n: int = use(Late)) -> None:
    Path("../called").touch()
    got = n
    assert got == 1
