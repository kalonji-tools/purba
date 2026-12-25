#!/usr/bin/env bash
# The re-checks of 7 cells that ran slower than their siblings in the timed
# grid, with more CPU for the same work. These commands ran by hand from a
# shell, in this order, after the grid ended at 12:19:54Z, on mains with the
# battery full. Each re-check is 1 warmup and 3 runs, as in the grid.
set -euo pipefail
root=/tmp/claude-p-1802
out=$root/raw/recheck
mkdir -p "$out"
MAIN=../../venv-main/bin/purba
PROTO=../../venv-proto/bin/purba
SPLIT="env PURBA=$root/venv-main/bin/purba bash $root/scripts/split.sh"
cell() { # dir name command
  (cd "$root/grid/$1" && hyperfine -N --warmup 1 --runs 3 --export-json "$out/$2.json" "$3" > /dev/null 2>&1)
}
cell sleep-main-m4 main-sleep-main-m4 "$MAIN"
cell trivial-held-m16 main-trivial-held-m16 "$MAIN"
cell trivial-held-m16 proto-trivial-held-m16-n2 "env PURBA_PROTO_CASES=2 $PROTO"
cell trivial-held-m16 split-trivial-held-m16-n2 "$SPLIT 2"
cell sleep-held-m16 split-sleep-held-m16-n2 "$SPLIT 2"
cell cpu-main-m4 proto-cpu-main-m4-n16 "env PURBA_PROTO_CASES=16 $PROTO"
cell sleep-held-m1 proto-sleep-held-m1-n2 "env PURBA_PROTO_CASES=2 $PROTO"
