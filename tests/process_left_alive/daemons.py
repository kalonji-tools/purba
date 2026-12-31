import os
import signal
import subprocess
import time
from pathlib import Path


def start() -> int:
    """Starts a daemon by a double fork, and adds its pid to the file `../pids`."""
    subprocess.run(["sh", "-c", "sleep 20 >/dev/null 2>&1 & echo $! >>../pids"], check=True)
    return int(Path("../pids").read_text().split()[-1])


def stop(pid: int) -> bool:
    """Stops a daemon, and says whether its pid went away within 5 seconds."""
    os.kill(pid, signal.SIGTERM)
    return not stay([pid])


def stay(pids: list[int]) -> list[int]:
    """The pids that did not go away within 5 seconds."""
    limit = time.monotonic() + 5
    while (left := [pid for pid in pids if exists(pid)]) and time.monotonic() < limit:
        time.sleep(0.01)
    return left


def exists(pid: int) -> bool:
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    return True


def stop_at_once(count: int) -> list[int]:
    """Stops `count` daemons while purba stands still, and gives the pids that stay."""
    purba = int(status(os.getppid())[1])
    pids = [start() for _ in range(count)]
    os.kill(purba, signal.SIGSTOP)
    try:
        for pid in pids:
            os.kill(pid, signal.SIGTERM)
        while any(status(pid)[0] != "Z" for pid in pids):
            time.sleep(0.01)
    finally:
        os.kill(purba, signal.SIGCONT)
    return stay(pids)


def status(pid: int) -> list[str]:
    """The state of a process, the pid of its parent, and what follows, on Linux."""
    return Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()


def seen() -> bool:
    """Says whether a wait for any child sees a daemon that runs."""
    pid = start()
    try:
        os.waitpid(-1, os.WNOHANG)
    except ChildProcessError:
        return False
    finally:
        stop(pid)
    return True
