#!/usr/bin/env bash
# suite.sh <venv> <out>: each bats file of src but fault.bats (which needs a build of its own) on a wheel.
# A file with more than 24 tests runs in parts, each on a copy of tests/. Prints the time of the slowest parts.
B=/tmp/claude-1789-25340d; rm -rf "$2"; mkdir -p "$2"; cd "$B/${SRC:-src}" || exit 2
bats=$(mise which bats); export PATH="$B/venv-$1/bin:$PATH" bats out="$2"
part() { # <file> <part> <parts>
  local file=$1 name; name=$(basename "$1" .bats).$2
  mkdir -p "$out/copy/$name" && cp -r tests "$out/copy/$name/tests"
  names=$(grep -E '^@test ' "$file" | sed -E 's/^@test "(.*)" \{$/\1/' | awk -v p="$2" -v n="$3" 'NR%n==p' | sed 's/\\\(.\)/\1/g; s/[][\.*^$()+?{}|\\"`]/./g' | paste -sd'|')
  local t0=$SECONDS
  env --default-signal=INT timeout 280 "$bats" --tap -f "^($names)\$" "$out/copy/$name/$file" > "$out/$name.tap" 2>&1
  echo "$((SECONDS - t0)) $name" >> "$out/times"
}
export -f part
for f in tests/*.bats; do
  [ "$f" = tests/fault.bats ] && continue
  n=$(grep -c '^@test ' "$f"); k=$(((n + 23) / 24)); [ "$f" = tests/interrupt.bats ] && k=28
  for ((p = 0; p < k; p++)); do echo "$((n / k)) $f $p $k"; done
done | sort -rn | cut -d' ' -f2- | xargs -P 16 -L1 bash -c 'part "$@"' _
want=$(cat tests/*.bats | grep -c '^@test '); fault=$(grep -c '^@test ' tests/fault.bats)
echo "ok $(cat "$2"/*.tap | grep -c '^ok')  not ok $(cat "$2"/*.tap | grep -c '^not ok')  of $((want - fault))"
sort -rn "$2/times" | head -4 | paste -sd' '
