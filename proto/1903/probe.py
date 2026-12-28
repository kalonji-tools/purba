"""PROTOTYPE (#1903), throwaway: does each test keep its outcome when purba loads a library once?

Runs each scenario under each candidate, with one case at a time and with four, and compares
the screen, the exit code, the log and the processes left with the run that shares nothing.

usage: python -I probe.py <purba> [scenario ...]
SHARES picks the candidates, PROBE_JOBS how many runs go at once, PROBE_SCALE how long it waits.
"""
import concurrent.futures
import os
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

# A shell that starts this in the background ignores SIGINT, and purba would inherit that.
signal.signal(signal.SIGINT, signal.default_int_handler)

PURBA = str(Path(sys.argv[1]).absolute())
ONLY = sys.argv[2:]
SHARES = os.environ.get("SHARES", "own first lead all").split()
SCALE = float(os.environ.get("PROBE_SCALE", "1"))
JOBS = int(os.environ.get("PROBE_JOBS", "12"))

LIBS = {
    "tree/__init__.py": "",
    "tree/leaf.py": "NAME = 'leaf'\n",
    "mode.py": "import os\nMODE = os.environ.get('MODE', 'plain')\n",
    "vers.py": "VERSION = 1\n",
    "reg.py": "ORDER = []\n",
    "one.py": "import reg\nreg.ORDER.append('one')\n",
    "two.py": "import reg\nreg.ORDER.append('two')\n",
    "lthread.py": "import threading\nT = threading.Thread(target=threading.Event().wait, daemon=True)\nT.start()\n",
    "lfile.py": "F = open(__file__ + '.txt')\n",
    "lfile.py.txt": "first\nsecond\n",
    "lmap.py": "import mmap\nM = mmap.mmap(-1, 1)\n",
    "lproc.py": "import subprocess\nP = subprocess.Popen(['sleep', '30'])\n",
    "latexit.py": "import atexit, os\n\ndef bye():\n    with open(os.environ['LOG'], 'a') as f:\n        f.write('bye\\n')\n\natexit.register(bye)\n",
    "lfilter.py": "import warnings\nwarnings.filterwarnings('ignore', message='nothing')\n",
    "lsignal.py": "import signal\nsignal.signal(signal.SIGUSR2, lambda *a: None)\n",
    "lseed.py": "import random\nrandom.seed(0)\n",
    "lwarns.py": "import warnings\nwarnings.warn('old', DeprecationWarning)\n",
    "lhook.py": "import sys\nsys.excepthook = lambda *a: None\n",
    "lfinder.py": "import sys\n\nclass Finder:\n    def find_spec(self, name, path, target=None):\n        return None\n\nsys.meta_path.append(Finder())\n",
    "lraises.py": "raise ValueError('no')\n",
    "lprints.py": "print('hello from the import')\n",
    "lpid.py": "import os\nPID = os.getpid()\n",
    "lloads.py": "import os\nwith open(os.environ['LOG'], 'a') as f:\n    f.write('load\\n')\n",
    "lhangs.py": "import time\ntime.sleep(60)\n",
    "lcaller.py": "import sys\nframe = sys._getframe(1)\nwhile 'importlib' in frame.f_code.co_filename:\n    frame = frame.f_back\nCALLER = frame.f_globals.get('__name__', '')[:5]\n",
    "lmodules.py": "import sys\nCOUNT = len(sys.modules)\n",
    "lexits.py": "import os\nos._exit(3)\n",
    "helper.py": "WHO = 'library'\n",
}


def test(got, want, name="test_a"):
    return f"\n\ndef {name}() -> None:\n    got = {got}\n    assert got == {want}\n"


def twice(imports, got, want):
    text = f"{imports}\n" + test(got, want) + test(got, want, "test_b")
    return {"test_1.py": text, "test_2.py": text}


