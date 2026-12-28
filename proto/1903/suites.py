"""PROTOTYPE (#1903), throwaway: what each candidate saves on the import lines of real suites.

Writes one module for each test module of a suite. It holds the absolute imports at the top
level of that module that work here, in their order, with a statement where the suite has one
between two imports, and one trivial test. purba refuses a module that imports pytest, so
those lines go. Then it times purba on them under each candidate.

usage: suites.py <purba> <suite> <root> <runs> <glob>...
PYTHONPATH reaches the libraries of the suite. SHARES picks the candidates.
"""
import ast
import os
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

purba, suite, root, runs, *globs = sys.argv[1:]
root, runs = Path(root), int(runs)
files = sorted({p for g in globs for p in root.glob(g)})
SHARES = os.environ.get("SHARES", "off own first lead always all").split()
FRAMEWORKS = {"pytest", "_pytest", "__future__"}


def lines(path):
    """The import lines of `path`, with `None` where another statement stands."""
    text = path.read_text()
    for index, node in enumerate(ast.parse(text).body):
        if isinstance(node, ast.Import):
            for alias in node.names:
                if alias.name.split(".")[0] not in FRAMEWORKS:
                    yield f"import {alias.name}"
        elif isinstance(node, ast.ImportFrom):
            if node.level == 0 and node.module.split(".")[0] not in FRAMEWORKS:
                yield f"import {node.module}"
        elif not (index == 0 and isinstance(node, ast.Expr) and isinstance(node.value, ast.Constant)):
            yield None


wanted = {p: list(lines(p)) for p in files}
names = sorted({line for all_ in wanted.values() for line in all_ if line})
check = subprocess.run(
    [sys.executable, "-c", "import sys\nfor line in sys.stdin.read().splitlines():\n    try:\n        exec(line)\n    except BaseException:\n        print(line)"],
    input="\n".join(names), capture_output=True, text=True,
)
broken = set(check.stdout.splitlines())

with tempfile.TemporaryDirectory(prefix="purba-1903-") as home:
    home = Path(home)
    (home / "pyproject.toml").write_text("[tool.purba]\n")
    kept = 0
    for number, path in enumerate(files):
        body, other = [], False
        for line in wanted[path]:
            if line is None:
                other = True
            elif line not in broken:
                if other:
                    body.append("OTHER = 1")
                    other = False
                body.append(line)
                kept += 1
        body.append("\n\ndef test_a() -> None:\n    got = 1\n    assert got == 1")
        (home / f"test_{number:03}.py").write_text("\n".join(body) + "\n")
    # Each round runs every way once, so that other work on the machine slows them alike.
    took, screens = {share: [] for share in SHARES}, set()
    for _ in range(runs):
        for share in SHARES:
            env = {**os.environ, "PURBA_PROTO_SHARE": "lead" if share == "always" else share}
            if share == "always":
                env["PURBA_PROTO_ALWAYS"] = "1"
            start = time.perf_counter()
            done = subprocess.run([purba, "."], cwd=home, capture_output=True, text=True, env=env)
            took[share].append(time.perf_counter() - start)
            screens.add((done.returncode, done.stdout))
    row = [statistics.median(took[share]) for share in SHARES]
    told = subprocess.run(
        [purba, "."], cwd=home, capture_output=True, text=True,
        env={**os.environ, "PURBA_PROTO_SHARE": "lead", "PURBA_PROTO_TOLD": "1"},
    ).stderr
    print(
        f"{suite:9} {len(files):4} modules, {kept} imports, {len(broken)} names left out | "
        + "  ".join(f"{share} {s:6.2f} s" for share, s in zip(SHARES, row))
        + f" | same screen: {len(screens) == 1}, exit {done.returncode}, last line: {done.stdout.splitlines()[-1]}"
        + f" | lead: {told.count('holds')} holders, {told.count('refuses')} refused"
    )
    for line in told.splitlines():
        if "refuses" in line:
            print("   ", line[:160])
