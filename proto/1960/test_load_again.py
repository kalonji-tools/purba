"""The load leaves a thread alive, so the process of each test loads again, and that load never ends."""

import threading
import os
import time
from pathlib import Path

LOADED = Path(os.environ["PROBE_KEPT"], "loaded.txt")

threading.Thread(target=time.sleep, args=(300,), daemon=True).start()
if LOADED.exists():
    time.sleep(300)
LOADED.touch()


def test_first() -> None:
    got = 1
    assert got == 1
