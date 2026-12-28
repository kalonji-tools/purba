#!/usr/bin/env bash
# Counts what the line of full-fix says where a fork, and no replay, read the expectation alone: proto/1915/scenarios/test_uuid_reading.py
# Usage: PURBA=<command> fork.sh <times>
here=$(cd "$(dirname "$0")" && pwd); d=$(mktemp -d); cp "$here/../../1915/scenarios/test_uuid_reading.py" "$d/"; printf '[tool.purba]\n' >"$d/pyproject.toml"; cd "$d" || exit 1
export PURBA_PROTO_TELL=again PURBA_PROTO_SWAP=1 PURBA_PROTO_WORDS=full
for _ in $(seq "$1"); do
    out=$("$PURBA" test_uuid_reading.py 2>&1)
    line=$(grep -o -E '\[(not-repeatable|readings-differ)\].*' <<<"$out"); echo "${line:-no difference}"
done
rm -rf "$d"
