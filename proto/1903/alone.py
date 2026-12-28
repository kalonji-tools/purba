"""PROTOTYPE (#1903), throwaway: does a test read the same alone as beside other modules?

Each library stores what it saw as it loaded, and the test of test_1.py prints it as a failed reading.
test_1.py runs alone, and then beside a module that imports the same library.

usage: python -I alone.py <purba>
"""
import os
import subprocess
import sys
import tempfile
from pathlib import Path

purba = str(Path(sys.argv[1]).absolute())
LIBS = {
    # The zygote of a module holds that module in sys.modules as it loads, and a holder does not.
    "pid": "import sys\nSAW = 'the zygote' if {'test_1', 'test_2'} & set(sys.modules) else 'a holder'\n",
    "caller": "import sys\nframe = sys._getframe(1)\nwhile 'importlib' in frame.f_code.co_filename:\n    frame = frame.f_back\nSAW = frame.f_globals.get('__name__', '')\n",
    "modules": "import sys\nSAW = len(sys.modules)\n",
}
WAYS = {
    "today": {},
    "when two modules import it": {"PURBA_PROTO_SHARE": "lead"},
    "always": {"PURBA_PROTO_SHARE": "lead", "PURBA_PROTO_ALWAYS": "1"},
}


def reads(name, way, beside):
    with tempfile.TemporaryDirectory(prefix="purba-1903-") as home:
        home = Path(home)
        (home / "libs").mkdir()
        (home / "libs" / "lib.py").write_text(LIBS[name])
        project = home / "project"
        project.mkdir()
        (project / "pyproject.toml").write_text("[tool.purba]\n")
        for number in (1, 2) if beside else (1,):
            (project / f"test_{number}.py").write_text("import lib\n\n\ndef test_a() -> None:\n    got = lib.SAW\n    assert got == 'x'\n")
        env = {"PATH": os.environ["PATH"], "HOME": str(home), "PYTHONPATH": str(home / "libs"), **WAYS[way]}
        out = subprocess.run([purba, "."], cwd=project, env=env, capture_output=True, text=True).stdout
        return next((line.split("reading", 1)[1].strip() for line in out.splitlines() if "reading" in line), out)


for name in LIBS:
    for way in WAYS:
        alone, beside = reads(name, way, False), reads(name, way, True)
        print(f"{name:8} {way:27} alone {alone:14} beside {beside:14} {'same' if alone == beside else 'DIFFERS'}")
