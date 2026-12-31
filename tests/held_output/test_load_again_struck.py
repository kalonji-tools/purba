# The thread that waits makes the process of the test load the module itself.
import os
import signal
import threading
import time
from pathlib import Path

LOADED = Path("../loaded")

threading.Thread(target=threading.Event().wait, daemon=True).start()
if LOADED.exists():
    print("the second load waits")
    os.kill(int(LOADED.read_text()), signal.SIGTERM)
    while True:
        time.sleep(0.1)
LOADED.write_text(str(os.getppid()))


def test_never_runs() -> None:
    assert 1 == 1
