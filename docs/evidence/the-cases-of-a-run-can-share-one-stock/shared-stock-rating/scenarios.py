"""PROTOTYPE (#1928): scenarios.py OUT: a project for each order in which a change lands late, for proof.sh."""
import sys
from pathlib import Path

out = Path(sys.argv[1])
HEAD = '''import os, subprocess, sys, time, urllib.request

from purba import Checkpoints, Fingerprints, Shared, use

SERVER = "SRV"


def get(url: str) -> str:
    with urllib.request.urlopen(url, timeout=5) as reply:
        return reply.read().decode()


class Web(Shared[str], Fingerprints[str]):
    def start(self) -> str:
        self.process = subprocess.Popen([sys.executable, SERVER, "0"], stdout=subprocess.PIPE, text=True, env={**os.environ, "LOG": "/dev/null"})
        with self.process.stdout as out:
            return out.readline().strip()

    def stop(self, value: str, /) -> None:
        self.process.terminate()
        self.process.wait()

    def fingerprint(self, value: str, /) -> object:
        return get(value + "/get")


class Undone(Checkpoints[str, int], Fingerprints[str]):
    def __init__(self, url: str = use(Web)) -> None:
        self.url = url

    def open(self) -> str:
        return self.url

    def checkpoint(self, value: str, /) -> int:
        return 0

    def restore(self, value: str, mark: int, /) -> None:
        pass

    def fingerprint(self, value: str, /) -> object:
        return get(value + "/get")
'''.replace("SRV", str(Path(__file__).resolve().parents[2] / "1925/scenarios/lib/srv.py"))


def case(name: str, path: str, wait: float = 0, stock: str = "Web") -> str:
    sleep = f"    time.sleep({wait})\n" if wait else ""
    return f'\n\ndef {name}(url: str = use({stock})) -> None:\n{sleep}    said = get(url + "{path}")\n    assert said != ""\n'


late, quick, slow = case("test_adds_late", "/late?300"), case("test_quick", "/get"), case("test_slow", "/get", 0.6)
pause = "\n\ndef test_takes_no_stock() -> None:\n    time.sleep(0.6)\n    one = len([0])\n    assert one == 1\n"
reads = case("test_reads", "/get")
SCENARIOS = {
    "the-case-before-did-it": late + slow + reads,
    "an-earlier-case-did-it": late + quick + slow + reads,
    "it-lands-between-two-cases": late + pause + reads,
    "an-earlier-case-did-it-between-two-cases": late + quick + pause + reads,
    "the-case-itself-did-it": quick + case("test_adds", "/inc") + reads,
    "a-restore-that-did-nothing": quick + case("test_adds", "/inc", stock="Undone") + reads,
    "two-late-changes": late + slow + late.replace("adds_late", "adds_late_too") + slow.replace("slow", "slow_too") + reads,
}
for name, tests in SCENARIOS.items():
    folder = out / name / "tests"
    folder.mkdir(parents=True)
    (folder.parent / "pyproject.toml").write_text("[tool.purba]\n")
    (folder / "test_web.py").write_text(HEAD + tests)

# The case that did it sits in another module, and both modules import the class from one file.
folder = out / "the-case-before-sits-in-another-module"
(folder / "tests").mkdir(parents=True)
(folder / "lib").mkdir()
(folder / "pyproject.toml").write_text("[tool.purba]\n")
(folder / "lib/web.py").write_text(HEAD)
imports = "import time\n\nfrom purba import use\nfrom web import Web, get\n"
(folder / "tests/test_a.py").write_text(imports + late)
(folder / "tests/test_b.py").write_text(imports + slow + reads)
