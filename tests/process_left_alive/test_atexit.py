import atexit
import subprocess
from pathlib import Path

from processes import LEFT


def report() -> None:
    Path("../status").write_text(f"{LEFT[0].wait()}\n")


# The read ends as the process does.
def test_ends() -> None:
    process = subprocess.Popen(["sh", "-c", "exit 3"], stdout=subprocess.PIPE)
    LEFT.append(process)
    atexit.register(report)
    got = process.stdout.read()
    assert got == b""
