#!/usr/bin/env bash
# same.sh <python version> [<folder of tests>]: runs each test module of purba's own suite with and without the import in
# purba's own process, in one folder, and says whose output or exit code differs. A module that runs past
# 5 s counts as slow, and is not compared. Addresses, pids, names of temporary files and times are made equal.
here=$(cd "$(dirname "$0")" && pwd); repo=$here/../..; T=/tmp/claude-1799
W=$(mktemp -d $T/same-XXXX); cp -R "$repo/tests" "$W/tests"; cd "$W/tests" || exit 1
export PURBA_RANDOM_SEED=81 XDG_CONFIG_HOME=$W/config W V=$T/venv-proto-$1 PLANT=${PLANT:-}
one() {
  dir=$(dirname "$1"); D=$W/runs/${1//\//-}; mkdir -p "$D"
  for way in off purba; do
    mkdir "$D/home"; cp -R "$W/tests/$dir" "$D/home/run"
    ( cd "$D/home/run" || exit; [[ -e pyproject.toml ]] || printf '[tool.purba]\n' >pyproject.toml
      PURBA_PROTO_AT=$way timeout -k 1 5 "$V/bin/purba" "$(basename "$1")" >"$D/$way" 2>&1 </dev/null; echo "exit $?" >>"$D/$way" )
    [[ $way == purba && $PLANT == "$1" ]] && echo planted >>"$D/$way"
    sed -i -E 's/0x[0-9a-f]+/0xN/g; s/\b(pid|process) [0-9]+/\1 N/g; s/[0-9]{5,}/N/g; s#/tmp/purba[^ :",)]*#TMP#g; s/[0-9]+\.[0-9]+ ?m?s\b/T/g' "$D/$way"
    chmod -R u+rwx "$D/home"; rm -r "$D/home"
  done
  if grep -qE '^exit (124|137)' "$D/off" "$D/purba"; then echo "slow $1"
  elif cmp -s "$D/off" "$D/purba"; then echo "same $1"; else echo "DIFFERS $1"; diff "$D/off" "$D/purba" | head -6 | sed 's/^/    /'; fi
}
export -f one
find "./${2:-}" -name 'test_*.py' | sed -E "s#^(\.?/)+##" | sort | xargs -P 16 -I{} bash -c 'one {}' >"$W/said" 2>/dev/null
echo "CPython $1"; grep -oE '^(same|slow|DIFFERS)' "$W/said" | sort | uniq -c; grep -vE '^same' "$W/said" | sort | uniq | head -80
