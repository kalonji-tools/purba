#!/usr/bin/env bash
# run.sh <module> <wheel>...: the module on each wheel in turn, in a folder of its own, which stays.
# It ends what the run left alive, found by its working directory.
B=/tmp/claude-1791-25340d; m=$1; shift
for v in "$@"; do
  run=$(mktemp -d "$B/runs/$m-XXXXXX"); mkdir "$run/tree"; cp "$B"/evidence/scenarios/{pyproject.toml,again.py,"$m".py} "$run/tree/"
  cd "$run/tree" || exit 2
  t0=$(date +%s%N)
  SCEN_FLAG=$run/flag PATH="$B/venv-$v/bin:$PATH" PYTHONPATH="$run/tree" PYTHONDONTWRITEBYTECODE=1 \
    timeout --signal=KILL 5 purba "$m.py" > "$run/out" 2>&1
  code=$?; t1=$(date +%s%N)
  echo "--- $v  $m"; grep -v -- --random-seed "$run/out" | sed -E 's/pid [0-9]+/pid N/g'
  echo "exit $code"; echo "    [$(((t1 - t0) / 1000000)) ms]"
  left=$(find . -type f ! -name '*.py' ! -name pyproject.toml ! -path './.purba/*' | sort | paste -sd' '); echo "    files left: ${left:-none}"
  n=0; for p in $(pgrep -u "$USER" .); do [ "$(readlink "/proc/$p/cwd" 2>/dev/null)" = "$run/tree" ] && [ "$p" != $$ ] && [ "$p" != "$BASHPID" ] && kill -9 "$p" && n=$((n + 1)); done
  echo "    processes left: $n"
done
