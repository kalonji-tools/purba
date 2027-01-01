#!/usr/bin/env bash
# scenarios.sh <venv name> [module...]: each module of suite/ on the wheel of that venv, side by side, each in a
# fresh copy of the folder. The output comes in the order of the modules.
set -u
here=$(cd "$(dirname "$0")" && pwd) venv=$1
shift
[ $# -gt 0 ] || set -- test_stray.py test_server.py test_aiohttp.py test_websockets.py test_more.py test_cut.py
run=$(mktemp -d /tmp/claude-1971/scen-XXXX)
for module in "$@"; do
  (
    cp -R "$here/suite" "$run/$module.d"
    cd "$run/$module.d" || exit 1
    timeout 60 "/tmp/claude-1971/venv-$venv/bin/purba" "$module" --random-seed 1 >"$run/$module.txt" 2>&1
    echo "exit $?" >>"$run/$module.txt"
  ) &
done
wait
for module in "$@"; do
  echo "== $module"
  sed "s#$run/$module.d/##g" "$run/$module.txt"
done
