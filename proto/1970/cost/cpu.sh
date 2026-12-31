#!/usr/bin/env bash
# cpu.sh <purba> <file> [runs]: the least CPU time (user + sys) of the runs of tests/<file>.py, in ms
cd "$(dirname "$0")" || exit; best=999999; TIMEFORMAT='%U %S'
for _ in $(seq "${3:-3}"); do r=$( { time timeout 30 "$1" tests/$2.py >/dev/null 2>&1; } 2>&1 | tr , .); t=$(awk '{printf "%d", ($1+$2)*1000}' <<<"$r"); ((t<best)) && best=$t; done
echo "$2: least of ${3:-3}: $best ms of CPU"
