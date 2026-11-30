#!/usr/bin/env bash
# Build the porter's folder: purba's rules, the pytest originals, and an empty
# port with the project's file that it starts from.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -euo pipefail
E="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # proto/1347/
P="$E/porter"
rm -rf "$P"
mkdir -p "$P/rules" "$P/ORIGINAL_pytest" "$P/port/tests"
cp "$H"/rules/*.md "$H"/rules-comment/TAGS.md "$P/rules/"
(cd "$H/benchmark/pytest" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "$P/ORIGINAL_pytest" && tar -xf -)
printf '[project]\nname = "suite"\nversion = "0"\n\n[tool.purba]\n' >"$P/port/pyproject.toml"
