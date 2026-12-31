import subprocess
from pathlib import Path

LEFT = []


def leave(*command: str) -> subprocess.Popen[bytes]:
    """Starts a process, keeps its handle, and adds its pid to the file `../pids`."""
    quiet = subprocess.DEVNULL
    process = subprocess.Popen(command, stdin=quiet, stdout=quiet, stderr=quiet)
    LEFT.append(process)
    keep(process.pid)
    return process


def keep(pid: int) -> None:
    with Path("../pids").open("a") as pids:
        pids.write(f"{pid}\n")
