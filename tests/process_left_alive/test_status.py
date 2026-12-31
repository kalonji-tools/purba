import atexit
from pathlib import Path

from processes import leave


def test_leaves() -> None:
    process = leave("sleep", "20")
    atexit.register(lambda: Path("../status").write_text(f"{process.poll()}\n"))
    got = process.poll()
    assert got is None
