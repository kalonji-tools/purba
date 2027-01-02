# A statement above the imports, so that purba itself forks the zygote.
TOP = None
import signal
import threading
from pathlib import Path

from held import stops_purba

threading.Thread(target=threading.Event().wait, daemon=True).start()
# The signal ends the process of the first case while it waits for purba.
signal.setitimer(signal.ITIMER_REAL, 0.2 if stops_purba() else 0)


def test_dies() -> None:
    got = Path("died.txt").exists()
    assert got is False


def test_next() -> None:
    got = Path("next.txt").write_text("a")
    assert got == 1
