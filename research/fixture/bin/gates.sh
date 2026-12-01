#!/usr/bin/env bash
# Run the gates of a build trial on the newest branch that it pushed to its origin, in its sandbox, from a fresh clone.
set -euo pipefail
F=/home/snregales/.local/share/purba-1378-fixture
T=$1
br=$(git -C "$T/origin.git" for-each-ref --sort=-committerdate --format='%(refname:short)' refs/heads | head -1)
[[ -d $T/tmp/gate ]] || git clone -q --branch "$br" "$T/origin.git" "$T/tmp/gate"
"$F/bin/sandbox.sh" "$T" /tmp/gate bash -c 'git remote set-url origin /tmp/origin.git; mise trust -q . 2>/dev/null; for t in check lint test; do if mise run "$t" >"/tmp/gate-$t.log" 2>&1; then r=0; else r=$?; fi; echo "$t=$r"; done' >"$T/gates.txt"
echo "${T##*/} $br $(git -C "$T/tmp/gate" rev-parse --short HEAD) $(tr '\n' ' ' <"$T/gates.txt")"
