import atexit
import threading
from pathlib import Path

# A thread that the load leaves makes each case load the module in its own process. The
# end of that process removes the file that the load made.
threading.Thread(target=threading.Event().wait, daemon=True).start()
PID = Path("server.pid")
PID.write_text("1")
atexit.register(PID.unlink)


# Its replay runs no `atexit` function, so the file of the load stays.
def test_replays() -> None:
    got = PID.read_text()
    assert len(got) == 1
    assert got == "1"


def test_reads() -> None:
    got = PID.read_text()
    assert got == "1"


def test_makes() -> None:
    got = Path("made.txt").write_text("a")
    assert got == 1
