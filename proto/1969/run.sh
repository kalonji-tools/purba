#!/usr/bin/env bash
# run.sh <purba> <out folder>: each scenario, one script after the other, in about a minute
set -u
mkdir -p "$2"
here=$(cd "$(dirname "$0")" && pwd) purba=$1 out=$(cd "$2" && pwd)
python=${purba%/*}/python
cd "$here" || exit 1
say() { # <file> <script> <arguments...>
  local file=$1
  shift
  "${python}" "$@" 2>&1 | sed -E -e 's/[0-9.]+ s after the last signal/T s after the last signal/' -e 's|/home/[A-Za-z0-9_-]+|~|g' >"$out/$file.txt"
}
"${python}" probe.py "$purba" >"$out/signals.txt" 2>&1
say own-handler extra.py "$purba"
say time-limit more.py "$purba"
say inside-a-test inner.py "$purba"
say second-after-a-delay late.py "$purba"
say roles roles.py "$purba"
say third third.py "$purba"
for args in "group 1" "group 2" "any 1"; do
  # shellcheck disable=SC2086 # two arguments
  say "storm-${args/ /-}" storm.py "$purba" $args 150
done
