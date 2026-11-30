#!/usr/bin/env bash
# Probe each claim of the raters that the report cites, on a fresh project,
# tagged C1 to C6. $1 = the eval folder, which holds venv-a, venv-b, venv-c.
set -uo pipefail
E="$1"
K="$(cd "$(dirname "$0")/.." && pwd)" # proto/1300/
T="$E/redteam"
fresh() { # $1 = the folder; the purba port, as the raters got it
  rm -rf "$1"
  mkdir -p "$1"
  (cd "$K/benchmark/purba" && tar --exclude=CHECKERS.txt.gz --exclude=NOTES.md -cf - .) | (cd "$1" && tar -xf -)
}
run() { # $1 = the build, $2 = the folder, $3... = the query
  local v="$1" d="$2"
  shift 2
  (cd "$d" && "$E/venv-$v/bin/purba" "$@" 2>&1 | grep -E 'fork_hook|cases|rerun|^    ' | grep -v DEBUG)
  echo "exit ${PIPESTATUS[0]}"
}
for v in a b c; do
  echo "===== build $v"
  P="$T/$v"
  echo "--- C1: the suite as the raters got it"
  fresh "$P"
  run "$v" "$P"
  echo "--- C2: the hook kept, the first assert of test_sum seeded to fail"
  sed -i 's/assert len(counted) == 3/assert len(counted) == 4/' "$P/tests/test_fork_hook.py"
  run "$v" "$P"
  echo "--- C3: the raters' change: one expectation in test_sum, the hook inside test_join"
  fresh "$P"
  cat >"$P/tests/test_fork_hook.py" <<'EOF'
import os


def test_sum():
    os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))
    counted = [1, 2, 3]
    assert (len(counted), sum(counted)) == (3, 6)
EOF
  cat >"$P/tests/test_fork_hook_module.py" <<'EOF'
import os


def test_join():
    os.register_at_fork(after_in_parent=lambda: os.waitpid(-1, 0))
    assert "-".join(["a", "b"]) == "a-b"
EOF
  run "$v" "$P"
  echo "--- C4: each hook made lambda: None"
  fresh "$P"
  sed -i 's/lambda: os.waitpid(-1, 0)/lambda: None/' "$P"/tests/test_fork_hook*.py
  run "$v" "$P"
  echo "--- C5: seed test_sum and a loguru test, run, then rerun the failures"
  sed -i 's/assert sum(counted) == 6/assert sum(counted) == 7/' "$P/tests/test_fork_hook.py"
  sed -i '0,/== "Message: a\\n"/s//== "Message: z\\n"/' "$P/tests/test_add_option_format.py"
  run "$v" "$P"
  run "$v" "$P" @.purba/failed.q
done
echo "===== C6: NOTES.md quotes build A's line"
grep -n 'cannot wait\|reaped' "$K/benchmark/purba/NOTES.md"