SCENARIOS = {
    "submodule": {
        "test_1.py": "import tree.leaf\n" + test("tree.leaf.NAME", "'leaf'"),
        "test_2.py": "import tree\n" + test("tree.leaf.NAME", "'leaf'"),
        "test_3.py": "import tree.leaf\n" + test("tree.leaf.NAME", "'leaf'"),
        "test_4.py": "import tree\n" + test("tree.__name__", "'tree'"),
    },
    "environment": {
        "test_1.py": "import os\n\nos.environ['MODE'] = 'fast'\n\nimport mode\n" + test("mode.MODE", "'fast'"),
        "test_2.py": "import mode\n" + test("mode.MODE", "'plain'"),
        "test_3.py": "import os\n\nos.environ['MODE'] = 'fast'\n\nimport mode\n" + test("mode.MODE", "'fast'"),
    },
    "path": {
        **{
            f"test_{n}.py": "import sys\nfrom pathlib import Path\n\nsys.path.insert(0, str(Path(__file__).parent / 'extra'))\n\nimport vers\n"
            + test("vers.VERSION", "2")
            for n in (1, 2)
        },
        "extra/vers.py": "VERSION = 2\n",
    },
    "order": {
        "test_1.py": "import one\nimport two\nimport reg\n" + test("reg.ORDER", "['one', 'two']"),
        "test_2.py": "import two\nimport one\nimport reg\n" + test("reg.ORDER", "['two', 'one']"),
        "test_3.py": "import one\nimport two\nimport reg\n" + test("reg.ORDER", "['one', 'two']"),
    },
    "thread": twice("import lthread", "lthread.T.is_alive()", "True"),
    "file": twice("import lfile", "lfile.F.readline()", "'first\\n'"),
    "mapping": twice("import lmap", "lmap.M.read(1)", "b'\\0'"),
    "process": twice("import lproc", "lproc.P.poll()", "None").copy(),
    "atexit": twice("import latexit", "latexit.bye.__name__", "'bye'"),
    "filter": twice("import lfilter", "lfilter.__name__", "'lfilter'"),
    "signal": twice("import lsignal\nimport signal", "signal.getsignal(signal.SIGUSR2).__name__", "'<lambda>'"),
    "seed": twice("import lseed\nimport random\n\nDRAWN = random.random()", "DRAWN", "0.8444218515250481"),
    "warns": twice("import lwarns", "lwarns.__name__", "'lwarns'"),
    "hook": twice("import lhook", "lhook.__name__", "'lhook'"),
    "finder": twice("import sys\n\nimport lfinder", "type(sys.meta_path[-1]).__name__", "'Finder'"),
    "raises": {
        **twice("import lraises", "lraises.__name__", "'lraises'"),
        "test_3.py": "try:\n    import lraises\nexcept ValueError:\n    lraises = None\n" + test("lraises", "None"),
    },
    "prints": twice("import lprints", "lprints.__name__", "'lprints'"),
    "exits": twice("import lexits", "lexits.__name__", "'lexits'"),
    "pid": twice("import os\n\nimport lpid", "lpid.PID == os.getppid()", "True"),
    "caller": twice("import lcaller", "lcaller.CALLER", "'test_'"),
    "modules": twice("import lmodules", "lmodules.COUNT", "0"),
    "changes": {
        "test_1.py": "import reg\n\nreg.ORDER.append('mine')\n" + test("reg.ORDER", "['mine']"),
        "test_2.py": "import reg\n" + test("reg.ORDER", "[]"),
        "test_3.py": "import reg\n" + test("reg.ORDER", "[]"),
    },
    "loads": twice("import lloads", "lloads.__name__", "'lloads'"),
    "beside": {
        f"{folder}/{name}": text
        for folder in ("east", "west")
        for name, text in {
            "helper.py": f"WHO = '{folder}'\n",
            f"test_{folder}.py": "import helper\n" + test("helper.WHO", f"'{folder}'"),
        }.items()
    }
    | {f"south/test_s{n}.py": "import helper\n" + test("helper.WHO", "'library'") for n in (1, 2)},
    "interrupt-import": twice("import lhangs", "lhangs.__name__", "'lhangs'"),
    "interrupt-group": twice("import lhangs", "lhangs.__name__", "'lhangs'"),
    "interrupt-test": {
        f"test_{n}.py": "import time\n\nimport reg\n\n\ndef test_a() -> None:\n    time.sleep(30)\n    got = reg.ORDER\n    assert got == []\n"
        for n in (1, 2)
    },
    "kill-import": twice("import lhangs", "lhangs.__name__", "'lhangs'"),
    "kill-test": {
        f"test_{n}.py": "import time\n\nimport reg\n\n\ndef test_a() -> None:\n    time.sleep(30)\n    got = reg.ORDER\n    assert got == []\n"
        for n in (1, 2)
    },
}
# `is` reads None better, and purba asks for it.
SCENARIOS["process"] = {n: t.replace("got == None", "got is None") for n, t in SCENARIOS["process"].items()}
SCENARIOS["raises"]["test_3.py"] = SCENARIOS["raises"]["test_3.py"].replace("got == None", "got is None")
SCENARIOS["thread"] = {n: t.replace("got == True", "got is True") for n, t in SCENARIOS["thread"].items()}
SCENARIOS["pid"] = {n: t.replace("got == True", "got is True") for n, t in SCENARIOS["pid"].items()}


def left(session):
    """The processes of the group of purba that still run: each one stays in it."""
    listed = subprocess.run(["ps", "-A", "-o", "pid=,pgid=,stat=,comm="], capture_output=True, text=True).stdout
    rows = [line.split(None, 3) for line in listed.splitlines()]
    return [
        (int(pid), Path(name).name)
        for pid, group, state, name in rows
        if int(group) == session and not state.startswith("Z")
    ]


