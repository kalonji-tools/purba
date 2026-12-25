#!/usr/bin/env bash
# Times purba's cost of a case, on a release wheel of main c1792f58 under
# CPython 3.13.13 (GIL). Run it alone: any other load on the machine skews it.
# About 5 minutes.
set -euo pipefail
root=/tmp/claude-t2-1778
P=$root/venvs-purba/bin/purba
PY=$root/venvs-purba/bin/python
mods=$root/purba-cost/mods
out=$root/raw/purba
mkdir -p "$out"
"$root/scripts/gen-modules.sh" "$mods"
cd "$mods"

{
  echo "date: $(date -u +%FT%TZ)"
  echo "nproc: $(nproc)"
  lscpu | grep -E 'Model name|Core\(s\) per socket|Thread\(s\) per core'
  echo "kernel: $(uname -r)"
  echo "python: $($PY -c 'import sys; print(sys.version)')"
  echo "purba wheel: $(ls $root/purba-build/wheels) from $(git -C $root/purba-build/purba rev-parse HEAD), maturin build --release"
} > "$out/machine.txt"

# 1. Wall time of each module: 1 warmup, 5 runs.
for m in trivial_10 trivial_100 trivial_1000 warm_10 warm_100 warm_1000 \
  three_10 three_100 thread_10 thread_100 replay_10 replay_100; do
  hyperfine -N --warmup 1 --runs 5 -i --export-json "$out/wall-$m.json" "$P test_$m.py" > "$out/wall-$m.txt"
  "$P" "test_$m.py" | tail -1 > "$out/wall-$m.log" || true
done

# 2. CPU of purba's own process against all it forked: 3 runs each.
for m in trivial_100 trivial_1000 warm_100 warm_1000; do
  "$PY" -I "$root/scripts/cpu-split.py" 3 "$P" "test_$m.py" > "$out/cpu-$m.txt"
done

# 3. The fork itself: the duration of each clone, with only clone traced.
for m in trivial_1000 warm_1000; do
  strace -f --seccomp-bpf -T -e trace=clone,clone3 -o "$out/strace-clone-$m.txt" "$P" "test_$m.py" > /dev/null
done

# 4. What each test's process imports after its fork: each .pyc it opens.
for m in trivial_10 warm_10; do
  strace -f -e trace=openat -o "$out/strace-openat-$m.txt" "$P" "test_$m.py" > /dev/null
done

# 5. A temporary directory of its own for each case, empty: make and remove.
"$PY" -I -m timeit -s 'import os, tempfile' 'os.rmdir(tempfile.mkdtemp())' > "$out/tmpdir.txt"
