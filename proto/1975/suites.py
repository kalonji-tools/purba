"""PROTOTYPE (#1975), throwaway: what holders save on real projects, in their own layout.

Copies a project, and writes each test module again with the absolute imports of its top level
that work here, in their order, a statement where the project has one between two imports, and
one trivial test. purba refuses a module that imports pytest, so those lines go. Each
`__init__.py` and each other file stays. Then it times each way in turns.

usage: python -I suites.py <purba of main> <purba of the prototype> <packages> <project> <runs>
WAYS picks the ways, such as `folder+FREEZE`. MEMORY=1 reads the peak Pss of the process tree in place of the time.
"""
import ast
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
import zlib
from pathlib import Path

main, proto, packages, project, runs = sys.argv[1:]
project, runs = Path(project), int(runs)
WAYS = os.environ.get("WAYS", "main off record folder mark").split()
FRAMEWORKS = {"pytest", "_pytest"}


def lines(path):
    for index, node in enumerate(ast.parse(path.read_text()).body):
        if isinstance(node, ast.Import):
            for alias in node.names:
                if alias.name.split(".")[0] not in FRAMEWORKS:
                    yield f"import {alias.name}"
        elif isinstance(node, ast.ImportFrom):
            if node.level == 0 and node.module.split(".")[0] not in FRAMEWORKS | {"__future__"}:
                yield f"import {node.module}"
        elif not (index == 0 and isinstance(node, ast.Expr) and isinstance(node.value, ast.Constant)):
            yield None


def tree(top):
    kids, todo, seen = {}, [top], []
    for entry in os.listdir("/proc"):
        if entry.isdigit():
            try:
                stat = open(f"/proc/{entry}/stat").read().rsplit(")", 1)[1].split()
            except OSError:
                continue
            if stat[0] != "Z":
                kids.setdefault(int(stat[1]), []).append(int(entry))
    while todo:
        seen.append(todo.pop())
        todo += kids.get(seen[-1], [])
    return seen


def pss(pid):
    try:
        for line in open(f"/proc/{pid}/smaps_rollup"):
            if line.startswith("Pss:"):
                return int(line.split()[1])
    except OSError:
        pass
    return 0


with tempfile.TemporaryDirectory(prefix="purba-1975-") as home:
    home = Path(home) / "project"
    shutil.copytree(project, home, symlinks=True, ignore=shutil.ignore_patterns(".git", "docs", "doc", "*.toml", "*.cfg", "*.ini"))
    src = "pythonpath = ['src']\n" if (home / "src").is_dir() else ""
    (home / "pyproject.toml").write_text(f"[tool.purba]\n{src}")
    # purba refuses a project that hides an installed module, so the project itself is not installed.
    beside = home.parent / "packages"
    beside.mkdir()
    for entry in Path(packages).iterdir():
        if not any((folder / entry.name).exists() for folder in (home, home / "src")):
            (beside / entry.name).symlink_to(entry)
    files = sorted({p for g in ("test_*.py", "*_test.py") for p in home.rglob(g)})
    wanted = {p: list(lines(p)) for p in files}
    names = sorted({line for all_ in wanted.values() for line in all_ if line})
    env = {"PATH": os.environ["PATH"], "HOME": str(home.parent), "TMPDIR": str(home.parent), "PYTHONPATH": str(beside)}
    check = "import sys, warnings\nsys.path[:0] = ['src', '.', *{str(p) for p in sys.argv[1:]}]\nfor line in sys.stdin.read().splitlines():\n    try:\n        exec(line)\n    except BaseException:\n        print(line)"
    bases = [str(p) for p in {p.parent for p in files} if not (p / "__init__.py").exists()]
    broken = subprocess.run([str(Path(main).with_name("python")), "-c", check, *bases], input="\n".join(names), capture_output=True, text=True, cwd=home, env=env).stdout
    broken = set(broken.splitlines())
    for path in files:
        body, other = [], False
        for line in wanted[path]:
            if line is None:
                other = True
            elif line not in broken:
                body += ["OTHER = 1"] * other + [line]
                other = False
        body.append("\n\ndef test_a() -> None:\n    got = 1\n    assert got == 1")
        path.write_text("\n".join(body) + "\n")
    took, screens = {way: [] for way in WAYS}, {}

    def start(way, **extra):
        kind, *more = way.split("+")
        mine = env | extra | ({} if way == "main" else {"PURBA_PROTO_HOLDER": kind}) | {f"PURBA_PROTO_{one}": "1" for one in more}
        return subprocess.Popen([main if way == "main" else proto, "--random-seed", "7", "."], cwd=home, env=mine, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)

    # Each round runs every way once, so that other work on the machine slows them alike.
    for _ in range(runs):
        for way in WAYS:
            begin = time.perf_counter()
            run = start(way)
            if os.environ.get("MEMORY"):
                peak = 0
                while run.poll() is None:
                    peak = max(peak, sum(map(pss, tree(run.pid))))
                    time.sleep(0.03)
                took[way].append(peak / 1024)
            out, err = run.communicate(timeout=300)
            if run.returncode == 3:
                sys.exit(err[:600])
            if not os.environ.get("MEMORY"):
                took[way].append(time.perf_counter() - begin)
            screens[way] = (run.returncode, out)
    unit = "MB" if os.environ.get("MEMORY") else "s"
    print(f"{project.name}: {len(files)} modules, {len(broken)} names left out")
    for way in WAYS:
        told = [] if way == "main" else start(way, PURBA_PROTO_TOLD="1").communicate()[1].splitlines()
        # One number for the exit code and the text, so that runs of this script compare too.
        same = f"screen {zlib.crc32(repr(screens[way]).encode()):08x}"
        row = f"  {way:7} {statistics.median(took[way]):7.2f} {unit} ({min(took[way]):.2f} to {max(took[way]):.2f})  {same}, exit {screens[way][0]}"
        row += f"  holders {sum('holds' in line for line in told)}"
        print(row)
        for line in {line for line in told if "refuses" in line}:
            print("     ", line[:170])
    if screens[WAYS[0]][0]:
        print("     ", "\n      ".join(line[:150] for line in screens[WAYS[0]][1].splitlines() if "project error:" in line)[:1000])
    print("  last line:", next(line for line in screens[WAYS[0]][1].splitlines() if ' cases: ' in line))
