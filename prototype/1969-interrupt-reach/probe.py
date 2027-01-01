"""probe.py <purba> [scenario...]: each scenario side by side, in a folder and a session of its own."""
import os, signal, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HANGS = "import os, time\nfrom pathlib import Path\n\n\ndef hangs(text):\n    print(text)\n    Path(os.environ['MARK']).touch()\n    while True:\n        try:\n            time.sleep(60)\n        except KeyboardInterrupt:\n            pass\n"
CATCH = "def {n}():\n    hangs('text of {n}')\n    assert 1 == 1\n"
HEAD = "import os\nimport time\nfrom pathlib import Path\n\nfrom helps import hangs\n\n\n"
OK = "def test_one():\n    assert 1 == 1\n\n\n"
FAIL = "def test_bad():\n    print('text of bad')\n    assert 1 == 2\n\n\n"
LATER = "\n\ndef test_later():\n    assert 1 == 1\n"
STOCKS = '''import os, signal, time
from purba import Checkpoints, Fingerprints


class Slow(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        return 1

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        os.kill(int(os.environ["PURBA"]), signal.SIGINT)
        time.sleep(1)

    def fingerprint(self, value: int, /) -> int:
        return value


def lend() -> int:
    raise ValueError("closed")
'''
LIMIT = 13  # a first SIGHUP gives a run 10 s
S = {
    # name: (files, signals [(target, name)], reads stdout)
    "second in a call": ({"test_a.py": HEAD + OK + FAIL + CATCH.format(n="test_hangs") + LATER}, [("group", "INT"), ("group", "INT")], True),
    "second in a load": ({"test_a.py": HEAD + "print('text of the load')\nhangs('and more')\n\n\n" + OK}, [("group", "INT"), ("group", "TERM")], True),
    "second, nobody reads": ({"test_a.py": HEAD + "def test_big():\n    hangs('x' * 900_000)\n    assert 1 == 1\n"}, [("group", "INT"), ("group", "INT")], False),
    "hup deadline": ({"test_a.py": HEAD + OK + CATCH.format(n="test_hangs") + LATER}, [("purba", "HUP")], True),
    "1993 load of a replay": ({"test_load.py": "import os\nimport signal\nimport threading\nfrom pathlib import Path\n\nthreading.Thread(target=threading.Event().wait, daemon=True).start()\nran = Path(os.environ['MARK'])\n\nif ran.exists():\n    signal.signal(signal.SIGINT, signal.SIG_IGN)\n    os.kill(int(os.environ['PURBA']), signal.SIGINT)\n    raise ValueError('the load of the replay')\n\n\ndef test_one():\n    ran.touch()\n    assert 1 + 1 == 2\n    assert 2 + 2 == 4\n"}, [], True),
    "1995 undo after a build": ({"stocks.py": STOCKS, "test_build.py": "from purba import use\nfrom stocks import Slow, lend\n\n\ndef test_one(rows: int = use(Slow), n: int = use(lend)) -> None:\n    got = rows + n\n    assert got == 2\n"}, [], True),
    "1995 undo after a call": ({"stocks.py": STOCKS, "test_call.py": "from purba import use\nfrom stocks import Slow\n\n\ndef test_one(rows: int = use(Slow)) -> None:\n    got = rows\n    assert got == 1\n"}, [], True),
    "to the test alone": ({"test_a.py": HEAD + "def test_waits():\n    Path(os.environ['MARK']).write_text(str(os.getpid()))\n    time.sleep(60)\n    assert 1 == 1\n" + LATER}, [("mark", "INT")], True),
    "to the zygote alone": ({"test_a.py": HEAD + "def test_waits():\n    Path(os.environ['MARK']).write_text(str(os.getppid()))\n    time.sleep(3)\n    assert 1 == 1\n" + LATER}, [("mark", "INT")], True),
    "to the reader alone": ({"helper.py": "import os, time\nfrom pathlib import Path\n\n\ndef slow(pid):\n    if os.getpid() != pid:\n        Path(os.environ['MARK'] + '.new').write_text(str(os.getpid()))\n        os.rename(os.environ['MARK'] + '.new', os.environ['MARK'])\n        time.sleep(3)\n    return 1\n", "test_a.py": "import os\nfrom helper import slow\n\n\ndef test_reads():\n    pid = os.getpid()\n    assert 1 == 2\n    assert slow(pid) == 2\n\n\ndef test_later():\n    assert 1 == 1\n"}, [("mark", "INT")], True),
}


def defaults():
    # A job that a shell starts with `&` ignores SIGINT, and a child keeps that.
    for signum in (signal.SIGINT, signal.SIGQUIT, signal.SIGALRM):
        signal.signal(signum, signal.SIG_DFL)


def run(purba, name):
    files, signals, reads = S[name]
    folder = Path(tempfile.mkdtemp(prefix="p1969-", dir=os.environ.get("PROBE_TMP")))
    root = folder / "run"
    root.mkdir()
    (root / "pyproject.toml").write_text("[tool.purba]\n")
    (root / "helps.py").write_text(HANGS)
    for file, text in files.items():
        (root / file).parent.mkdir(exist_ok=True)
        (root / file).write_text(text)
    mark = folder / "mark"
    env = dict(os.environ, MARK=str(mark), PYTHONPATH=str(root), PURBA_RANDOM_SEED="7")
    module = next(file for file in files if file.startswith("test_"))
    child = subprocess.Popen(["bash", "-c", 'PURBA=$$ exec "$0" "$1"', purba, module], cwd=root, env=env, start_new_session=True, preexec_fn=defaults, stdout=subprocess.PIPE, stderr=subprocess.STDOUT if reads else subprocess.DEVNULL)
    start = time.monotonic()
    for at, (target, signame) in enumerate(signals):
        while not mark.exists() and time.monotonic() - start < 20:
            time.sleep(0.01)
        time.sleep(0.5)
        signum = getattr(signal, "SIG" + signame)
        start = time.monotonic()
        if target == "group":
            os.killpg(child.pid, signum)
        else:
            os.kill(child.pid if target == "purba" else int(mark.read_text()), signum)
    if not reads:
        child.wait(LIMIT)
        took = time.monotonic() - start
        out = f"<{len(child.stdout.read())} bytes>"
    else:
        try:
            out = child.communicate(timeout=LIMIT)[0].decode()
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGKILL)
            out = "LIVED on\n" + child.communicate()[0].decode()
        took = time.monotonic() - start
    left = subprocess.run(["pgrep", "-g", str(child.pid)], capture_output=True, text=True).stdout.split()
    return f"=== {name}\n{out.rstrip()}\n[exit {child.returncode}] {took:.2f} s after the last signal, {len(left)} processes left"


if __name__ == "__main__":
    purba, names = sys.argv[1], sys.argv[2:] or list(S)
    with ThreadPoolExecutor(len(names)) as pool:
        for text in pool.map(lambda name: run(purba, name), names):
            print(text, flush=True)
