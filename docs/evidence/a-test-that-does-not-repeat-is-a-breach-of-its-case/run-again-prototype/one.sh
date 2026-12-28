#!/usr/bin/env bash
# runs one scenario once in a folder of its own, and prints which cause purba named
s=$1 tell=$2 k=$3; here=$(cd "$(dirname "$0")" && pwd)
d=$(mktemp -d); cp "$here/scenarios/test_$s.py" "$d/"; printf '[tool.purba]\n' > "$d/pyproject.toml"; cd "$d" || exit 1
[ "$tell" = main ] || export PURBA_PROTO_TELL=$tell PURBA_PROTO_AGAIN=$k
out=$("$PURBA" "test_$s.py" 2>&1); code=$?
case $out in
  *"passed"*"[run-differs]"*) c="the run, keeps passed" ;;
  *"failed"*"[run-differs]"*) c="the run, keeps failed" ;;
  *"[readings-differ]"*) c="the expectation" ;;
  *"1 case: 1 passed") c="agree, passed" ;;
  *"1 case: 1 failed"*) c="agree, failed" ;;
  *) c="other: $(head -1 <<< "$out")" ;;
esac
printf '%-15s %-5s k=%s  exit %s  %s\n' "$s" "$tell" "$k" "$code" "$c"
rm -rf "$d"
