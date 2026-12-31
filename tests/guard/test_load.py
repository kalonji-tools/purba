import time
from pathlib import Path

Path("../marker").touch()
time.sleep(60)


def test_one() -> None:
    assert 1 == 1
