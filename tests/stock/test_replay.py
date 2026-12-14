import threading
from pathlib import Path

from purba import use
from stocks import Users


# A thread alive at the first expectation makes a replay read the second one.
def test_replayed(users: Path = use(Users)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    users.write_text("a\n")
    got = len(users.read_text())
    assert got == 2
    assert got == 3
