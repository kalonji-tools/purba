import os
from pathlib import Path

from folders import own


def remove(path: Path) -> str:
    path.unlink()
    return "gone"


# The hook takes the fork that reads the second expectation alone.
def test_takes_the_fork() -> None:
    row = own() / "row"
    row.write_text("1")
    os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))
    assert row.read_text() == "1"
    assert remove(row) == "gone"
