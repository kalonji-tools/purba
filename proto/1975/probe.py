"""PROTOTYPE (#1975), throwaway: does a test read the same with a holder as on main?

Runs each scenario on the control wheel and under each way of the prototype, and compares the
screen, the exit code, the log and the processes left.

usage: python -I probe.py <purba of main> <purba of the prototype> [scenario ...]
WAYS picks the ways, PROBE_JOBS how many runs go at once. SHOW=1 prints each screen that differs.
"""
import concurrent.futures
import os
import re
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

# A shell that starts this in the background ignores SIGINT, and purba would inherit that.
signal.signal(signal.SIGINT, signal.default_int_handler)

MAIN, PROTO, *ONLY = sys.argv[1:]
WAYS = os.environ.get("WAYS", "off record folder mark").split()
JOBS = int(os.environ.get("PROBE_JOBS", "8"))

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
    "lprocdies.py": "import os, subprocess\nP = subprocess.Popen(['sleep', '30'])\nos._exit(3)\n",
    "lforks.py": "import os\nPID = os.fork()\nif PID == 0:\n    import time\n    time.sleep(3)\n    os._exit(0)\n",
    "lforksdies.py": "import os, time\nif os.fork() == 0:\n    time.sleep(3)\n    os._exit(0)\nos._exit(3)\n",
    "latexit.py": "import atexit, os\n\ndef bye():\n    with open(os.environ['LOG'], 'a') as f:\n        f.write('bye\\n')\n\natexit.register(bye)\n",
    "latexit2.py": "import atexit, os\n\ndef bye():\n    with open(os.environ['LOG'], 'a') as f:\n        f.write('bye two\\n')\n\natexit.register(bye)\n",
    "ltemp.py": "import atexit, shutil, tempfile\nD = tempfile.mkdtemp()\natexit.register(shutil.rmtree, D, True)\n",
    "ltemp2.py": "import tempfile\nT = tempfile.TemporaryDirectory()\nD = T.name\n",
    "lfilter.py": "import warnings\nwarnings.filterwarnings('ignore', message='nothing')\n",
    "lsignal.py": "import signal\nsignal.signal(signal.SIGUSR2, lambda *a: None)\n",
    "lseed.py": "import random\nrandom.seed(0)\n",
    "lrandom.py": "import random\nR = random.Random()\n",
    "lwarns.py": "import warnings\nwarnings.warn('old', DeprecationWarning)\n",
    "lhook.py": "import sys\nsys.excepthook = lambda *a: None\n",
    "lfinder.py": "import sys\n\nclass Finder:\n    def find_spec(self, name, path, target=None):\n        return None\n\nsys.meta_path.append(Finder())\n",
    "lraises.py": "raise ValueError('no')\n",
    "lprints.py": "print('hello from the import')\n",
    "lpid.py": "import os\nPID = os.getpid()\n",
    "lloads.py": "import os\nwith open(os.environ['LOG'], 'a') as f:\n    f.write('load\\n')\n",
    "lhangs.py": "import time\ntime.sleep(60)\n",
    "lspins.py": "import time\nwhile True:\n    try:\n        time.sleep(60)\n    except BaseException:\n        pass\n",
    "lcaller.py": "import sys\nframe = sys._getframe(1)\nwhile 'importlib' in frame.f_code.co_filename:\n    frame = frame.f_back\nCALLER = frame.f_globals.get('__name__', '')[:5]\n",
    "lmodules.py": "import sys\nCOUNT = len(sys.modules)\n",
    "lexits.py": "import os\nos._exit(3)\n",
    "lbreaks.py": "breakpoint()\n",
    "lthreadraises.py": "import threading\ndef f():\n    raise ValueError('of a thread')\nT = threading.Thread(target=f)\nT.start()\nT.join()\n",
    "loptional.py": "try:\n    import tools\n    WHO = tools.WHO\nexcept ImportError:\n    WHO = 'none'\n",
    "lforkparent.py": "import os\nos.register_at_fork(before=lambda: None, after_in_parent=lambda: print('forks'))\n",
    "lforkchild.py": "import os\nos.register_at_fork(after_in_child=lambda: print('forked'))\n",
    "lcycle.py": "import os\n\nclass Node:\n    def __del__(self):\n        with open(os.environ['LOG'], 'a') as f:\n            f.write('gone\\n')\n\nNODE = Node()\nNODE.me = NODE\n\ndef drop():\n    global NODE\n    del NODE\n    return 1\n\ndef tracked():\n    import gc\n    return any(one is NODE for one in gc.get_objects())\n",
    "lcompiles.py": "PATTERN = '\\d+'\n",
    "helper.py": "WHO = 'library'\n",
}


