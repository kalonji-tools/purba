import os
import signal
from pathlib import Path


def test_stops() -> None:
    got = Path("stopped.txt").write_text("a")
    os.kill(os.getpid(), signal.SIGTERM)
    assert got == 1
