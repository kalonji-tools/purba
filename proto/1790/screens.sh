#!/usr/bin/env bash
# screens.sh <folder of screens> <venv of purba>: runs each seed under each pair of forms, in a fresh copy
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); mkdir -p "$1"; to=$(cd "$1" && pwd) purba=$2/bin/purba
one() { # <form of the changed line> <form of the raised line> <seed>
  local d; d=$(mktemp -d); cp -r "$here/seeds" "$d/tests"; cd "$d/tests" || exit 1
  PYTHONPATH=. PURBA_PROTO_CHANGED=$1 PURBA_PROTO_RAISED=$2 "$purba" "test_$3.py" >"$to/$3.$1.$2.txt" 2>&1
  echo "[exit $?]" >>"$to/$3.$1.$2.txt"; rm -rf "$d"
}
for form in names-the-reading names-the-moment states-the-rule; do
  for seed in orders site feed ledger till; do one "$form" "$form" "$seed" & done
done
wait
