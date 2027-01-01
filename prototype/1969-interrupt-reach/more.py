"""more.py <purba>: a case at its time limit that gets two interrupts, and a run inside a test."""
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
INNER = """import os
import sys
from pathlib import Path

import purba


def test_outer():
    here = Path(os.environ['PYTHONPATH']) / 'inner'
    os.chdir(here)
    sys.argv = ['purba', 'test_in.py']
    os.environ['INNER'] = str(os.getpid())
    purba._main()
    assert 1 == 1


def test_later():
    assert 1 == 1
"""
WAITS = "import os\nimport time\nfrom pathlib import Path\n\n\ndef test_in():\n    Path(os.environ['MARK'] + '.new').write_text(os.environ['INNER'])\n    os.rename(os.environ['MARK'] + '.new', os.environ['MARK'])\n    time.sleep(5)\n    assert 1 == 1\n"
probe.S = {
    "past its limit, then two": ({"pyproject.toml": "[tool.purba]\ntimeout = \"1 s\"\n", "test_slow.py": SLOW}, [("purba", "INT"), ("purba", "INT")], True),
    "to the inner purba alone": ({"test_outer.py": INNER, "inner/pyproject.toml": "[tool.purba]\n", "inner/test_in.py": WAITS}, [("mark", "INT")], True),
    "to the outer purba alone": ({"test_outer.py": INNER, "inner/pyproject.toml": "[tool.purba]\n", "inner/test_in.py": WAITS}, [("purba", "INT")], True),
}
names = list(probe.S)
with ThreadPoolExecutor(len(names)) as pool:
    for text in pool.map(lambda name: probe.run(sys.argv[1], name), names):
        print(text, flush=True)
