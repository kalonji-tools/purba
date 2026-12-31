import threading
import time
from pathlib import Path

LOADED = Path("../loaded")

# A thread that the load leaves alive makes the process of each test load the module again.
threading.Thread(target=threading.Event().wait, daemon=True).start()
if LOADED.exists():
    print("the second load waits")
    time.sleep(60)
LOADED.touch()


def test_never_runs() -> None:
    assert 1 == 1
