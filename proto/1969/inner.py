"""inner.py <purba>: an interrupt to a purba that runs inside a test, and to the outer one."""
import sys
from concurrent.futures import ThreadPoolExecutor
import probe
HELP = """import os
import sys
from pathlib import Path

import purba


def runs_inside():
    os.chdir(Path(os.environ['PYTHONPATH']) / 'inner')
    sys.argv = ['purba', 'test_in.py']
    os.environ['INNER'] = str(os.getpid())
    return purba._main()
"""
OUTER = "from nests import runs_inside\n\n\ndef test_outer():\n    got = runs_inside()\n    assert got == 0\n\n\ndef test_later():\n    assert 1 == 1\n"
WAITS = "from waits import waits\n\n\ndef test_in():\n    waits()\n    assert 1 == 1\n"
WAIT = "import os\nimport time\nfrom pathlib import Path\n\n\ndef waits():\n    Path(os.environ['MARK'] + '.new').write_text(os.environ['INNER'])\n    os.rename(os.environ['MARK'] + '.new', os.environ['MARK'])\n    time.sleep(3)\n"
FILES = {"nests.py": HELP, "waits.py": WAIT, "test_outer.py": OUTER, "inner/pyproject.toml": "[tool.purba]\n", "inner/test_in.py": WAITS}
probe.S = {"to the inner purba alone": (FILES, [("mark", "INT")], True), "to the outer purba alone": (FILES, [("purba", "INT")], True), "to the group": (FILES, [("group", "INT")], True)}
with ThreadPoolExecutor(3) as pool:
    for text in pool.map(lambda name: probe.run(sys.argv[1], name), list(probe.S)):
        print(text, flush=True)
