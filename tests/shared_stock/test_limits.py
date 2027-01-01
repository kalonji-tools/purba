import time
from pathlib import Path

from purba import use
from stocks import Web, add
from test_faults import Right


class SlowStart(Right):
    def start(self) -> object:
        time.sleep(60)
        return "up"


class SlowStop(Right):
    def stop(self, value: object, /) -> None:
        time.sleep(60)


class SlowPrint(Right):
    def fingerprint(self, value: object, /) -> object:
        time.sleep(60 if Path("../hang").exists() else 0)
        return 0


# purba: timeout[9 s]
def test_slow_start(value: object = use(SlowStart)) -> None:
    got = value
    assert got == "up"


def test_slow_start_later(value: object = use(SlowStart)) -> None:
    got = value
    assert got == "up"


def test_slow_print(value: object = use(SlowPrint)) -> None:
    Path("../hang").touch()
    got = value
    assert got == "up"


def test_slow_stop(value: object = use(SlowStop)) -> None:
    got = value
    assert got == "up"


def test_hangs(rows: Path = use(Web)) -> None:
    time.sleep(60)
    got = rows.read_text()
    assert got == ""


def test_hangs_later(rows: Path = use(Web)) -> None:
    got = rows.read_text()
    assert got == ""


def test_adds_and_hangs(rows: Path = use(Web)) -> None:
    add(rows)
    time.sleep(60)
    got = rows.read_text()
    assert got == "x"


def test_reads(rows: Path = use(Web)) -> None:
    got = rows.read_text()
    assert got == ""
