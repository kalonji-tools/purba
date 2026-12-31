#!/usr/bin/env bash
# screens.sh <folder of screens> <venv of purba> <venv of pytest and oxitest>: runs each test file under each form, in a fresh copy
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); mkdir -p "$1"; to=$(cd "$1" && pwd) purba=$2/bin/purba other=$3/bin
one() { # <form> <test file>
    local d kind=purba run; d=$(mktemp -d); mkdir "$d/tmp"; cp -r "$here/seeds" "$d/shop"
    case $1 in pytest) kind=pytest run=("$other/pytest" -p no:randomly) ;; oxitest) kind=oxitest run=("$other/oxitest" run --serial) ;; *) run=("$purba") ;; esac
    cp "$here/config/$kind/pyproject.toml" "$d/shop/"; cd "$d/shop" || exit 1
    TMPDIR=$d/tmp PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 PURBA_PROTO_WORDS=$1 "$other/python" -I "$here/screen.py" 20 "${run[@]}" "test_$2.py" >"$to/$2.$1.txt" 2>&1
    rm -rf "$d"
}
for form in names-the-line names-the-raiser names-raiser-or-step pytest oxitest; do
    for file in post reader album journal report; do one "$form" "$file" & done
done
wait
