"""PROTOTYPE (#1906), throwaway: does each draw repeat, under each candidate?

Runs the modules of `project/` five times under each candidate: twice with the seed 7, once
with the seed 8, once with the seed 7 for one case alone, and once with no seed given. It
says for each generator whether a replay or a reader draws what its case drew, whether a
second run and a run of one case alone draw the same, and whether another seed, another case
and another module draw something else.

usage: python -I probe.py <purba> [<folder for the raw output>]
"""
import concurrent.futures
import os
import re
import shutil
import subprocess
import sys
import tempfile
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).parent
PURBA = str(Path(sys.argv[1]).absolute())
RAW = Path(sys.argv[2]) if len(sys.argv) > 2 else None
WAYS = {
    f"{mode} N={cases}{' holder' if holder else ''}": {
        "PURBA_PROTO_SEED": mode,
        "PURBA_PROTO_CASES": str(cases),
        **({"PURBA_PROTO_SHARE": "lead", "PURBA_PROTO_ALWAYS": "1"} if holder else {}),
    }
    for mode in ("seed", "name", "feed")
    for cases in (1, 4)
    for holder in (False, True)
}
RUNS = {"one": ("7", "."), "again": ("7", "."), "other": ("8", "."), "alone": ("7", "test_draws.py::test_draws::second"), "free": (None, ".")}


def run(way, name):
    seed, query = RUNS[name]
    with tempfile.TemporaryDirectory(prefix="purba-1906-") as home:
        home = Path(home)
        shutil.copytree(HERE / "project", home / "project", ignore=shutil.ignore_patterns(".purba", ".hypothesis", "__pycache__"))
        (home / "tmp").mkdir()
        env = {
            "PATH": os.environ["PATH"], "HOME": str(home), "TMPDIR": str(home / "tmp"),
            "PYTHONPATH": str((HERE / "libs").absolute()), "PYTHONDONTWRITEBYTECODE": "1",
            "LOG": str(home / "log"), "PURBA_PROTO_DREW": str(home / "drew"),
            "PURBA_PROTO_FILTERS": "import", "PURBA_PROTO_ASYNC": "1", "PURBA_PROTO_DEATH": "guard",
            **WAYS[way], **({"PURBA_SEED": seed} if seed else {}),
            **{key: value for key, value in os.environ.items() if key == "PURBA_PROTO_GIVEN"},
        }
        out = subprocess.run([PURBA, query], cwd=home / "project", env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=60)
        log = (home / "log").read_text() if (home / "log").exists() else ""
        drew = (home / "drew").read_text() if (home / "drew").exists() else ""
        screen = f"$ exit {out.returncode}\n{out.stdout}{out.stderr}".replace(str(home), "<home>")
    drawn = defaultdict(list)
    for line in log.splitlines():
        label, what, _, value = line.split("\t")
        drawn[label, what].append(value)
    return screen, drawn, drew, log


def verdict(held):
    return "yes" if held else "NO"


def main():
    jobs = [(way, name) for way in WAYS for name in RUNS]
    with concurrent.futures.ThreadPoolExecutor(6) as pool:
        results = dict(zip(jobs, pool.map(lambda job: run(*job), jobs)))
    keys = list(dict.fromkeys(key for way in WAYS for key in results[way, "one"][1]))
    shown = {}
    for way in WAYS:
        one, again, other, alone = (results[way, name][1] for name in ("one", "again", "other", "alone"))
        print(f"\n## {way}\n")
        rows = {}
        for key in keys:
            label, what = key
            values = one.get(key, [])
            if label.startswith("test_other"):
                continue
            rows[label, what] = [
                verdict(len(set(values)) == 1) if len(values) > 1 else f"({len(values)})",
                verdict(set(values[:1]) == set(again.get(key, [])[:1])),
                verdict(alone[key][:1] == values[:1]) if key in alone else "",
                "other" if values[:1] != other.get(key, [])[:1] else "SAME",
            ]
        mode = way.split()[0]
        first = shown.setdefault(mode, rows)
        if first is not rows:
            moved = [key for key in rows if rows[key] != first.get(key)]
            print(f"as {mode} N=1, but:" if moved else f"each row as {mode} N=1")
            rows = {key: rows[key] for key in moved}
        if rows:
            print(f"{'who draws':34}{'what':30}{'replay':8}{'again':8}{'alone':8}{'other seed':12}")
        for (label, what), row in rows.items():
            print(f"{label:34}{what:30}{row[0]:8}{row[1]:8}{row[2]:8}{row[3]:12}".rstrip())
        labels = sorted({label for label, _ in keys if label.endswith((" first", " second"))})
        for apart, pairs in {
            "two cases draw the same from": [(labels[0], labels[1])],
            "two modules draw the same from": [(labels[0], labels[2])] if len(labels) > 2 else [],
        }.items():
            for left, right in pairs:
                same = [what for label, what in keys if label == left and one[left, what][:1] == one[right, what][:1]]
                print(f"{apart}: {', '.join(same) or 'nothing'}")
        screens = {name: results[way, name][0] for name in RUNS}
        faults = [line for line in screens["one"].splitlines() if not line.endswith(" passed") and "::" in line]
        print("not passed:", *(faults or ["none"]), sep="\n  ")
        if RAW:
            RAW.mkdir(parents=True, exist_ok=True)
            stem = re.sub(r"[^a-z0-9]+", "-", way.lower())
            (RAW / f"{stem}.txt").write_text(
                "\n".join(f"=== {name}\n{results[way, name][0]}\n--- drew\n{results[way, name][2]}\n--- draws\n{results[way, name][3]}" for name in RUNS)
            )


main()
