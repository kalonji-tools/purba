"""Which cases overlap: each writes when it starts and when it ends."""
import time
from pathlib import Path

from purba import Checkpoints, Fingerprints, Samples, case, use

LOG = Path(__file__).parent.parent / "order.log"
ROWS: list[int] = []


def waits(name: str) -> str:
    with LOG.open("a") as log:
        log.write(f"+{name}\n")
    time.sleep(0.15)
    with LOG.open("a") as log:
        log.write(f"-{name}\n")
    return name


class Shelf(Checkpoints[list, int], Fingerprints[int]):
    def open(self):
        return ROWS

    def checkpoint(self, value, /):
        return len(value)

    def restore(self, value, mark, /):
        del value[mark:]

    def fingerprint(self, value, /):
        return len(value)


def through(rows=use(Shelf)):
    return rows


def test_a():
    assert waits("a") == "a"


def test_b():
    assert waits("b") == "b"


def test_stock(rows=use(Shelf)):
    assert waits("STOCK") == "STOCK"


def test_c():
    assert waits("c") == "c"


def test_by_fixture(rows=use(through)):
    assert waits("FIXTURE") == "FIXTURE"


def test_d():
    assert waits("d") == "d"


# purba: suppress[file-changed-in-tree] the next run reads the file
def test_suppressed():
    Path("made.txt").write_text("x")
    assert waits("SUPPRESSED") == "SUPPRESSED"


def test_e():
    assert waits("e") == "e"


def test_f():
    assert waits("f") == "f"


def test_cased(name, rows):
    assert waits(name) == name


plain = case(test_cased, name="plain-case", rows=1)
stocked = case(test_cased, name="STOCKED-CASE", rows=use(Shelf))
