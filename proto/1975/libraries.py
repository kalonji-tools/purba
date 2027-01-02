"""PROTOTYPE (#1975), throwaway: which libraries a holder keeps, and why it refuses the others.

For each name, two modules import it. The screen of main is beside the one of the prototype.

usage: python -I libraries.py <purba of main> <purba of the prototype> <packages> <import name>...
"""
import concurrent.futures
import os
import subprocess
import sys
import tempfile
from pathlib import Path

main, proto, packages, *names = sys.argv[1:]


def run(name, purba, **extra):
    with tempfile.TemporaryDirectory(prefix="purba-1975-") as home:
        home = Path(home)
        (home / "pyproject.toml").write_text("[tool.purba]\n")
        for number in (1, 2):
            (home / f"test_{number}.py").write_text(
                f"import {name}\n\n\ndef test_a() -> None:\n    got = {name}.__name__\n    assert got == '{name}'\n"
            )
        env = {"PATH": os.environ["PATH"], "HOME": str(home), "PYTHONPATH": packages, **extra}
        done = subprocess.run([purba, "."], cwd=home, env=env, capture_output=True, text=True)
        told = [line for line in done.stderr.splitlines() if line.startswith("holder:")]
        return done.returncode, done.stdout.replace(str(home), "<home>"), told


with concurrent.futures.ThreadPoolExecutor(6) as pool:
    jobs = [(name, pool.submit(run, name, main), pool.submit(run, name, proto, PURBA_PROTO_TOLD="1")) for name in names]
    kept = 0
    for name, control, held in jobs:
        control, held = control.result(), held.result()
        holds = any("holds" in line for line in held[2])
        kept += holds
        why = "; ".join(line.split(": ", 2)[-1] for line in held[2] if "refuses" in line)
        first = control[1].splitlines()[0][:150] if control[0] else ""
        print(f"{name:20} {'kept   ' if holds else 'refused'} screen {'same' if control[:2] == held[:2] else 'DIFFERS'}  exit {control[0]}  {why[:150]}  {first}".rstrip())
    print(f"{kept} of {len(names)} kept")
