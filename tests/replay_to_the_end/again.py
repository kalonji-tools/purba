import subprocess
import threading
from pathlib import Path


# A thread alive at the first expectation makes a replay read each later one.
def replayed() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()


# Counts this run beside the folder where the run starts. The first one is the case.
def count(name: str) -> int:
    runs = Path(f"../{name}.runs")
    with runs.open("a") as file:
        file.write("run\n")
    return len(runs.read_text().splitlines())


# Starts a process that lives 20 seconds, and adds its pid to the file `../pids`.
def start(*descriptors: int) -> "subprocess.Popen[bytes]":
    quiet = subprocess.DEVNULL
    process = subprocess.Popen(
        ["sleep", "20"], stdin=quiet, stdout=quiet, stderr=quiet, pass_fds=descriptors
    )
    with Path("../pids").open("a") as pids:
        pids.write(f"{process.pid}\n")
    return process
