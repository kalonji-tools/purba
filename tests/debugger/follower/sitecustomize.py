"""Stands in for a debugger that follows each process that `os.fork` makes.

Python imports this module as it starts:
https://docs.python.org/3.14/library/site.html#module-sitecustomize
"""

import _thread
import errno
import os
import signal
import time
from pathlib import Path

FORK = os.fork
NAMES = ["purba", "zygote", "case"]


def answer() -> None:
    name = NAMES[0]
    while not Path("../asked").exists():
        time.sleep(0.01)
    Path(f"../{name} answers").touch()


def fork() -> int | None:
    child = NAMES[1]
    if os.environ.get("REFUSED") == child:
        raise BlockingIOError(errno.EAGAIN, os.strerror(errno.EAGAIN))
    pid = FORK()
    if pid and os.environ.get("RAISED") == child:
        raise ConnectionRefusedError(errno.ECONNREFUSED, os.strerror(errno.ECONNREFUSED))
    if pid and os.environ.get("UNNAMED") == child:
        return None
    if not pid:
        del NAMES[0]
        with Path("../seen").open("a") as seen:
            seen.write(f"follows the {child}\n")
        if os.environ.get("STRUCK") == child:
            os.kill(os.getpid(), signal.SIGTERM)
        if os.environ.get("LOST") == child:
            raise ConnectionRefusedError(errno.ECONNREFUSED, os.strerror(errno.ECONNREFUSED))
        # `threading.enumerate` does not list this thread.
        _thread.start_new_thread(answer, ())
    return pid


os.fork = fork
_thread.start_new_thread(answer, ())
