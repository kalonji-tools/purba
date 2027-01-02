#!/usr/bin/env bash
# suite.sh <tests folder> <venv> <fault venv> [files...]: the bats files, split in parts of about 5 tests, 40 parts
# at a time. bats parses a whole file for each test, so a part is a file. Tests write in their own folder, such as
# tests/case/.purba, so each part has a copy of that folder. Each run has a new folder, and removes nothing.
# The executor test gets an empty /dev/shm of its own: issue 2012 leaves names there that it then meets.
set -u
command -v bats >/dev/null || { echo "no bats: run this under mise exec --"; exit 1; }
T=/tmp/claude-1975 tests=$1 venv=$2
PATH="$T/venv-$2/bin:$PATH" FAULT_PURBA="$T/venv-$3/bin/purba" OUT=$(mktemp -d "$T/run-$2-XXXX") || exit 1
POOL='a test that leaves a process executor and a thread executor open ends'
export PATH FAULT_PURBA OUT POOL
shift 3
cd "$tests/.." || exit 1
[ $# -gt 0 ] || set -- tests/*.bats
for file in "$@"; do
  base=$(basename "$file" .bats)
  k=$(($(grep -c '^@test "' "$file") / 5 + 1))
  for ((s = 0; s < k; s++)); do
    part=$OUT/parts/$base.$s
    mkdir -p "$part"
    find "$tests" -mindepth 1 -maxdepth 1 ! -name '*.bats' -exec cp -r -t "$part" {} +
    awk -v s="$s" -v k="$k" '
      { line[NR] = $0 }
      END {
        for (i = 1; i <= NR; i++) {
          if (line[i] ~ /^@test "/) { drop = (t++ % k != s); inside = 1 }
          if (!(inside && drop)) print line[i]
          if (inside && line[i] == "}") {
            j = i + 1; while (j <= NR && line[j] == "") j++
            if (j > NR || line[j] ~ /^(#|@test "|[a-z_]+\(\) \{)/) inside = 0
          }
        }
      }' "$file" >"$part/$base.$s.bats"
  done
done
find "$OUT/parts" -mindepth 2 -maxdepth 2 -name '*.bats' -printf '%s %p\n' | sort -rn | cut -d' ' -f2 |
  xargs -P "${PARTS:-40}" -I{} sh -c '
    file=$1; shift
    if grep -qF "@test \"$POOL\"" "$file"; then
      set -- unshare -rm sh -c "mount -t tmpfs none /dev/shm && exec \"\$@\"" sh
    fi
    timeout 150 "$@" bats --print-output-on-failure "$file" >"$OUT/$(basename "$file").txt" 2>&1' sh {}
cat "$OUT"/*.txt >"$OUT/all"
echo "$venv: ok $(grep -c '^ok ' "$OUT/all") not ok $(grep -c '^not ok ' "$OUT/all") of $(cat "$@" | grep -c '^@test "')  $OUT"
grep '^not ok ' "$OUT/all" | sed -E 's/^not ok [0-9]+ /  not ok: /' | sort
