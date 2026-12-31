#!/usr/bin/env bash
# suite.sh <venv> <out>: each bats file of src but fault.bats on a wheel, in parts, with a /dev/shm of its own
B=/tmp/claude-1791-25340d; rm -rf "$2"; mkdir -p "$2"; cd "$B/src" || exit 2
bats=$(mise which bats); export PATH="$B/venv-$1/bin:$PATH" bats out="$2"
part() {
  local file=$1 name; name=$(basename "$1" .bats).$2
  mkdir -p "$out/copy/$name" && cp -r tests "$out/copy/$name/tests"
  names=$(grep -E '^@test ' "$file" | sed -E 's/^@test "(.*)" \{$/\1/' | awk -v p="$2" -v n="$3" 'NR%n==p' | sed 's/\\\(.\)/\1/g; s/[][\.*^$()+?{}|\\"`]/./g' | paste -sd'|')
  env --default-signal=INT timeout 280 "$bats" --tap -f "^($names)\$" "$out/copy/$name/$file" > "$out/$name.tap" 2>&1
}
export -f part
for f in tests/*.bats; do
  [ "$f" = tests/fault.bats ] && continue; name=$(basename "$f" .bats); [ -n "${ONLY:-}" ] && [[ " $ONLY " != *" $name "* ]] && continue
  n=$(grep -c '^@test ' "$f"); k=$(((n + 23) / 24)); [ "$f" = tests/interrupt.bats ] && k=28
  for ((p = 0; p < k; p++)); do echo "$((n / k)) $f $p $k"; done
done | sort -rn | cut -d' ' -f2- | xargs -P 22 -L1 bash -c 'part "$@"' _
want=$(cat tests/*.bats | grep -c '^@test '); fault=$(grep -c '^@test ' tests/fault.bats)
echo "ok $(cat "$2"/*.tap | grep -c '^ok')  not ok $(cat "$2"/*.tap | grep -c '^not ok')  of $((want - fault))"
cat "$2"/*.tap | grep '^not ok' | sed -E 's/^not ok [0-9]+ //' | sort > "$2/red.txt"
