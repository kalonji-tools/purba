#!/usr/bin/env bash
# Times a case with two later expectations, on the purba of two builds in turn.
# Usage: cost.sh <bin of main> <bin of the build>
set -euo pipefail
work=$(mktemp -d)
for shape in small many large; do
  for run in {1..11}; do
    for build in main build; do
      bin=$1; [[ ${build} == main ]] || bin=$2
      mkdir "${work}/tmp"
      start=$(date +%s%N)
      SHAPE=${shape} TMPDIR="${work}/tmp" "${bin}/purba" test_cost.py >/dev/null
      echo "${shape} ${build} $(((($(date +%s%N) - start)) / 1000000))" >>"${work}/times"
      find "${work}/tmp" -type f -name 'row*' -delete
      rmdir "${work}/tmp"
    done
  done
done
echo "shape build: the median of 11 runs in ms, then the least and the most"
sort -k1,1r -k2,2r -k3,3n "${work}/times" | awk '
  { at = $1 " " $2; if (!(at in many)) order[++count] = at; all[at, ++many[at]] = $3 }
  END { for (i = 1; i <= count; i++) { at = order[i]; print at, all[at, 6], all[at, 1], all[at, 11] } }'
rm -- "${work}/times"; rmdir "${work}"
