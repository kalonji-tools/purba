#!/usr/bin/env bash
# Per project: median wall time of each configuration and its saving against plain pytest.
# Reads <dir>/<project>-<config>.json written by time-suites.sh (default dir: /tmp/claude-t2-1778/raw).
set -euo pipefail
exec /tmp/claude-t2-1778/venvs/click/bin/python -I - "${1:-/tmp/claude-t2-1778/raw}" <<'EOF'
import json
import statistics
import sys
from pathlib import Path

raw = Path(sys.argv[1])
configs = ["plain", "n1", "n2", "n4", "n16", "n22"]
files = {f.stem: f for f in raw.glob("*-*.json")}
projects = sorted({stem.rsplit("-", 1)[0] for stem in files})
if not projects:
    sys.exit(f"no <project>-<config>.json files in {raw}")


def median(stem):
    if stem not in files:
        return None, None
    # hyperfine 2.0 export, schema_version 2: one result, one entry per timed run (warmup excluded)
    (result,) = json.loads(files[stem].read_text())["results"]
    runs = result["measurements"]
    failed = sum(1 for run in runs if run["exit_code"] != 0)
    return statistics.median(run["time_wall_clock"]["value"] for run in runs), failed


for project in projects:
    plain, _ = median(f"{project}-plain")
    print(f"\n{project}")
    print(f"  {'config':<7}{'median s':>10}{'saving':>10}{'speed-up':>10}{'runs failed':>13}")
    for config in configs:
        wall, failed = median(f"{project}-{config}")
        if wall is None:
            print(f"  {config:<7}{'missing':>10}")
            continue
        if plain is None:
            saving = speedup = "n/a"
        else:
            saving = f"{(plain - wall) / plain * 100:.1f}%"
            speedup = f"{plain / wall:.2f}x"
        print(f"  {config:<7}{wall:>10.3f}{saving:>10}{speedup:>10}{failed:>13}")
EOF
