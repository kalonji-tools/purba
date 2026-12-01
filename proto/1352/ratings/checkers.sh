#!/usr/bin/env bash
# Write CHECKERS.txt.gz for the port of purba, from ty and pyright run on a copy
# in $1/check/purba, with that copy's path shown as `.`. pytest and oxitest keep
# the CHECKERS.txt.gz of the 1347 rating.
# $1 = the eval folder; it holds the venv at $1/.venv. TY = the path of the pinned ty.
set -euo pipefail
E="$1"
T="${TY:?the path of the pinned ty}"
K="$(cd "$(dirname "$0")/../benchmark" && pwd)"
C="$E/check/purba"
rm -rf "$C"
mkdir -p "$C"
(cd "$K/purba" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "$C" && tar -xf -)
printf '{\n  "venvPath": "%s",\n  "venv": ".venv",\n  "include": ["tests"]\n}\n' "$E" >"$C/pyrightconfig.json"
{
  echo "\$ ty check --python <venv>/bin/python tests"
  "$T" --version
  (cd "$C" && "$T" check --python "$E/.venv/bin/python" tests 2>&1) || true
  echo
  echo "\$ nix-shell -p pyright --run pyright"
  (cd "$C" && nix-shell -p pyright --run 'pyright --version; pyright' 2>&1) || true
  # gzip: the typos hook rewrites a word of pyright's summary line.
} | sed -e "s|$C|.|g" -e "s|$E/.venv|<venv>|g" | gzip -n -9 >"$K/purba/CHECKERS.txt.gz"