def run(scenario, share, cases, told=False):
    with tempfile.TemporaryDirectory(prefix="purba-1903-") as home:
        home = Path(home)
        for name, text in LIBS.items():
            path = home / "libs" / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        project = home / "project"
        project.mkdir()
        (project / "pyproject.toml").write_text("[tool.purba]\n")
        for name, text in SCENARIOS[scenario].items():
            path = project / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        log = home / "log"
        log.touch()
        env = {
            "PATH": os.environ["PATH"],
            "HOME": str(home),
            "PYTHONPATH": str(home / "libs"),
            "LOG": str(log),
            "PURBA_PROTO_SHARE": share,
            "PURBA_PROTO_CASES": str(cases),
            "PURBA_PROTO_DEATH": "guard",
            "PURBA_PROTO_GRACE_MS": "500",
            **{k: v for k, v in os.environ.items() if k in ("PURBA_PROTO_RESEED", "PURBA_PROTO_ALWAYS")},
        }
        if told:
            env["PURBA_PROTO_TOLD"] = "1"
        if scenario == "beside":
            env["PURBA_PROTO_BASE"] = "1"
        out = (home / "out").open("w+")
        started = time.monotonic()
        purba = subprocess.Popen(
            [PURBA, "."], cwd=project, env=env, stdin=subprocess.DEVNULL,
            stdout=out, stderr=subprocess.STDOUT, start_new_session=True,
        )
        if scenario.startswith(("interrupt", "kill")):
            time.sleep(1.5 * SCALE)
            if scenario == "interrupt-group":
                os.killpg(purba.pid, signal.SIGINT)
            elif scenario.startswith("interrupt"):
                purba.send_signal(signal.SIGINT)
            else:
                purba.kill()
        try:
            code = purba.wait(8 * SCALE)
        except subprocess.TimeoutExpired:
            code = "hangs"
        took = time.monotonic() - started
        time.sleep(1.5 if scenario.startswith("kill") else 0.4)
        stay = left(purba.pid)
        for pid, _ in stay:
            os.kill(pid, signal.SIGKILL)
        if code == "hangs":
            purba.kill()
            purba.wait()
        out.seek(0)
        text = out.read().replace(str(home), "<home>")
        logged = log.read_text().split()
        return {
            "screen": text,
            "code": code,
            "log": f"{len(logged)} {logged[0] if logged else ''}".strip(),
            "left": sorted(name for _, name in stay),
        }, took


def main():
    names = ONLY or list(SCENARIOS)
    jobs = {}
    with concurrent.futures.ThreadPoolExecutor(JOBS) as pool:
        for name in names:
            for cases in (1, 4):
                for share in ("off", *SHARES):
                    jobs[name, cases, share] = pool.submit(run, name, share, cases)
        says = {
            (name, share): pool.submit(run, name, share, 1, True)
            for name in names
            for share in SHARES
            if share != "all"
        }
        got = {key: job.result() for key, job in jobs.items()}
        says = {
            key: [line for line in job.result()[0]["screen"].splitlines() if line.startswith("holder:")]
            for key, job in says.items()
        }
    print(f"{'scenario':18} {'N':>1}  {' '.join(f'{share:8}' for share in SHARES)}   (against the run that shares nothing)")
    details = []
    for name in names:
        for cases in (1, 4):
            control = got[name, cases, "off"][0]
            row = []
            for share in SHARES:
                here = got[name, cases, share][0]
                differs = [part for part in control if here[part] != control[part]]
                row.append("same" if not differs else "DIFFERS")
                if differs:
                    details.append((name, cases, share, differs, control, here))
            print(f"{name:18} {cases}  " + " ".join(f"{cell:8}" for cell in row))
        one, four = got[name, 1, "off"][0], got[name, 4, "off"][0]
        if one != four:
            print(f"{'':18}    the control itself differs between N=1 and N=4")
    print("\n=== what purba shared, N=1")
    for (name, share), lines in says.items():
        print(f"{name:18} {share:6} " + ("; ".join(lines).replace("holder: ", "") or "nothing"))
    print("\n=== the screen of the control, N=1")
    for name in names:
        control, took = got[name, 1, "off"]
        print(f"--- {name}: exit {control['code']}, log {control['log']}, left {control['left']}")
        print(control["screen"].rstrip())
    print("\n=== each difference")
    for name, cases, share, differs, control, here in details:
        print(f"--- {name} N={cases} {share}: {', '.join(differs)}")
        for part in differs:
            print(f"  control: {control[part]!r}"[:700])
            print(f"  {share:7}: {here[part]!r}"[:700])


main()
