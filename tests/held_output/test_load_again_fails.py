# The thread that waits makes the process of the test load the module itself.
import threading
from pathlib import Path

print("before the load fails")
threading.Thread(target=threading.Event().wait, daemon=True).start()
if Path("../loaded").exists():
    raise RuntimeError("no database")
Path("../loaded").touch()


def test_one() -> None:
    got = 1
    assert got == 1
