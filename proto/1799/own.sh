#!/usr/bin/env bash
# own.sh <venv of wheel.sh>: traces each test module of purba's own suite that ends within 4 s,
# 9 at once, and sums which .pyc files of the standard library its cases open after their fork.
here=$(cd "$(dirname "$0")" && pwd); repo=$here/../..; T=/tmp/claude-1799
W=$(mktemp -d $T/own-XXXX); cp -R "$repo/tests" "$W/tests"; cd "$W/tests" || exit 1
export PURBA_RANDOM_SEED=81 XDG_CONFIG_HOME=$W/config here W V=$T/venv-$1
one() {
  dir=$(dirname "$1"); name=${1//\//-}; D=$W/runs/$name; mkdir -p "$D"; cp -R "$W/tests/$dir" "$D/run"; cd "$D/run" || exit
  [[ -e pyproject.toml ]] || printf '[tool.purba]\n' >pyproject.toml
  timeout -k 1 4 strace -f -qq -e trace=openat,clone,clone3,fork,vfork -o "$D/trace" "$V/bin/purba" "$(basename "$1")" >"$D/out" 2>&1 </dev/null
  echo "$? $1" >>"$W/codes"
}
export -f one
find . -name 'test_*.py' | sed 's#^\./##' | sort | xargs -P 9 -I{} bash -c 'one {}' 2>/dev/null
echo "exit codes:"; cut -d' ' -f1 "$W/codes" | sort | uniq -c
PYTHONPATH=$here "$V/bin/python" - "$W" <<'PY' | tee "$here/raw/own-$1-${PURBA_PROTO_AT:-off}.txt"
import collections, glob, sys
from opens import read
files, runs = collections.Counter(), collections.defaultdict(list)
cases = clean = 0
for trace in sorted(glob.glob(sys.argv[1] + "/runs/*/trace")):
    depth, opened, order = read(trace)
    for pid in order:
        if depth[pid] >= 2:
            cases += 1; clean += not opened[pid]
            for one in set(opened[pid]):
                files[one] += 1; runs[one].append(trace.split("/")[-2])
print(f"{cases} processes under a zygote, {clean} open no .pyc")
for one, n in files.most_common():
    if not one.startswith("/"):
        print(f"{n:5} {one:28} e.g. {' '.join(sorted(set(runs[one]))[:3])}")
PY
echo "$W"
