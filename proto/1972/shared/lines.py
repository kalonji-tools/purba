"""PROTOTYPE (#1972): lines.py OUT: a project for each thing that the record decides of a shared stock, for run.sh."""
import sys
from pathlib import Path

out = Path(sys.argv[1])
SRV = str(Path(__file__).resolve().parent / "srv.py")
HEAD = f'''import os, subprocess, sys, threading, time, urllib.request

from purba import Checkpoints, Fingerprints, Samples, Shared, case, use


def get(url: str) -> str:
    with urllib.request.urlopen(url, timeout=5) as reply:
        return reply.read().decode()


class Web(Shared[str], Fingerprints[str]):
    def start(self) -> str:
        env = {{**os.environ, "LOG": os.environ["PROJECT"] + ".log"}}
        self.process = subprocess.Popen([sys.executable, "{SRV}", "0"], stdout=subprocess.PIPE, text=True, env=env)
        with self.process.stdout as out:
            return out.readline().strip()

    def stop(self, value: str, /) -> None:
        self.process.terminate()
        self.process.wait()

    def fingerprint(self, value: str, /) -> object:
        return get(value + "/get")
'''


def test(name: str, path: str = "/get", stock: str = "Web", body: str = "") -> str:
    return f'\n\ndef {name}(url: str = use({stock})) -> None:\n{body}    said = get(url + "{path}")\n    assert said != ""\n'


def small(name: str, start: str = "return 'up'", stop: str = "pass", print_: str = "return 0", bases: str = "Shared[object], Fingerprints[object]", init: str = "") -> str:
    return f'''

class {name}({bases}):
{init}    def start(self) -> object:
        {start}

    def stop(self, value: object, /) -> None:
        {stop}

    def fingerprint(self, value: object, /) -> object:
        {print_}
'''


def takes(name: str, stock: str, body: str = "    one = str(value)\n    assert one != ''\n") -> str:
    return f"\n\ndef {name}(value: object = use({stock})) -> None:\n{body}"


