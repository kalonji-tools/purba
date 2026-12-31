import time
from pathlib import Path

from purba import use
from stocks import Breaks, Server


# tests/interrupt.bats sends a Ctrl-C once `marker` exists. The restore of
# Breaks then raises a `KeyboardInterrupt` of its own, which no signal caused.
def test_stopped(url: str = use(Server), rows: Path = use(Breaks)) -> None:
    Path("../marker").touch()
    time.sleep(3)
