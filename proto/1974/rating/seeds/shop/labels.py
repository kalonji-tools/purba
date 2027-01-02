import time
from pathlib import Path


def label(item: str) -> Path:
    path = Path(f"label-{item}.txt")
    path.write_text(item.upper())
    time.sleep(0.02)
    return path