WEB_LIB = {"lib/web.py": HEAD}
IMPORTS = "import time\n\nfrom purba import use\nfrom web import Web, get\n"
ONE: dict[str, str] = {
    "one-start-for-the-run": HEAD + test("test_a") + test("test_b") + test("test_c"),
    "start-raises": HEAD + small("Db", "raise OSError('no port')") + takes("test_a", "Db") + takes("test_b", "Db"),
    "start-gives-a-process": HEAD + small("Db", "return subprocess.Popen(['sleep', '60'])", "value.kill(); value.wait()") + takes("test_a", "Db") + takes("test_b", "Db"),
    "start-writes-and-raises": HEAD + small("Db", "print('looking for a port', flush=True); raise OSError('no port')") + takes("test_a", "Db"),
    "stop-raises": HEAD + small("Db", stop="raise OSError('still busy')") + takes("test_a", "Db"),
    "stop-leaves-a-process": HEAD + small("Db", "subprocess.Popen(['sleep', '61']); return 'up'") + takes("test_a", "Db"),
    "stop-leaves-two-processes": HEAD + small("Db", "subprocess.Popen(['sleep', '61']); subprocess.Popen(['sleep', '62']); return 'up'") + takes("test_a", "Db"),
    "a-case-ends-the-server": HEAD + test("test_a") + test("test_ends", "/die?0", body="") .replace("get(url", "str(len(url)) or get(url").replace('said = str(len(url)) or get(url + "/die?0")', 'said = get(url + "/die?1"); time.sleep(0.3)') + test("test_b"),
    "a-stock-on-a-stock": HEAD + small("Shop", "return self.url + '/get'", print_="return get(value)", init="    def __init__(self, url: str = use(Web)) -> None:\n        self.url = url\n\n") + takes("test_a", "Shop") + test("test_adds", "/inc") + takes("test_b", "Shop") + test("test_c"),
    "a-shared-stock-takes-one-of-a-case": HEAD + "\n\nclass Folder(Samples[str], Fingerprints[str]):\n    def sample(self) -> str:\n        return 'x'\n\n    def discard(self, value: str, /) -> None:\n        pass\n\n    def fingerprint(self, value: str, /) -> object:\n        return 0\n" + small("Db", init="    def __init__(self, folder: str = use(Folder)) -> None:\n        pass\n\n") + takes("test_a", "Db"),
    "a-case-sets-a-parameter": HEAD + small("Db", init="    def __init__(self, port: int = 1) -> None:\n        self.port = port\n\n") + "\n\ndef test_a(value: object = use(Db, port=2)) -> None:\n    one = str(value)\n    assert one != ''\n\n\n# purba: suppress[stock-parameter-set] a try\ndef test_b(value: object = use(Db, port=3)) -> None:\n    one = str(value)\n    assert one != ''\n",
    "a-case-sets-a-fixture-below": HEAD + "\n\ndef port(number: int = 1) -> int:\n    return number\n" + small("Db", init="    def __init__(self, at: int = use(port)) -> None:\n        self.at = at\n\n") + "\n\ndef test_a(value: object = use(Db), at: int = use(port, number=2)) -> None:\n    one = str(value)\n    assert one != ''\n    assert at == 2\n",
    "a-fixture-below-runs-in-the-stock": HEAD + "\n\ndef port() -> int:\n    print('port runs in', 'a group of its own' if os.getpgid(0) == os.getpid() else 'the group of purba')\n    return 7\n" + small("Db", "return self.at", init="    def __init__(self, at: int = use(port)) -> None:\n        self.at = at\n\n") + "\n\ndef test_a(value: object = use(Db)) -> None:\n    one = str(value)\n    assert one == '7'\n",
    "a-new-start-differs": HEAD + small("Db", "return os.environ['PROJECT'] + '.rows'", print_="return os.path.exists(value)") + takes("test_a", "Db", "    open(value, 'w').close()\n    one = str(value)\n    assert one != ''\n") + takes("test_b", "Db") + takes("test_c", "Db"),
    "replays-take-the-same-start": HEAD + "\n\ndef test_a(url: str = use(Web)) -> None:\n    beat = threading.Thread(target=time.sleep, args=(0.3,))\n    beat.start()\n    said = get(url + '/get')\n    assert said == '0'\n    assert len(said) == 1\n" + test("test_b"),
    "the-load-leaves-a-thread": HEAD + "\n\nthreading.Thread(target=time.sleep, args=(1,), daemon=True).start()\n" + test("test_a") + test("test_adds", "/inc") + test("test_b"),
    "an-async-case": HEAD + "\n\nasync def test_a(url: str = use(Web)) -> None:\n    said = get(url + '/get')\n    assert said == '0'\n",
    "start-is-async": HEAD + "\n\nclass Db(Shared[int], Fingerprints[int]):\n    async def start(self) -> int:\n        return 1\n\n    def stop(self, value: int, /) -> None:\n        pass\n\n    def fingerprint(self, value: int, /) -> object:\n        return 0\n" + takes("test_a", "Db") + "\n\nasync def test_b(value: int = use(Db)) -> None:\n    one = value\n    assert one == 1\n",
    "start-is-missing": HEAD + "\n\nclass Db(Shared[int], Fingerprints[int]):\n    def stop(self, value: int, /) -> None:\n        pass\n\n    def fingerprint(self, value: int, /) -> object:\n        return 0\n" + takes("test_a", "Db"),
    "no-fingerprints": HEAD + "\n\nclass Db(Shared[int]):\n    def start(self) -> int:\n        return 1\n\n    def stop(self, value: int, /) -> None:\n        pass\n" + takes("test_a", "Db"),
    "two-bases": HEAD + small("Db", bases="Shared[object], Samples[object], Fingerprints[object]") + takes("test_a", "Db"),
    "a-class-of-a-function": HEAD + "\n\ndef make() -> type:\n" + "\n".join("    " + line if line else "" for line in small("Db").strip().split("\n")) + "\n\n    return Db\n\n\nMade = make()\n" + takes("test_a", "Made"),
    "a-start-past-its-limit": HEAD + small("Db", "time.sleep(60)") + takes("test_a", "Db") + takes("test_b", "Db"),
    "a-stop-past-its-limit": HEAD + small("Db", stop="time.sleep(60)") + takes("test_a", "Db"),
    "a-fingerprint-past-its-limit": HEAD + small("Db", "return os.environ['PROJECT'] + '.slow'", print_="return time.sleep(60 if os.path.exists(value) else 0)") + takes("test_a", "Db", "    open(value, 'w').close()\n    one = str(value)\n    assert one != ''\n"),
    "a-case-past-its-limit-left-it-as-it-was": HEAD + test("test_hangs", body="    time.sleep(60)\n") + test("test_b"),
    "a-case-past-its-limit-changed-it": HEAD + test("test_hangs", body='    get(url + "/inc")\n    time.sleep(60)\n') + test("test_b"),
    "start-writes-in-the-tree": HEAD + small("Wheel", "os.makedirs('dist', exist_ok=True); open('dist/a.whl', 'w').close(); return 'dist/a.whl'", "os.remove(value)") + takes("test_a", "Wheel", "    there = str(os.path.exists(value))\n    assert there == 'True'\n") + takes("test_b", "Wheel"),
    "the-process-of-the-stock-dies": HEAD + small("Db", "return os.getpid()") + takes("test_kills", "Db", "    os.kill(value, 9)\n    time.sleep(0.2)\n    one = str(value)\n    assert one != ''\n") + takes("test_b", "Db"),
}
PAST = ("past-its-limit",)
for name, text in ONE.items():
    (out / name / "tests").mkdir(parents=True)
    (out / name / "pyproject.toml").write_text("[tool.purba]\n" + ('timeout = "1 s"\n' if PAST[0] in name else ""))
    (out / name / "tests/test_web.py").write_text(text)

two = out / "two-modules-share-one-start"
for folder in ("tests", "lib"):
    (two / folder).mkdir(parents=True)
(two / "pyproject.toml").write_text('[tool.purba]\npythonpath = ["lib"]\n')
(two / "lib/web.py").write_text(HEAD)
(two / "tests/test_a.py").write_text(IMPORTS + test("test_one") + test("test_two"))
(two / "tests/test_b.py").write_text(IMPORTS + test("test_three") + test("test_four"))

beside = out / "two-files-beside-the-class"
(beside / "tests").mkdir(parents=True)
(beside / "pyproject.toml").write_text("[tool.purba]\n")
(beside / "tests/web.py").write_text(HEAD)
(beside / "tests/test_a.py").write_text(IMPORTS + test("test_one"))
(beside / "tests/test_b.py").write_text(IMPORTS + test("test_two"))
