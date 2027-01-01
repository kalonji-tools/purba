import threading
from pathlib import Path

from purba import use
from stocks import Web, log


async def test_three(rows: Path = use(Web)) -> None:
    log("test_three")
    got = rows.read_text()
    assert got == ""


# Its thread makes purba run it again for its second expectation.
def test_four(rows: Path = use(Web)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    log("test_four")
    got = rows.read_text()
    assert got == ""
    assert len(got) == 0
