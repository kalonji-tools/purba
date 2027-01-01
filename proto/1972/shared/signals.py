"""PROTOTYPE (#1972): signals.py PURBA OUT: what a signal to purba does to a shared stock. It prints what the server logged, and what outlives the run."""
import os, signal, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

# A shell that starts this with & ignores SIGINT here, and each child would too.
signal.signal(signal.SIGINT, signal.default_int_handler)
purba, out = sys.argv[1], Path(sys.argv[2])
SRV = str(Path(__file__).resolve().parent / "srv.py")


def text(start: str = "", stop: str = "", body: str = "", print_: str = "") -> str:
    return f'''import os, subprocess, sys, time, urllib.request

from purba import Checkpoints, Fingerprints, Shared, use

LOG = os.environ["LOG"]


def note(word: str) -> None:
    with open(LOG, "a") as file:
        print(word, file=file)


def get(url: str) -> str:
    with urllib.request.urlopen(url, timeout=5) as reply:
        return reply.read().decode()


class Web(Shared[str], Fingerprints[str]):
    def start(self) -> str:
        note("start runs")
        {start or "pass"}
        self.process = subprocess.Popen([sys.executable, "{SRV}", "0"], stdout=subprocess.PIPE, text=True)
        with self.process.stdout as out:
            return out.readline().strip()

    def stop(self, value: str, /) -> None:
        note("stop runs")
        {stop or "pass"}
        self.process.terminate()
        self.process.wait()
        note("stop ended")

    def fingerprint(self, value: str, /) -> object:
        {print_ or "pass"}
        return get(value + "/get")


class Row(Checkpoints[str, int], Fingerprints[str]):
    def __init__(self, url: str = use(Web)) -> None:
        self.url = url

    def open(self) -> str:
        return self.url

    def checkpoint(self, value: str, /) -> int:
        return 0

    def restore(self, value: str, mark: int, /) -> None:
        get(value + "/get")
        note("the undo of the case reached the server")

    def fingerprint(self, value: str, /) -> object:
        return get(value + "/get")


def test_a(url: str = use(Row)) -> None:
    note("the case runs")
    {body or "pass"}
    said = get(url + "/get")
    assert said == "0"


def test_b(url: str = use(Web)) -> None:
    said = get(url + "/get")
    assert said == "0"
'''


# The text, the line of the log to wait for, and each signal: to whom, which, and the wait before it.
SCENARIOS = {
    "ctrl-c-in-a-case": (text(body="time.sleep(20)"), "the case runs", [("group", signal.SIGINT, 0.3)]),
    "sigterm-to-purba-in-a-case": (text(body="time.sleep(20)"), "the case runs", [("purba", signal.SIGTERM, 0.3)]),
    "ctrl-c-in-start": (text(start="time.sleep(20)"), "start runs", [("group", signal.SIGINT, 0.3)]),
    "ctrl-c-in-a-fingerprint": (text(print_="note('print runs'); time.sleep(20)"), "print runs", [("group", signal.SIGINT, 0.3)]),
    "ctrl-c-twice-in-a-case": (text(body="\n    try:\n        time.sleep(20)\n    except KeyboardInterrupt:\n        time.sleep(20)"), "the case runs", [("group", signal.SIGINT, 0.3), ("group", signal.SIGINT, 0.5)]),
    "ctrl-c-twice-in-stop": (text(stop="time.sleep(20)"), "stop runs", [("group", signal.SIGINT, 0.3), ("group", signal.SIGINT, 0.5)]),
    "sigkill-to-purba-in-a-case": (text(body="time.sleep(20)"), "the case runs", [("purba", signal.SIGKILL, 0.3)]),
}


def run(name: str) -> str:
    folder = out / name
    (folder / "tests").mkdir(parents=True)
    (folder / "pyproject.toml").write_text("[tool.purba]\n")
    (folder / "tests/test_web.py").write_text(SCENARIOS[name][0])
    log, mark = out / f"{name}.log", f"PROJECT={folder}"
    log.touch()
    env = {**os.environ, "LOG": str(log), "PROJECT": str(folder)}
    with open(folder / "said", "w") as said:
        process = subprocess.Popen([purba, "--random-seed", "81"], cwd=folder, env=env, stdout=said, stderr=said, start_new_session=True)
    _, wait_for, signals = SCENARIOS[name]
    until = time.monotonic() + 20
    while wait_for not in log.read_text() and time.monotonic() < until:
        time.sleep(0.02)
    began = time.monotonic()
    for whom, signum, pause in signals:
        time.sleep(pause)
        (os.killpg if whom == "group" else os.kill)(process.pid, signum)
    code = process.wait(40)
    took = time.monotonic() - began

    def left() -> list[str]:
        found = []
        for entry in Path("/proc").iterdir():
            try:
                if entry.name.isdigit() and mark.encode() in (entry / "environ").read_bytes().split(b"\0"):
                    found.append((entry / "cmdline").read_bytes().replace(b"\0", b" ").decode().strip()[-60:])
            except OSError:
                pass
        return found

    at_end, later = left(), []
    for _ in range(30):
        later = left()
        if not later:
            break
        time.sleep(0.1)
    lines = "\n".join("    " + line for line in log.read_text().replace(str(folder), "").splitlines())
    told = "\n".join("    " + line for line in (folder / "said").read_text().splitlines())
    return f"## {name}\nexit {code}, {'under 2 s' if took < 2 else f'{took:.0f} s'} after the first signal\nsaid\n{told}\nlog\n{lines}\nleft at the exit: {len(at_end)}, left 3 s later: {later}\n"


with ThreadPoolExecutor(len(SCENARIOS)) as pool:
    print("\n".join(pool.map(run, SCENARIOS)))
