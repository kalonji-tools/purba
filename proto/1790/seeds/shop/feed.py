import subprocess
import sys
import time
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

WRITES = """
import sys, time
while True:
    with open(sys.argv[1], "a") as file:
        file.write("x")
    time.sleep(0.001)
"""


class Feed:
    def __init__(self, path: Path) -> None:
        self.path = path
        self.name = ""
        path.write_text("")

    def follow(self, name: str) -> None:
        self.name = name

    def title(self) -> str:
        time.sleep(0.05)  # the answer of a server
        return self.name.title()


@contextmanager
def publisher(feed: Feed) -> Iterator[None]:
    """A service that writes to the feed until the block ends."""
    service = subprocess.Popen([sys.executable, "-c", WRITES, feed.path])
    try:
        while not feed.path.read_text():
            time.sleep(0.001)
        yield
    finally:
        service.terminate()
        service.wait()
