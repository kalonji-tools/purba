#!/usr/bin/env bash
# Counts the cause that purba names at k = 3, when each pair of its extra runs goes the same way round (turn),
# and when each second pair goes the other way round (swap). The two take turns, so that they meet the same load.
# Usage: PURBA=<command> order.sh <visit|receipt|parcel|tickets|counter> <times>
here=$(cd "$(dirname "$0")" && pwd) name=$1; d=$(mktemp -d); cp -r "$here/../seeds" "$d/s"
cp "$here"/{visit,receipt}.py "$d/s/shop/"; cp "$here"/test_{visit,receipt}.py "$d/s/"; cd "$d/s" || exit 1
export PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 PURBA_PROTO_TELL=again
for _ in $(seq "$2"); do
    for order in turn swap; do
        T=$(mktemp -d "$d/tXXXX"); [ $order = swap ] && export PURBA_PROTO_SWAP=1 || unset PURBA_PROTO_SWAP
        case $(TMPDIR=$T "$PURBA" "test_$name.py" 2>&1) in
            *'[runs-differ]'*) cause=the-run ;; *'[readings-differ]'*) cause=the-expectation ;; *' passed'* | *' failed'*) cause=no-difference ;; *) cause=other ;;
        esac
        echo "$name $order $cause"
    done
done
rm -rf "$d"
