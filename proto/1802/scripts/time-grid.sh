#!/usr/bin/env bash
# Times the grid of #1802: hyperfine, 1 warmup and 3 runs a cell. Run it alone:
# any other load on the machine skews it. About an hour.
#   main   the release wheel of main, one purba process for the folder.
#   split  the same wheel, one purba process for each module, N at a time.
#   proto  the prototype wheel, one zygote runs N cases of its module at once.
set -euo pipefail
root=/tmp/claude-p-1802
MAIN=$root/venv-main/bin/purba
PROTO=$root/venv-proto/bin/purba
grid=$root/grid
out=$root/raw/grid
mkdir -p "$out"
"$root/scripts/gen-grid.sh" "$grid"
{
  echo "date: $(date -u +%FT%TZ)"
  echo "nproc: $(nproc)"
  lscpu | grep -E 'Model name|Core\(s\) per socket|Thread\(s\) per core'
  echo "kernel: $(uname -r)"
  echo "power: mains online=$(cat /sys/class/power_supply/AC/online), battery $(cat /sys/class/power_supply/BAT0/status) $(cat /sys/class/power_supply/BAT0/capacity)%, profile $(powerprofilesctl get)"
  echo "python: $("$root/venv-main/bin/python" -c 'import sys; print(sys.version)')"
  echo "main wheel: $(sha256sum "$root"/wheels-main/*.whl | cut -c1-16), maturin build --release of c1792f58"
  echo "proto wheel: $(sha256sum "$root"/wheels/*.whl | cut -c1-16), maturin build --release of $(cat "$root/wheels/commit")"
} > "$out/machine.txt"

cell() { # name dir command...
  local name=$1 dir=$2; shift 2
  echo "$name $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out/load.txt"
  (cd "$dir" && hyperfine -N --warmup 1 --runs 3 --export-json "$out/$name.json" "$@") > "$out/$name.txt"
}

for d in "$grid"/*; do
  f=$(basename "$d")
  m=${f##*-m}
  cell "main-$f" "$d" "$MAIN"
  for n in 1 2 4 8 16; do
    cell "proto-$f-n$n" "$d" "env PURBA_PROTO_CASES=$n $PROTO"
    if ((m > 1 && n <= m)); then
      cell "split-$f-n$n" "$d" "env PURBA=$MAIN bash $root/scripts/split.sh $n"
    fi
  done
done
echo "end $(date -u +%FT%TZ) $(cut -d' ' -f1-3 /proc/loadavg)" >> "$out/load.txt"
echo "power at the end: mains online=$(cat /sys/class/power_supply/AC/online), battery $(cat /sys/class/power_supply/BAT0/status) $(cat /sys/class/power_supply/BAT0/capacity)%" >> "$out/machine.txt"
