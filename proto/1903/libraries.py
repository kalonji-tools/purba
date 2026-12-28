"""PROTOTYPE (#1903), throwaway: which libraries a holder shares, and why it refuses the others.

For each name, two modules import it, and purba says what it shares. Each run is alone in its folder.

usage: python -I libraries.py <purba> <site-packages> <import name>...
"""
import concurrent.futures
import os
import subprocess
import sys
import tempfile
from pathlib import Path

purba, packages, *names = sys.argv[1:]


def run(name, share):
    with tempfile.TemporaryDirectory(prefix="purba-1903-") as home:
        home = Path(home)
        (home / "pyproject.toml").write_text("[tool.purba]\n")
        for number in (1, 2):
            (home / f"test_{number}.py").write_text(
                f"import {name}\n\n\ndef test_a() -> None:\n    got = {name}.__name__\n    assert got == '{name}'\n"
            )
        env = {"PATH": os.environ["PATH"], "HOME": str(home), "PYTHONPATH": packages, "PURBA_PROTO_SHARE": share, "PURBA_PROTO_TOLD": "1"}
        env |= {key: value for key, value in os.environ.items() if key == "PURBA_PROTO_FILTERS"}
        done = subprocess.run([str(Path(purba).absolute()), "."], cwd=home, env=env, capture_output=True, text=True)
        told = [line for line in done.stderr.splitlines() if line.startswith("holder:")]
        return done.returncode, done.stdout.replace(str(home), "<home>"), told


with concurrent.futures.ThreadPoolExecutor(6) as pool:
    jobs = [(name, pool.submit(run, name, "off"), pool.submit(run, name, "lead")) for name in names]
    shared = 0
    for name, off, lead in jobs:
        off, lead = off.result(), lead.result()
        held = any("holds" in line for line in lead[2])
        shared += held
        why = "; ".join(line.split(": ", 2)[-1] for line in lead[2] if "refuses" in line)
        first = off[1].splitlines()[0][:110] if off[0] else ""
        print(f"{name:14} {'shared ' if held else 'refused'} screen {'same' if off[:2] == lead[:2] else 'DIFFERS'}  exit {off[0]}  {why[:90]}  {first}".rstrip())
    print(f"{shared} of {len(names)} shared")
