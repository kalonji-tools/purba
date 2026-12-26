import subprocess, sys
from pathlib import Path

from purba import use


def helper_port() -> int:
    subprocess.Popen([sys.executable, "-m", "http.server", "18311", "--bind", "127.0.0.1"],
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return 18311


def test_takes_helper(port: int = use(helper_port)) -> None:
    out = Path("x.txt")
    out.write_text(str(port))
    assert out.read_text() == "18311"


def test_alone() -> None:
    assert sum([2]) == 2
