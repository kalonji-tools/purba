#!/usr/bin/env bash
# Usage: run.sh <purba> <runs> <module>: runs <module>.py <runs> times at N=1 and at N=4, five runs at once.
# The limit is 1 s, and the kill comes 1 s after the ask. The output of each run goes to `out-<N>-<run>`.
set -u
here=$(cd "$(dirname "$0")" && pwd)
one() {
  folder=$(mktemp -d "$here/run-XXXXXX")
  cp "$here"/src/*.py "$folder" && printf '[tool.purba]\n' >"$folder/pyproject.toml"
  cd "$folder" || exit 1
  text=$(PURBA_PROTO_CASES=$4 PURBA_PROTO_LIMIT_MS=1000 PURBA_PROTO_GRACE_MS=1000 PURBA_PROTO_ASYNC=1 \
    PYTHONPATH=$folder PYTHONDONTWRITEBYTECODE=1 timeout 60 "$2" "$3.py" 2>&1)
  printf '## run %s, N=%s\n[exit %s]\n%s\nrows.txt after the run: %s\n\n' "$1" "$4" "$?" "$text" "'$(cat rows.txt 2>/dev/null)'" >"$here/out-$4-$1"
}
export -f one
export here
for cases in 1 4; do for i in $(seq "$2"); do echo "$i $1 $3 $cases"; done; done | xargs -P 5 -L 1 bash -c 'one "$@"' _
