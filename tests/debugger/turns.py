"""What two cases that run side by side tell each other, beside the folder of the run."""

import time
from pathlib import Path

STOPPED = Path("../first-stopped")
ASKS = Path("../second-asks")


def until(path: Path) -> None:
    while not path.exists():
        time.sleep(0.01)
