#!/usr/bin/env bash
# PROTOTYPE (#1906), throwaway: which libraries' draws each candidate repeats.
# usage: reach.sh <venv with pandas scipy scikit-learn networkx polars duckdb>
set -euo pipefail
venv=$(realpath "${1:?venv}")
cd "$(dirname "$0")"
home=$(mktemp -d)
trap 'rm -r "$home"' EXIT
cp -r reach "$home/project"
export PYTHONPATH=$PWD/libs PURBA_PROTO_FILTERS=import PURBA_PROTO_DEATH=guard PURBA_SEED=7
cd "$home/project"
for mode in seed name feed; do
  for run in one two; do
    LOG=$home/$mode-$run PURBA_PROTO_SEED=$mode "$venv/bin/purba" . >"$home/screen" 2>&1 || cat "$home/screen"
  done
  echo "## $mode"
  awk -F'\t' -v first="$home/$mode-one" '{
      key = sprintf("%-14s%-22s", $1, $2)
      if (FILENAME == first) { if (!(key in drew)) { drew[key] = $4; at[++rows] = key } else replay[key] = ($4 == drew[key]) }
      else if (!(key in again)) again[key] = ($4 == drew[key]) }
    END { for (row = 1; row <= rows; row++) { key = at[row]
      print key "replay " (key in replay ? (replay[key] ? "yes" : "NO ") : "none") "   again " (again[key] ? "yes" : "NO") } }' \
    "$home/$mode-one" "$home/$mode-two"
done
