#!/usr/bin/env bash
# run.sh <name> <3.12|3.13|3.14>: runs each scenario module by itself on the venv of <name>, 8 at a time,
# and prints each screen with its exit code. Each run has a copy of the project of its own.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd) name=$1 version=$2
out=$here/out/$name-$version
rm -rf "$out"
mkdir -p "$out/tree"
cp -r "$here/src" "$out/tree/src"
cd "$out/tree/src" || exit 1
purba=/tmp/claude-1787/venv-$name-$version/bin/purba
[ -x "$purba" ] || { echo "no $purba"; exit 1; }
export purba out
find . -name 'test_*.py' -printf '%P\n' | sort | xargs -P 8 -I{} sh -c '
  file=$1
  timeout -k 2 40 "$purba" "$file" >"$out/$(echo "$file" | tr / .).txt" 2>&1
  echo "exit $?" >>"$out/$(echo "$file" | tr / .).txt"' sh {}
for file in "$out"/*.txt; do
  echo "== $(basename "$file" .txt)"
  grep -v -e ' blocked: ' -e '^--random-seed ' "$file"
done >"$out/all"
echo "$name $version: $(grep -c '^== ' "$out/all") screens"
