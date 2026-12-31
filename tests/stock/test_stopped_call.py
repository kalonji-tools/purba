import time
from pathlib import Path

from purba import use
from stocks import Leaky, Server, Users


# tests/interrupt.bats sends a Ctrl-C once `marker` exists.
def test_stopped(
    users: Path = use(Users), url: str = use(Server), rows: Path = use(Leaky)
) -> None:
    rows.write_text("a\n")
    Path("../marker").touch()
    time.sleep(3)
