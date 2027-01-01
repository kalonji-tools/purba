"""The scenarios that the prototype's first run asked for. extra.py <purba> [scenario...]"""
import sys
from concurrent.futures import ThreadPoolExecutor
import probe

OWN = """import os
import signal
import time
from pathlib import Path


class Box:
    def __init__(self) -> None:
        self.opened = 0

    def open(self) -> int:
        self.opened += 1
        Path(os.environ['MARK']).touch()
        time.sleep(1.5)
        return self.opened


def test_own():
    signal.signal(signal.SIGINT, lambda signum, frame: None)
    box = Box()
    assert box.opened == 0
    assert box.open() == 1
    assert box.opened == 1
"""
probe.S = {
    "own handler, no interrupt": ({"test_own.py": OWN}, [], True),
    "own handler, interrupt while purba reads alone": ({"test_own.py": OWN}, [("purba", "INT")], True),
}
names = sys.argv[2:] or list(probe.S)
with ThreadPoolExecutor(len(names)) as pool:
    for text in pool.map(lambda name: probe.run(sys.argv[1], name), names):
        print(text, flush=True)
