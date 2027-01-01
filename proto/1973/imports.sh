#!/usr/bin/env bash
# imports.sh <name of a wheel.sh venv>: how many .pyc files the zygote and each test's process open. Writes raw/imports.txt
here=$(cd "$(dirname "$0")" && pwd)
W=$(mktemp -d /tmp/claude-1973/imports-XXXX) && mkdir "$W/run" && cd "$W/run" || exit 1
printf '[tool.purba]\n' >pyproject.toml
for i in 1 2 3 4 5 6; do printf 'def test_%s():\n    got = %s\n    assert got == %s\n\n\n' $i $i $i; done >test_six.py
for n in 1 3; do
  strace -f -qq -e trace=openat -o ../trace "/tmp/claude-1973/venv-$1-3.14/bin/purba" --random-seed 81 --cases-at-once $n >/dev/null
  echo "== 6 tests, $n at once: .pyc files that each process opens, in the order of their start"
  awk '{if (!($1 in n)) {n[$1] = 0; order[++k] = $1}} /\.pyc"/ && !/ENOENT/ {n[$1]++} END {for (i = 1; i <= k; i++) printf "%s ", n[order[i]]; print ""}' ../trace
done >"$here/raw/imports.txt"
