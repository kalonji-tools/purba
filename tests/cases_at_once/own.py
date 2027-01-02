"""The log of the cases, which stands beside the folder of the run, and the waits of a case."""

import os
import time
from collections.abc import Callable
from pathlib import Path

LOG = Path("../log.txt")


def log(line: str) -> None:
    """Writes the line as one write, so that no case reads half of it."""
    with LOG.open("a") as file:
        file.write(f"{line}\n")


def started() -> set[str]:
    """Names each case that logged its start."""
    lines = LOG.read_text().splitlines() if LOG.exists() else []
    return {line[1:] for line in lines if line.startswith("+")}


def until(ready: Callable[[], bool]) -> None:
    deadline = time.monotonic() + 20
    while not ready():
        if time.monotonic() > deadline:
            raise TimeoutError("what the case waits for did not come in 20 s")
        time.sleep(0.01)


def if_asked(variable: str, name: str) -> None:
    """Waits until the case started, where the variable is set."""
    if variable in os.environ:
        until(lambda: name in started())


def runs(name: str, ready: Callable[[], bool] = lambda: True) -> str:
    """Logs the start and the end of the case. It goes on once `ready` is true, and then for
    0.3 s more, in which a case that purba starts too early shows in the log."""
    log(f"+{name}")
    until(ready)
    time.sleep(0.3)
    log(f"-{name}")
    return name


def meets(name: str, *others: str) -> str:
    """Runs until each of the other cases started too."""
    return runs(name, lambda: started() >= set(others))
