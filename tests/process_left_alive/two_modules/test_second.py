from pathlib import Path

from daemons import stay


# Once `later` exists, the shell that the first case left starts a process, and ends.
def test_leaves_none() -> None:
    first = int(Path("../pids").read_text().split()[0])
    Path("../later").touch()
    left = stay([first])
    assert left == []
