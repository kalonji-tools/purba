"""Tables of the grid of #1802 from the hyperfine JSON in the folder given.

One table for each probe: a row for each folder (body, imports, modules), the
median wall time of each worker count, and its saving against one purba process
of main on the same folder. A cell with a re-check in the sibling folder
`recheck` gets a dagger, and the list under the tables gives both medians.
Then the median CPU of each cell: the CPU of purba and of each process under it.
Run it with -I.
"""

import json
import sys
from pathlib import Path

raw = Path(sys.argv[1])
recheck = raw.parent / "recheck"
WORKERS = (1, 2, 4, 8, 16)


def summary(folder: Path, name: str, key: str) -> dict | None:
    """The summary of `key` for a cell, in the layout of hyperfine 2.0."""
    path = folder / f"{name}.json"
    if not path.exists():
        return None
    return json.loads(path.read_text())["results"][0]["summary"][key]


def median(name: str, key: str = "time_wall_clock") -> float | None:
    got = summary(raw, name, key)
    return None if got is None else got["median"]


def mark(name: str) -> str:
    return " †" if (recheck / f"{name}.json").exists() else ""


folders = [
    f"{body}-{imports}-m{m}"
    for body in ("trivial", "cpu", "sleep")
    for imports in ("main", "held")
    for m in (1, 4, 16)
]
titles = {"proto": "cases side by side, the prototype", "split": "modules side by side, the split by the shell"}

for probe in ("proto", "split"):
    print(f"\n#### {titles[probe]}: median wall time in s, and the saving against `main`\n")
    print("| folder | `main` | " + " | ".join(f"N={n}" for n in WORKERS) + " |")
    print("|---|---:|" + "---:|" * len(WORKERS))
    for folder in folders:
        base = median(f"main-{folder}")
        cells = []
        for n in WORKERS:
            name = f"{probe}-{folder}-n{n}"
            got = median(name)
            if got is None or base is None:
                cells.append("")
            else:
                cells.append(f"{got:.2f}, {1 - got / base:.0%}{mark(name)}")
        if all(cell == "" for cell in cells):
            continue
        print(f"| {folder} | {base:.2f}{mark(f'main-{folder}')} | " + " | ".join(cells) + " |")

print("\n#### † the re-checks: median wall time of 3 runs, timed and re-checked\n")
for path in sorted(recheck.glob("*.json")):
    timed = median(path.stem)
    again = summary(recheck, path.stem, "time_wall_clock")
    print(f"- {path.stem}: {timed:.2f} s timed, {again['median']:.2f} s re-checked "
          f"({again['min']:.2f} to {again['max']:.2f})")

print("\n#### CPU of each cell: median, in s\n")
print("| folder | `main` | " + " | ".join(f"cases N={n}" for n in WORKERS) + " | modules N=16 |")
print("|---|---:|" + "---:|" * (len(WORKERS) + 1))
for folder in folders:
    cpu = [median(f"proto-{folder}-n{n}", "time_cpu") for n in WORKERS]
    split = median(f"split-{folder}-n16", "time_cpu")
    shown = "" if split is None else f"{split:.1f}"
    print(f"| {folder} | {median(f'main-{folder}', 'time_cpu'):.1f} | "
          + " | ".join(f"{c:.1f}" for c in cpu) + f" | {shown} |")
