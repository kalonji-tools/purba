"""extra.py <purba>: a test whose own signal handler or mask takes the interrupt while purba reads alone."""
import sys
from concurrent.futures import ThreadPoolExecutor
import probe

HOLDS = {
    "handler": "signal.signal(signal.SIGINT, lambda signum, frame: None)",
    "mask": "signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGINT})",
}
TEST = """import os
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
        return 1


def test_own():
    {hold}
    box = Box()
    assert box.opened == 0
    assert box.open() == 1
    assert {last}
"""
RIGHT, WRONG = "box.open() > 0", "box.opened == 1"
probe.S = {
    f"own {hold}, a {kind} test, {'an interrupt' if sent else 'no interrupt'}": (
        {"test_own.py": TEST.format(hold=HOLDS[hold], last=last)},
        [("purba", "INT")] if sent else [],
        True,
    )
    for hold in HOLDS
    for kind, last in (("right", RIGHT), ("wrong", WRONG))
    for sent in (False, True)
}
with ThreadPoolExecutor(len(probe.S)) as pool:
    for text in pool.map(lambda name: probe.run(sys.argv[1], name), list(probe.S)):
        print(text, flush=True)