def test(got, want, name="test_a"):
    rel = "is" if want in ("True", "None") else "=="
    return f"\n\ndef {name}() -> None:\n    got = {got}\n    assert got {rel} {want}\n"


def twice(imports, got, want):
    text = f"{imports}\n" + test(got, want) + test(got, want, "test_b")
    return {"test_1.py": text, "test_2.py": text}


SLEEPS = {
    f"test_{n}.py": "import time\n\nimport reg\n\n\ndef test_a() -> None:\n    time.sleep(30)\n    got = reg.ORDER\n    assert got == []\n"
    for n in (1, 2)
}
SEES_ENV = "import mode\n" + test("mode.MODE", "'fast'")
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
    "order": {
        "test_1.py": "import one\nimport two\nimport reg\n" + test("reg.ORDER", "['one', 'two']"),
        "test_2.py": "import two\nimport one\nimport reg\n" + test("reg.ORDER", "['two', 'one']"),
        "test_3.py": "import one\nimport two\nimport reg\n" + test("reg.ORDER", "['one', 'two']"),
    },
    "thread": twice("import lthread", "lthread.T.is_alive()", "True"),
    "file": twice("import lfile", "lfile.F.readline()", "'first\\n'"),
    "mapping": twice("import lmap", "lmap.M.read(1)", "b'\\0'"),
    "process": twice("import lproc", "lproc.P.poll()", "None"),
    "process-holder-dies": twice("import lprocdies", "lprocdies.P.poll()", "None"),
    "forks": twice("import lforks", "lforks.PID > 0", "True"),
    "forks-holder-dies": twice("import lforksdies", "lforksdies.__name__", "'lforksdies'"),
    "atexit": twice("import latexit", "latexit.bye.__name__", "'bye'"),
    "atexit-chain": {
        "test_1.py": "import latexit\n" + test("latexit.bye.__name__", "'bye'"),
        "test_2.py": "import latexit\nimport latexit2\n" + test("latexit2.bye.__name__", "'bye'"),
    },
    "temp-atexit": twice("import os\n\nimport ltemp", "os.path.isdir(ltemp.D)", "True"),
    "temp-finalizer": twice("import os\n\nimport ltemp2", "os.path.isdir(ltemp2.D)", "True"),
    "fork-hook-parent": twice("import lforkparent", "lforkparent.__name__", "'lforkparent'"),
    "fork-hook-child": twice("import lforkchild", "lforkchild.__name__", "'lforkchild'"),
    # Two holders, one below the other, that end while modules are left.
    "chain-ends": {
        "test_1.py": "import reg\nimport one\n" + test("reg.ORDER", "['one']"),
        "test_2.py": "import reg\nimport two\n" + test("reg.ORDER", "['two']"),
        "test_3.py": "import vers\n" + test("vers.VERSION", "1"),
    },
    # Two that `gc.freeze()` in a holder changes.
    "cycle": twice("import lcycle", "lcycle.drop()", "1"),
    "tracked": twice("import lcycle", "lcycle.tracked()", "True"),
    "syntax-warning": twice("import lcompiles", "lcompiles.__name__", "'lcompiles'"),
    "syntax-warning-refused": twice("import lcompiles\nimport lprints", "lcompiles.__name__", "'lcompiles'"),
    "filter": twice("import lfilter", "lfilter.__name__", "'lfilter'"),
    "signal": twice("import lsignal\nimport signal", "signal.getsignal(signal.SIGUSR2).__name__", "'<lambda>'"),
    "seed": twice("import lseed\nimport random\n\nDRAWN = random.random()", "DRAWN == 0.8444218515250481", "True"),
    "generator": {
        f"test_{n}.py": "import os\n\nimport lrandom\n"
        + "".join(
            f"\n\ndef test_{c}() -> None:\n    with open(os.environ['LOG'], 'a') as f:\n        f.write(f'{{lrandom.R.random()}}\\n')\n    got = 1\n    assert got == 1\n"
            for c in "ab"
        )
        for n in (1, 2)
    },
    "warns": twice("import lwarns", "lwarns.__name__", "'lwarns'"),
    "hook": twice("import lhook", "lhook.__name__", "'lhook'"),
    "finder": twice("import sys\n\nimport lfinder", "type(sys.meta_path[-1]).__name__", "'Finder'"),
    "raises": {
        **twice("import lraises", "lraises.__name__", "'lraises'"),
        "test_3.py": "try:\n    import lraises\nexcept ValueError:\n    lraises = None\n" + test("lraises", "None"),
    },
    "prints": twice("import lprints", "lprints.__name__", "'lprints'"),
    "exits": twice("import lexits", "lexits.__name__", "'lexits'"),
    "breaks": twice("import lbreaks", "lbreaks.__name__", "'lbreaks'"),
    "thread-raises": twice("import lthreadraises", "lthreadraises.__name__", "'lthreadraises'"),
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
            "tools.py": f"WHO = '{folder}'\n",
            f"test_{folder}.py": "import tools\n" + test("tools.WHO", f"'{folder}'"),
            f"test_{folder}2.py": "import tools\n" + test("tools.WHO", f"'{folder}'"),
        }.items()
    },
    # What a library imports sits in the base folder.
    "beside-optional": {
        "east/tools.py": "WHO = 'east'\n",
        "east/test_e.py": "import loptional\n" + test("loptional.WHO", "'east'"),
        "west/test_w.py": "import loptional\n" + test("loptional.WHO", "'none'"),
    },
    # The package around the module runs before the imports of the module.
    "package-environment": {
        "pkg/__init__.py": "import os\n\nos.environ['MODE'] = 'fast'\n",
        "pkg/test_1.py": SEES_ENV,
        "pkg/test_2.py": SEES_ENV,
    },
    "package-plain": {
        "pkg/__init__.py": "import reg\n\nreg.ORDER.append('pkg')\n",
        "pkg/test_1.py": "import one\nimport reg\n" + test("reg.ORDER", "['pkg', 'one']"),
        "pkg/test_2.py": "import one\nimport reg\n" + test("reg.ORDER", "['pkg', 'one']"),
    },
    # A package that imports a test module of its own.
    "package-own": {
        "pkg/__init__.py": "from pkg import test_1\n",
        "pkg/test_1.py": "import reg\n" + test("reg.ORDER", "[]"),
        "pkg/test_2.py": "import reg\n" + test("reg.ORDER", "[]"),
    },
    # Tests that sit in the package that they test.
    "in-tree": {
        "proj/__init__.py": "import reg\n\nreg.ORDER.append('proj')\n",
        "proj/core.py": "ONE = 1\n",
        "proj/tests/__init__.py": "",
        "proj/tests/test_1.py": "import proj.core\nimport reg\n" + test("(proj.core.ONE, reg.ORDER)", "(1, ['proj'])"),
        "proj/tests/test_2.py": "import proj.core\nimport reg\n" + test("(proj.core.ONE, reg.ORDER)", "(1, ['proj'])"),
    },
    # A folder whose tests cannot import a library that the tests of another folder import.
    "refused-in-one-folder": {
        "east/tools.py": "raise ValueError('east')\n",
        "east/test_e.py": "import tools\n" + test("tools.WHO", "'east'"),
        "west/tools.py": "import reg\nreg.ORDER.append('west')\n",
        "west/test_w.py": "import tools\nimport reg\n" + test("reg.ORDER", "['west']"),
        "west/test_w2.py": "import tools\nimport reg\n" + test("reg.ORDER", "['west']"),
    },
    "pythonpath": {
        "pyproject.toml": "[tool.purba]\npythonpath = ['src']\n",
        "src/proj/__init__.py": "ONE = 1\n",
        "tests/test_1.py": "import proj\n" + test("proj.ONE", "1"),
        "tests/test_2.py": "import proj\n" + test("proj.ONE", "1"),
    },
    "pythonpath-hides": {
        "pyproject.toml": "[tool.purba]\npythonpath = ['src']\n",
        "src/vers.py": "VERSION = 2\n",
        "tests/test_1.py": "import vers\n" + test("vers.VERSION", "2"),
        "tests/test_2.py": "import reg\n" + test("reg.ORDER", "[]"),
    },
    "limit": {"pyproject.toml": "[tool.purba]\ntimeout = '1 s'\n", **twice("import lhangs", "lhangs.__name__", "'lhangs'")},
    "limit-spins": {"pyproject.toml": "[tool.purba]\ntimeout = '1 s'\n", "test_1.py": "import lspins\n" + test("lspins.__name__", "'lspins'")},
    # Here main and the prototype differ by design: the parent of the zygote is purba, or the holder.
    "parent-dies": {
        "test_1.py": "import reg\nimport os, signal\n\nos.kill(os.getppid(), signal.SIGKILL)\n" + test("reg.ORDER", "[]"),
        "test_2.py": "import reg\n" + test("reg.ORDER", "[]"),
    },
    "interrupt-import": twice("import lhangs", "lhangs.__name__", "'lhangs'"),
    "interrupt-group": twice("import lhangs", "lhangs.__name__", "'lhangs'"),
    "interrupt-second": {"test_1.py": "import lspins\n" + test("lspins.__name__", "'lspins'")},
    "interrupt-test": SLEEPS,
    "interrupt-test-second": SLEEPS,
    "kill-import": twice("import lhangs", "lhangs.__name__", "'lhangs'"),
    "kill-test": SLEEPS,
}
SLOW = ("limit-spins",)


