import threading
import time
from pathlib import Path

from purba import use
from stocks import Users


# A thread alive at the first expectation makes a replay read the second one.
# Only the replay writes `marker`, so tests/interrupt.bats sends its Ctrl-C there.
def test_stopped(users: Path = use(Users)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    replay = Path("../ran").exists()
    Path(["../ran", "../marker"][replay]).touch()
    time.sleep(3 * replay)
    got = len(users.read_text())
    assert got == 0
    assert got == 0
