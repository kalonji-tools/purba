#!/usr/bin/env bash
# Probe the two ports of purba under the tasks of criteria 9 to 12, on fresh
# copies and the wheel of this branch, before the raters ran.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
K="$(cd "$(dirname "$0")/../../benchmark" && pwd)"
P="$E/.venv/bin/purba"
TY="${TY:-$HOME/.local/share/mise/installs/ty/0.0.113/ty-x86_64-unknown-linux-gnu/ty}"
T=tests/test_parser.py
run() {
  echo "\$ purba $*"
  "$P" "$@" 2>&1 | grep -v -E ' passed$|^ +⚠|^ +reason:'
  echo "exit ${PIPESTATUS[0]}"
  echo
}
fresh() { # $1 = the version; enters a copy of it
  local C="$E/probe-tasks/$1"
  rm -rf "$C"
  mkdir -p "$C"
  (cd "$K/$1" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "$C" && tar -xf -)
  cd "$C" || exit 1
}

for v in decorator comment; do
  echo "== $v: as ported"
  fresh "purba-$v"
  run tests

  echo "== $v: 9. the bug is fixed"
  sed -i 's|"2000-04-20T00:00:00"|"2014-04-25T20:00:00"|' "$T"
  run tests

  echo "== $v: 10. a misspelled form"
  fresh "purba-$v"
  sed -i 's|known_failure|known_failrue|' "$T"
  run tests

  echo "== $v: 11. a known failure and a skip"
  fresh "purba-$v"
  sed -i -e 's|^from datetime import datetime$|import sys\nfrom datetime import datetime\n\nimport purba|' "$T"
  sed -i -e 's|^def test_extraneous_numerical_content|@purba.skip_if(sys.platform != "win32", "not on Windows")\ndef test_extraneous_numerical_content|' "$T"
  run tests

  echo "== $v: 12. what a type checker sees"
  fresh "purba-$v"
  echo "\$ ty check $T"
  "$TY" check --python "$E/.venv/bin/python" "$T" 2>&1 | tail -n 3
  sed -i -e 's|known_failure("dateutil[^"]*")|known_failure(1)|' -e 's|known_failure\[dateutil[^]]*\]|known_failure[1]|' "$T"
  grep -n 'known_failure' "$T"
  echo "\$ ty check $T, the reason a number"
  "$TY" check --python "$E/.venv/bin/python" "$T" 2>&1 | grep -E 'error|warning|All checks' | head -n 3
  run tests
done
