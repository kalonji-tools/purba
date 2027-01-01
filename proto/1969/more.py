"""more.py <purba>: a case past its time limit gets two interrupts."""
import sys
from concurrent.futures import ThreadPoolExecutor
import probe
SLOW = """import os
import time
from pathlib import Path


def test_slow():
    print('slow')
    end = time.monotonic() + 30
    while time.monotonic() < end:
        try:
            time.sleep(30)
        except BaseException:
            Path(os.environ['MARK']).touch()
    assert 1 == 1


def test_later():
    assert 1 == 1
"""
probe.S = {
    "past its limit, then two": ({"pyproject.toml": "[tool.purba]\ntimeout = \"1 s\"\n", "test_slow.py": SLOW}, [("purba", "INT"), ("purba", "INT")], True),
}
names = list(probe.S)
with ThreadPoolExecutor(len(names)) as pool:
    for text in pool.map(lambda name: probe.run(sys.argv[1], name), names):
        print(text, flush=True)
