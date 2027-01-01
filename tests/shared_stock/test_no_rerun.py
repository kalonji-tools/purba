import threading
from pathlib import Path

from purba import use
from stocks import Web, add

# A thread is alive after the load, so each test loads the module itself. The fourth load is
# that of the run of test_adds alone.
threading.Thread(target=threading.Event().wait, daemon=True).start()
with Path("../loads").open("a") as loads:
    loads.write("x")
if Path("../loads").stat().st_size == 4:
    raise OSError("busy")


def test_takes(rows: Path = use(Web)) -> None:
    got = rows.read_text()
    assert got == ""


def test_adds(rows: Path = use(Web)) -> None:
    add(rows)
    got = rows.read_text()
    assert got == "x"


def test_reads(rows: Path = use(Web)) -> None:
    got = rows.read_text()
    assert got == ""
