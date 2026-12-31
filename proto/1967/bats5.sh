#!/usr/bin/env bash
# bats5.sh <tests folder> <venv> <fault venv> <out> [files...]: each bats file by itself, 12 at a time; interrupt.bats in 6 shards
T=/tmp/claude-1967; tests=$1 v=$2 f=$3 out=$T/$4; shift 4
rm -rf "$out"; mkdir -p "$out"; cd "$tests/.." || exit 1
export PATH="$T/venv-$v/bin:$PATH" FAULT_PURBA="$T/venv-$f/bin/purba" OUT=$out
[ $# -gt 0 ] || set -- tests/*.bats
{ for file in "$@"; do
    if [ "$(basename "$file")" = interrupt.bats ]; then
      for s in 0 1 2 3 4 5; do
        grep '^@test "' "$file" | sed -E 's/^@test "(.*)" \{$/\1/' | awk -v s=$s 'NR%6==s' | sed -E 's/[][(){}.*+?^$|\\]/\\&/g' | paste -sd'|' | sed 's/^/^(/; s/$/)$/' > "$out/shard$s"
        echo "$file $s"
      done
    else echo "$file -"; fi
  done; } | xargs -P 12 -L1 sh -c 'n=$(basename "$1").$2; if [ "$2" = - ]; then bats --print-output-on-failure "$1"; else bats --print-output-on-failure -f "$(cat "$OUT/shard$2")" "$1"; fi > "$OUT/$n.txt" 2>&1; echo "$n $?" >> "$OUT/codes"' sh
echo "ok $(cat "$out"/*.txt | grep -c '^ok ') not ok $(cat "$out"/*.txt | grep -c '^not ok ')"
