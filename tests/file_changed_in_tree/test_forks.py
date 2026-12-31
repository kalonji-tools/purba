import os
import time
from pathlib import Path

# Both processes go on from the fork, and the new one is late.
PID = os.fork()
time.sleep(0 if PID else 0.4)
MADE = Path("made.txt" if PID else "/dev/null")


def test_makes() -> None:
    got = MADE.write_text("a")
    time.sleep(0.8)
    assert got == 1
