import os
import signal
from pathlib import Path


# The process of the module ends before the process of the case.
def test_ends_the_module() -> None:
    got = Path("orphan.txt").write_text("a")
    os.kill(os.getppid(), signal.SIGKILL)
    assert got == 1
