#!/usr/bin/env bash
# Runs each form on each screen of the rating in fresh copies, all at once, and prints what each shows.
# Usage: seedprobe.sh <venv of purba> <venv of pytest and oxitest>
here=$(cd "$(dirname "$0")" && pwd); at=$(mktemp -d); other=$2
export PATH="$1/bin:$2/bin:$PATH" PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 PURBA_PROTO_FIXES=1 \
    PURBA_PROTO_FILTERS=import PURBA_PROTO_DEATH=guard PURBA_PROTO_SEED=feed PURBA_PROTO_GIVEN=asked
run() { echo "\$ $*"; "$other/bin/python" -I "$here/screen.py" 20 "$(command -v "$1")" "${@:2}"; }
ends() {
    local form=$1 kind=$2; shift 2
    cp -r "$here/ends/$kind" "$at/$form"; cd "$at/$form" || exit 1
    case $form in count | passed) export PURBA_PROTO_RERUN=$form ;; esac
    echo "######## $form: one failed, one passed with an error"; run "$@"
    sed -i 's/Start: \.\.\.\./Start: ...../' tests/loguru/test_add_option_format.py
    echo "######## $form: only the passed one with an error"; run "$@"
    printf 'def test_new(:\n    pass\n' >tests/test_new.py
    echo "######## $form: that one, and a file that does not parse"; run "$@"
}
older() {
    local form=$1; cp -r "$here/older" "$at/older-$form"; cd "$at/older-$form" || exit 1
    [ "$form" = silent ] || export PURBA_PROTO_STALE=$form
    echo "######## older command: $form"; run purba test_raffle.py | tee raffle.txt; run purba test_dice.py
    # shellcheck disable=SC2046 # the words of the command that the first screen prints
    run $(sed -n 's/^rerun .*: \(purba .*\)$/\1/p' raffle.txt)
}
jobs=()
start() { local name=$1; shift; ("$@" >"$at/$name.out" 2>&1) & jobs+=("$name"); }
start failures ends failures purba purba; start count ends count purba purba; start passed ends passed purba purba
start pytest ends pytest pytest pytest; start oxitest ends oxitest oxitest oxitest run --serial
for form in silent says newer both; do start "older-$form" older "$form"; done
wait
for name in "${jobs[@]}"; do cat "$at/$name.out"; done
