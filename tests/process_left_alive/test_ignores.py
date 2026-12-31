import time
from pathlib import Path

from processes import leave
from purba import use


def chain() -> int:
    leave("sh", "chain.sh", "3")
    while len(Path("../chain").read_text().splitlines()) < 5:
        time.sleep(0.01)
    return 4


def test_takes(count: int = use(chain)) -> None:
    got = count + 1
    assert got == 5
