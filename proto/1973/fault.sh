#!/usr/bin/env bash
# fault.sh <tree> <name>: the wheel of <tree> with the feature `fault`, in the venv fault-3.14 of its own
set -uo pipefail
tree=$1 name=$2 T=/tmp/claude-1973 P=~/.local/share/uv/python
cd "$tree" || exit 1
rm -rf "$T/wheels-fault-$name"
CARGO_TARGET_DIR=$T/target-fault mise exec -- maturin build --quiet --features extension-module,fault --out "$T/wheels-fault-$name" 2>&1 | grep -E '^(error|warning)' -A9
command ls "$T/wheels-fault-$name"/*.whl >/dev/null || exit 1
"$P/cpython-3.14.4-linux-x86_64-gnu/bin/python3.14" -m venv --clear "$T/venv-fault-$name-3.14" &&
  "$T/venv-fault-$name-3.14/bin/python" -m pip install -q --no-index --find-links "$T/wheels-fault-$name" purba
