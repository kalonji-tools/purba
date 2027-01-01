import time
from pathlib import Path


def test_tidy():
    row = Path("row.txt")
    row.touch()
    try:
        Path("/tmp/claude-1969/pred/marker-tidy").touch()
        time.sleep(3)
    finally:
        time.sleep(3)
        row.unlink()
