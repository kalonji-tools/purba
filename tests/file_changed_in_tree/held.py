import os
import signal
from pathlib import Path


# The first load keeps the pid of purba, whose child it runs in. The second one stops
# purba, and says so. The bats test then lets purba go on.
def stops_purba() -> bool:
    loads = Path("../loads")
    with loads.open("a") as text:
        text.write(f"{os.getppid()}\n")
    purba, *later = loads.read_text().splitlines()
    if len(later) == 1:
        os.kill(int(purba), signal.SIGSTOP)
    return len(later) == 1
