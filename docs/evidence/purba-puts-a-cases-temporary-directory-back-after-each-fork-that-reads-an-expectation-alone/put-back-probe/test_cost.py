import os
import tempfile
from pathlib import Path

SHAPES = {
    "small": (5, 100),
    "many": (1000, 1024),
    "large": (1, 200 << 20),
}


def fill() -> int:
    here = Path(tempfile.gettempdir())
    files, size = SHAPES[os.environ["SHAPE"]]
    for index in range(files):
        (here / f"row{index}").write_bytes(os.urandom(size))
    return files


def test_cost() -> None:
    files = fill()
    assert files > 0
    assert files >= 1
    assert files != 0
