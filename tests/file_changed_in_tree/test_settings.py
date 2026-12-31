import atexit
import threading
from pathlib import Path

# A thread that the load leaves makes each case load the module in its own process. The
# end of that process writes back the file that the load changed.
threading.Thread(target=threading.Event().wait, daemon=True).start()
SETTINGS = Path("settings")
atexit.register(SETTINGS.write_text, SETTINGS.read_text())
SETTINGS.write_text("test")


def test_reads() -> None:
    got = SETTINGS.read_text()
    assert got == "test"


def test_changes() -> None:
    got = SETTINGS.write_text("a")
    assert got == 1


def test_makes() -> None:
    got = Path("made.txt").write_text("a")
    assert got == 1