def left(group):
    """The processes of the group of purba that still run: each one stays in it."""
    listed = subprocess.run(["ps", "-A", "-o", "pid=,pgid=,stat=,comm="], capture_output=True, text=True).stdout
    rows = [line.split(None, 3) for line in listed.splitlines()]
    return [
        (int(pid), Path(name).name)
        for pid, its, state, name in rows
        if int(its) == group and not state.startswith("Z")
    ]


def run(scenario, purba, way):
    with tempfile.TemporaryDirectory(prefix="purba-1975-") as home:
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
            "TMPDIR": str(home),
            "PYTHONPATH": str(home / "libs"),
            "PYTHONDONTWRITEBYTECODE": "1",
            "LOG": str(log),
        }
        if scenario.startswith("syntax"):
            del env["PYTHONDONTWRITEBYTECODE"]
        if way:
            kind, *more = way.split("+")
            env |= {"PURBA_PROTO_HOLDER": kind} | {f"PURBA_PROTO_{one}": "1" for one in more}
        start = time.monotonic()
        child = subprocess.Popen(
            [purba, "--random-seed", "7", "."], cwd=project, env=env, text=True,
            stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, process_group=0,
        )
        if scenario.startswith(("interrupt", "kill")):
            time.sleep(1.2)
            if scenario.startswith("kill"):
                child.kill()
            elif scenario == "interrupt-import":
                child.send_signal(signal.SIGINT)
            else:
                os.killpg(child.pid, signal.SIGINT)
                if scenario.endswith("second"):
                    time.sleep(0.5)
                    os.killpg(child.pid, signal.SIGINT)
        try:
            out, err = child.communicate(timeout=30)
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGKILL)
            out, err = child.communicate()
            err += "HUNG"
        # What ends by itself has a moment.
        for _ in range(20):
            alive = left(child.pid)
            if not alive:
                break
            time.sleep(0.05)
        for pid, _ in alive:
            try:
                os.kill(pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        took = time.monotonic() - start
        plain = lambda text: re.sub(r"\b(pid |process )\d+", r"\1N", text.replace(str(home), "<home>"))
        plain2 = lambda text: re.sub(r"purba-\w+|tmp\w{8}|venv-\w+-", "<temp>", plain(text))
        return {
            "exit": child.returncode,
            "out": plain2(out),
            "err": plain2(err),
            "log": log.read_text(),
            "left": sorted(name for _, name in alive),
        }, took


names = ONLY or list(SCENARIOS)
with concurrent.futures.ThreadPoolExecutor(JOBS) as pool:
    jobs = {
        (name, way): pool.submit(run, name, PROTO if way else MAIN, way)
        for name in sorted(names, key=lambda name: name not in SLOW)
        for way in ["", *WAYS]
    }
    differ = 0
    for name in names:
        control, took = jobs[name, ""].result()
        if os.environ.get("SHOW") == "2":
            print(control)
        row = [f"{name:22} main exit {control['exit']:4} {took:5.1f} s"]
        shows = []
        for way in WAYS:
            got, took = jobs[name, way].result()
            parts = [part for part in control if control[part] != got[part]]
            differ += bool(parts)
            row.append(f"{way}: {'same' if not parts else 'DIFFERS in ' + ' '.join(parts)} {took:.1f} s")
            for part in parts:
                shows.append(f"    {name} {way} {part}\n      main:  {control[part]!r}\n      {way}: {got[part]!r}")
        print(" | ".join(row), flush=True)
        if os.environ.get("SHOW"):
            print("\n".join(shows), flush=True)
    print(f"{len(names)} scenarios, {differ} pairs differ")
