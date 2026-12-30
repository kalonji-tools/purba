#!/usr/bin/env bash
# screens.sh <folder of screens> <venv of purba>: runs each seed under each pair of forms, in a fresh temporary folder
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); mkdir -p "$1"; to=$(cd "$1" && pwd) purba=$2/bin/purba
one() { # <words of the line> <name of the put-back> <seed>
  local d; d=$(mktemp -d); mkdir "$d/tmp"; cp -r "$here/seeds" "$d/tests"; cd "$d/tests" || exit 1
  TMPDIR=$d/tmp PYTHONPATH=. PATH="$here/bin:$PATH" PURBA_PROTO_LOCKS=stay PURBA_PROTO_LEFT=$1 PURBA_PROTO_BACK=$2 "$purba" "test_$3.py" >"$to/$3.$1.$2.txt" 2>&1
  echo "[exit $?]" >>"$to/$3.$1.$2.txt"; chmod -R u+rwx "$d"; rm -rf "$d"
}
for pair in 'cannot-remove not-put-back' 'the-case-left changed-in-reading' 'way-out reading-not-undone' 'fix-in-the-act cause-and-step'; do
  read -r left back <<<"$pair"
  for seed in vault export report ledger; do one "$left" "$back" "$seed" & done
done
wait
